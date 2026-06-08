use std::io::{IsTerminal, stdout};

use owo_colors::OwoColorize;

use crate::youdao::WordQueryResult;

const SEPARATOR_WIDTH: usize = 48;

fn color_enabled() -> bool {
    stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none()
}

fn title(text: &str) -> String {
    if color_enabled() {
        text.bold().bright_blue().to_string()
    } else {
        text.to_owned()
    }
}

fn label(text: &str) -> String {
    if color_enabled() {
        text.dimmed().to_string()
    } else {
        text.to_owned()
    }
}

fn pos(text: &str) -> String {
    if color_enabled() {
        text.bold().cyan().to_string()
    } else {
        text.to_owned()
    }
}

fn marker(text: &str) -> String {
    if color_enabled() {
        format!("<{}>", text).yellow().to_string()
    } else {
        format!("<{text}>")
    }
}

fn example_en(text: &str) -> String {
    if color_enabled() {
        text.bright_white().to_string()
    } else {
        text.to_owned()
    }
}

fn example_zh(text: &str) -> String {
    if color_enabled() {
        text.dimmed().to_string()
    } else {
        text.to_owned()
    }
}

fn separator_line() -> String {
    let line = "─".repeat(SEPARATOR_WIDTH);
    if color_enabled() {
        line.dimmed().to_string()
    } else {
        line
    }
}

pub fn print_separator() {
    println!("{}", separator_line());
}

pub fn print_not_found(word: &str) {
    let word = if color_enabled() {
        word.bold().bright_white().to_string()
    } else {
        word.to_owned()
    };
    println!("{word}");
    println!("  {}", label("未找到该单词"));
}

pub fn print_query_result(result: &WordQueryResult) {
    let word = if color_enabled() {
        result.word().bold().bright_white().to_string()
    } else {
        result.word().to_owned()
    };
    println!("{word}");

    if !result.pronounces().is_empty() {
        let phonetics = result
            .pronounces()
            .iter()
            .map(|item| format!("{} {}", label(&item.kind()), item.value()))
            .collect::<Vec<_>>()
            .join("  ·  ");
        println!("  {phonetics}");
    }

    if !result.definitions().is_empty() {
        println!();
        println!("{}", title("释义"));
        for definition in result.definitions() {
            print!("  ");
            if let Some(pos_text) = &definition.pos {
                print!("{}  ", pos(&format!("{pos_text:<5}")));
            } else {
                print!("      ");
            }

            for (index, sense) in definition.senses.iter().enumerate() {
                if index > 0 {
                    print!("；");
                }
                if let Some(region) = &sense.marker {
                    print!("{} ", marker(region));
                }
                print!("{}", sense.text);
            }
            println!();
        }
    }

    if !result.examples().is_empty() {
        println!();
        println!("{}", title("例句"));
        for (index, example) in result.examples().iter().enumerate() {
            println!("  {}. {}", index + 1, example_en(example.original()));
            println!("     {}", example_zh(example.translation()));
        }
    }
}
