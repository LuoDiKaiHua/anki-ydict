use std::collections::HashMap;
use std::io::{self, Write};

use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::anki::AnkiClient;
use crate::anki::api::{self, AsyncQuery, AsyncVoidQuery, Endpoint};
use crate::anki::models::{MultiAction, NoteId, NoteInfo, NoteInput, NoteOptions, NoteUpdate};
use crate::render::{self, CardHtml, FIELD_BACK, FIELD_FRONT, MODEL_NAME, word_from_front_field};
use crate::youdao::WordQueryResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictPolicy {
    Ignore,
    Replace,
    Error,
    Allow,
}

pub async fn write_cards(
    anki: &AnkiClient,
    results: &[WordQueryResult],
    deck: &str,
    preview: bool,
    conflict: ConflictPolicy,
) -> Result<()> {
    if results.is_empty() {
        return Ok(());
    }

    verify_connection(anki).await?;

    if preview {
        for result in results {
            if !render::preview_in_browser(result)? {
                println!("已取消，未写入 Anki。");
                return Ok(());
            }
        }
    }

    ensure_deck(anki, deck).await?;
    ensure_model(anki).await?;

    if results.len() == 1 {
        write_one(anki, &results[0], deck, conflict).await
    } else {
        write_batch(anki, results, deck, conflict).await
    }
}

async fn write_one(anki: &AnkiClient, result: &WordQueryResult, deck: &str, conflict: ConflictPolicy) -> Result<()> {
    let card = render::render_card(result).context("failed to render card HTML")?;

    if conflict != ConflictPolicy::Allow {
        if let Some(note_id) = find_existing(anki, result.word(), deck).await? {
            return handle_conflict(anki, result.word(), deck, note_id, &card, conflict).await;
        }
    }

    let note_id = add_note(anki, deck, &card, conflict == ConflictPolicy::Allow).await?;
    match note_id {
        Some(id) => println!("已写入「{}」卡片 (note id: {id})", result.word()),
        None => bail!("「{}」写入卡片失败", result.word()),
    }

    Ok(())
}

async fn write_batch(
    anki: &AnkiClient,
    results: &[WordQueryResult],
    deck: &str,
    conflict: ConflictPolicy,
) -> Result<()> {
    let cards: Vec<CardHtml> = results
        .iter()
        .map(|result| render::render_card(result).context("failed to render card HTML"))
        .collect::<Result<_>>()?;

    let existing = if conflict == ConflictPolicy::Allow {
        vec![None; results.len()]
    } else {
        find_existing_batch(anki, results, deck).await?
    };

    if conflict == ConflictPolicy::Error {
        for (result, note_id) in results.iter().zip(&existing) {
            if let Some(id) = note_id {
                bail!("「{}」已存在于「{deck}」(note id: {id})", result.word());
            }
        }
    }

    let mut actions = Vec::new();
    let mut update_words = Vec::new();
    let mut add_notes = Vec::new();
    let mut add_words = Vec::new();

    for ((result, card), note_id) in results.iter().zip(&cards).zip(existing.iter()) {
        let word = result.word();
        match (conflict, *note_id) {
            (ConflictPolicy::Ignore, Some(id)) => {
                println!("「{word}」已存在于「{deck}」，跳过。(note id: {id})");
            }
            (ConflictPolicy::Replace, Some(id)) => {
                actions.push(multi_action(
                    &api::notes::UpdateNoteFields::builder()
                        .note(NoteUpdate {
                            id,
                            fields: card_fields(card),
                        })
                        .build()?,
                ));
                update_words.push(word.to_owned());
            }
            (_, None) | (ConflictPolicy::Allow, Some(_)) => {
                add_notes.push(note_input(deck, card, conflict == ConflictPolicy::Allow));
                add_words.push(word.to_owned());
            }
            (ConflictPolicy::Error, Some(_)) => unreachable!("checked before batch write"),
        }
    }

    if !add_notes.is_empty() {
        actions.push(multi_action(
            &api::notes::AddNotes::builder().notes(add_notes).build(),
        ));
    }

    if actions.is_empty() {
        return Ok(());
    }

    let multi_results: Vec<Value> = api::misc::Multi::builder()
        .actions(actions)
        .build()
        .query_async(anki)
        .await
        .context("failed to batch write cards via multi")?;

    let update_count = update_words.len();
    for word in &update_words {
        println!("已更新「{word}」");
    }

    if !add_words.is_empty() {
        let add_result = multi_results
            .get(update_count)
            .context("missing addNotes result from multi response")?;
        let note_ids = add_result
            .as_array()
            .context("addNotes result should be an array")?;

        for (word, note_id) in add_words.iter().zip(note_ids) {
            if note_id.is_null() {
                println!("「{word}」写入跳过（重复）");
            } else {
                println!("已写入「{word}」卡片 (note id: {note_id})");
            }
        }
    }

    Ok(())
}

async fn handle_conflict(
    anki: &AnkiClient,
    word: &str,
    deck: &str,
    note_id: NoteId,
    card: &CardHtml,
    conflict: ConflictPolicy,
) -> Result<()> {
    match conflict {
        ConflictPolicy::Ignore => {
            println!("「{word}」已存在于「{deck}」，跳过。(note id: {note_id})");
            Ok(())
        }
        ConflictPolicy::Replace => {
            update_note(anki, note_id, card).await?;
            println!("已更新「{word}」(note id: {note_id})");
            Ok(())
        }
        ConflictPolicy::Error => {
            bail!("「{word}」已存在于「{deck}」(note id: {note_id})");
        }
        ConflictPolicy::Allow => Ok(()),
    }
}

