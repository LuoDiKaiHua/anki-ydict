use std::collections::HashMap;
use std::io::{self, Write};

use anyhow::{Context, Result, bail};

use crate::anki::AnkiClient;
use crate::anki::api::{self, AsyncQuery, AsyncVoidQuery};
use crate::anki::models::{NoteId, NoteInfo, NoteInput, NoteOptions, NoteUpdate};
use crate::render::{self, CardHtml, FIELD_BACK, FIELD_FRONT, MODEL_NAME, word_from_front_field};
use crate::youdao::WordQueryResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictPolicy {
    Ignore,
    Replace,
    Error,
    Allow,
}

pub async fn write_card(
    anki: &AnkiClient,
    result: &WordQueryResult,
    deck: &str,
    preview: bool,
    conflict: ConflictPolicy,
) -> Result<()> {
    verify_connection(anki).await?;

    if preview && !render::preview_in_browser(result)? {
        println!("已取消，未写入 Anki。");
        return Ok(());
    }

    ensure_deck(anki, deck).await?;
    ensure_model(anki).await?;

    let card = render::render_card(result).context("failed to render card HTML")?;

    if conflict != ConflictPolicy::Allow {
        if let Some(note_id) = find_existing(anki, result.word(), deck).await? {
            match conflict {
                ConflictPolicy::Ignore => {
                    println!("「{}」已存在于「{deck}」，跳过。(note id: {note_id})", result.word());
                    return Ok(());
                }
                ConflictPolicy::Replace => {
                    update_note(anki, note_id, &card).await?;
                    println!("已更新「{}」(note id: {note_id})", result.word());
                    return Ok(());
                }
                ConflictPolicy::Error => {
                    bail!("「{}」已存在于「{deck}」(note id: {note_id})", result.word());
                }
                ConflictPolicy::Allow => {}
            }
        }
    }

    let note_id = add_note(anki, deck, &card, conflict == ConflictPolicy::Allow).await?;
    match note_id {
        Some(id) => println!("已写入卡片 (note id: {id})"),
        None => bail!("写入卡片失败"),
    }

    Ok(())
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
    let query = format!("\"deck:{}\" \"{}\"", deck, escape_anki_query(word));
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
    let note = NoteInput {
        deck_name: deck.to_owned(),
        model_name: MODEL_NAME.to_owned(),
        fields: card_fields(card),
        tags: None,
        audio: None,
        options: allow_duplicate.then(|| NoteOptions { allow_duplicate: true }),
    };

    api::notes::AddNote::builder()
        .note(note)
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
