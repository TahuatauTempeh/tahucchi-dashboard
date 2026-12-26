// handlers for direct chats tab slash commands and background llm requests

use crate::app::state::{AppState, ChatUiEntry, ChatUiRole};
use crate::services::chat::{sendChatRequest, ChatMessage, ChatReplyResult, ChatRequestConfig};
use crate::services::config::findEnvValue;
use crate::services::database::{DbCommand, DbWorker};
use chrono::Local;
use std::sync::mpsc::Sender;
use std::thread;

// fn handleSendChat(state: &mut AppState, db: &DbWorker, raw: String, chat_tx: &Sender<...>)
// └── handles local slash commands immediately or spawns a background ai reply request
pub(crate) fn handleSendChat(
    state: &mut AppState,
    db: &DbWorker,
    raw: String,
    chat_tx: &Sender<Result<(String, ChatReplyResult), (String, String)>>,
) {
    let text = raw.trim().to_string();
    if text.is_empty() {
        return;
    }

    // record input history so up/down arrows can recall previous prompts
    state.chat_history_nav.push(text.clone());
    state.chat_history_idx = state.chat_history_nav.len();
    let now_hhmm = Local::now().format("%H:%M").to_string();

    // intercept slash commands locally without spending tokens
    if text.starts_with('/') {
        let mut parts = text.split_whitespace();
        let command = parts.next().unwrap_or("").to_ascii_lowercase();
        let system_reply = match command.as_str() {
            "/help" => "/mood [name] · /memory · /persona · /stats".to_string(),
            "/stats" => {
                let today_tokens: i64 = state
                    .snapshot
                    .today_usage
                    .iter()
                    .map(|usage| usage.total_tokens)
                    .sum();
                let grudges = state
                    .snapshot
                    .profiles
                    .iter()
                    .filter(|profile| profile.is_offended)
                    .count();
                format!(
                    "/stats — Session: {} tok · Today total: {} tok · Active grudges: {grudges}",
                    state.chat_session_tokens, today_tokens
                )
            }
            "/memory" => {
                if let Some(creator) = state
                    .snapshot
                    .profiles
                    .iter()
                    .find(|profile| profile.is_creator)
                {
                    format!(
                        "/memory — {}: {}",
                        creator.display_name,
                        if creator.traits.trim().is_empty() {
                            "(no traits saved yet)"
                        } else {
                            creator.traits.trim()
                        }
                    )
                } else {
                    "/memory — No creator profile found in database yet.".to_string()
                }
            }
            "/persona" => {
                let mood = if state.snapshot.mood.is_empty() {
                    "warm"
                } else {
                    &state.snapshot.mood
                };
                format!(
                    "/persona — Mood: {mood} · Mode: {} (configure in Settings)",
                    state.config.chat_mode
                )
            }
            "/mood" => {
                if let Some(next_mood) = parts.next() {
                    let normalized = next_mood.to_ascii_lowercase();
                    db.send(DbCommand::SetMood(normalized.clone()));
                    format!("/mood — Switching mood to '{normalized}'.")
                } else {
                    let mood = if state.snapshot.mood.is_empty() {
                        "warm"
                    } else {
                        &state.snapshot.mood
                    };
                    format!("/mood — Current mood: {mood}. Try /mood playful")
                }
            }
            _ => format!("Unknown command: {command}. Try /help."),
        };

        state.chat_local_entries.push(ChatUiEntry {
            role: ChatUiRole::System,
            content: system_reply,
            timestamp: now_hhmm,
            created_unix: chrono::Utc::now().timestamp() as f64,
            mood: String::new(),
            detail: String::new(),
        });
        return;
    }

    // ignore duplicate sends while an api request is still in flight
    if state.chat_busy {
        return;
    }

    // optimistically show the user's bubble right away
    state.chat_local_entries.push(ChatUiEntry {
        role: ChatUiRole::User,
        content: text.clone(),
        timestamp: now_hhmm,
        created_unix: chrono::Utc::now().timestamp() as f64,
        mood: String::new(),
        detail: String::new(),
    });
    state.chat_busy = true;

    // collect recent persisted messages plus pending local bubbles for context
    let persisted: Vec<_> = state
        .snapshot
        .messages
        .iter()
        .filter(|message| message.channel_id == "chats" || message.channel_id == "terminal")
        .collect();
    let start_index = persisted.len().saturating_sub(10);
    let mut history: Vec<ChatMessage> = persisted[start_index..]
        .iter()
        .map(|message| ChatMessage {
            role: message.role.clone(),
            content: message.content.clone(),
        })
        .collect();

    for entry in state.chat_local_entries.iter().rev().skip(1).take(6).rev() {
        match entry.role {
            ChatUiRole::User => history.push(ChatMessage {
                role: "user".to_string(),
                content: entry.content.clone(),
            }),
            ChatUiRole::Assistant => history.push(ChatMessage {
                role: "assistant".to_string(),
                content: entry.content.clone(),
            }),
            ChatUiRole::System => {}
        }
    }

    // grab creator traits so replies match tahucchi's memory
    let creator_traits = state
        .snapshot
        .profiles
        .iter()
        .find(|profile| profile.is_creator)
        .map(|profile| profile.traits.clone())
        .unwrap_or_default();

    // assemble llm request parameters from .env and current mood
    let request_config = ChatRequestConfig {
        chat_mode: state.config.chat_mode.clone(),
        groq_api_key: findEnvValue(&state.env_lines, "GROQ_API_KEY"),
        groq_model: findEnvValue(&state.env_lines, "GROQ_MODEL")
            .unwrap_or_else(|| "openai/gpt-oss-120b".to_string()),
        openrouter_api_key: findEnvValue(&state.env_lines, "OPENROUTER_API_KEY"),
        openrouter_model: findEnvValue(&state.env_lines, "OPENROUTER_MODEL")
            .unwrap_or_else(|| "openrouter/free".to_string()),
        ollama_model: findEnvValue(&state.env_lines, "OLLAMA_MODEL")
            .unwrap_or_else(|| "qwen2.5:3b".to_string()),
        mood: state.snapshot.mood.clone(),
        creator_traits,
        history,
        user_message: text.clone(),
    };

    // run the network call on a background thread so ui never freezes
    let sender = chat_tx.clone();
    thread::spawn(move || {
        let outcome = sendChatRequest(&request_config)
            .map(|reply| (text.clone(), reply))
            .map_err(|error| (text, error));
        let _ = sender.send(outcome);
    });
}