async fn find_existing_batch(
    anki: &AnkiClient,
    results: &[WordQueryResult],
    deck: &str,
) -> Result<Vec<Option<NoteId>>> {
    let mut find_actions = Vec::with_capacity(results.len());
    for result in results {
        find_actions.push(multi_action(
            &api::notes::FindNotes::builder()
                .query(format!(
                    "\"deck:{deck}\" \"{}\"",
                    escape_anki_query(result.word())
                ))
                .build()?,
        ));
    }

    let find_results: Vec<Vec<NoteId>> = api::misc::Multi::builder()
        .actions(find_actions)
        .build()
        .query_async(anki)
        .await
        .context("failed to batch find notes via multi")?;

    let all_note_ids: Vec<NoteId> = find_results.iter().flat_map(|ids| ids.iter().copied()).collect();
    let notes_by_id: HashMap<NoteId, NoteInfo> = if all_note_ids.is_empty() {
        HashMap::new()
    } else {
        let notes: Vec<NoteInfo> = api::notes::NotesInfo::builder()
            .notes(all_note_ids)
            .build()?
            .query_async(anki)
            .await?;
        notes
            .into_iter()
            .map(|note| (note.note_id, note))
            .collect()
    };

    Ok(results
        .iter()
        .zip(find_results)
        .map(|(result, note_ids)| {
            note_ids.iter().copied().find_map(|note_id| {
                notes_by_id.get(&note_id).and_then(|note| {
                    note.fields
                        .get(FIELD_FRONT)
                        .and_then(|field| word_from_front_field(&field.value))
                        .filter(|found| found.eq_ignore_ascii_case(result.word()))
                        .map(|_| note_id)
                })
            })
        })
        .collect())
}

fn multi_action<E: Endpoint>(endpoint: &E) -> MultiAction {
    MultiAction {
        action: endpoint.action().to_string(),
        params: endpoint.params_json(),
    }
}

async fn verify_connection(anki: &AnkiClient) -> Result<()> {
    let version: u32 = api::misc::Version
        .query_async(anki)
        .await
        .context("无法连接 AnkiConnect")?;
    println!("AnkiConnect API version: {version}");
    Ok(())
}

async fn ensure_deck(anki: &AnkiClient, deck: &str) -> Result<()> {
    let decks: Vec<String> = api::decks::DeckNames.query_async(anki).await?;
    if decks.iter().any(|name| name == deck) {
        return Ok(());
    }

    println!("牌组「{deck}」不存在。现有牌组: {}", decks.join(", "));
    if !confirm(&format!("是否创建牌组「{deck}」并继续?"))? {
        bail!("已取消，未写入 Anki。");
    }

    api::decks::CreateDeck::builder()
        .deck(deck)
        .build()?
        .query_void_async(anki)
        .await
        .context("failed to create deck")?;
    println!("已创建牌组「{deck}」。");
    Ok(())
}

async fn ensure_model(anki: &AnkiClient) -> Result<()> {
    let models: Vec<String> = api::model_types::ModelNames.query_async(anki).await?;
    if models.iter().any(|name| name == MODEL_NAME) {
        return Ok(());
    }

    bail!(
        "笔记类型「{MODEL_NAME}」不存在。请在 Anki 中创建该类型，或修改 render 模块中的 MODEL_NAME。现有类型: {}",
        models.join(", ")
    );
}

async fn find_existing(anki: &AnkiClient, word: &str, deck: &str) -> Result<Option<NoteId>> {
    let query = format!("\"deck:{deck}\" \"{}\"", escape_anki_query(word));
    let note_ids: Vec<NoteId> = api::notes::FindNotes::builder()
        .query(query)
        .build()?
        .query_async(anki)
        .await?;

    if note_ids.is_empty() {
        return Ok(None);
    }

    let notes: Vec<NoteInfo> = api::notes::NotesInfo::builder()
        .notes(note_ids)
        .build()?
        .query_async(anki)
        .await?;

    for note in notes {
        if let Some(field) = note.fields.get(FIELD_FRONT)
            && let Some(found) = word_from_front_field(&field.value)
            && found.eq_ignore_ascii_case(word)
        {
            return Ok(Some(note.note_id));
        }
    }

    Ok(None)
}

async fn add_note(anki: &AnkiClient, deck: &str, card: &CardHtml, allow_duplicate: bool) -> Result<Option<NoteId>> {
    api::notes::AddNote::builder()
        .note(note_input(deck, card, allow_duplicate))
        .build()?
        .query_async(anki)
        .await
        .context("failed to add note")
}

async fn update_note(anki: &AnkiClient, note_id: NoteId, card: &CardHtml) -> Result<()> {
    api::notes::UpdateNoteFields::builder()
        .note(NoteUpdate {
            id: note_id,
            fields: card_fields(card),
        })
        .build()?
        .query_void_async(anki)
        .await
        .context("failed to update note")
}

fn note_input(deck: &str, card: &CardHtml, allow_duplicate: bool) -> NoteInput {
    NoteInput {
        deck_name: deck.to_owned(),
        model_name: MODEL_NAME.to_owned(),
        fields: card_fields(card),
        tags: None,
        audio: None,
        options: allow_duplicate.then(|| NoteOptions { allow_duplicate: true }),
    }
}

fn card_fields(card: &CardHtml) -> HashMap<String, String> {
    HashMap::from([
        (FIELD_FRONT.to_owned(), card.front.clone()),
        (FIELD_BACK.to_owned(), card.back.clone()),
    ])
}

fn escape_anki_query(term: &str) -> String {
    term.replace('\\', "\\\\").replace('"', "\\\"")
}

fn confirm(prompt: &str) -> Result<bool> {
    print!("{prompt} [y/N]: ");
    io::stdout().flush()?;

    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;

    Ok(matches!(answer.trim().to_lowercase().as_str(), "y" | "yes"))
}
