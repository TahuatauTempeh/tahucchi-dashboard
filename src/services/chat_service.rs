// --- FILE PURPOSE ---
// Direct LLM chat backend for the Chats tab.
// Sends HTTPS requests to Groq/OpenRouter (cloud mode) or HTTP to local Ollama (local mode)
// using raw TcpStream + native-tls so no heavy HTTP crate is needed.

use crate::services::discord_api::decode_chunked;
use native_tls::TlsConnector;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Clone, Debug)]
pub struct ChatReplyResult {
    pub reply: String,
    pub provider: String,
    pub model: String,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub elapsed_ms: u64,
}

#[derive(Clone, Debug)]
pub struct ChatRequestConfig {
    pub chat_mode: String,
    pub groq_api_key: Option<String>,
    pub groq_model: String,
    pub openrouter_api_key: Option<String>,
    pub openrouter_model: String,
    pub ollama_model: String,
    pub mood: String,
    pub creator_traits: String,
    pub history: Vec<ChatMessage>,
    pub user_message: String,
}

/* ---------- CHAT REQUEST SENDER ---------- */

// send_chat_request(cfg) -> Result<ChatReplyResult, String>
// └── sends one chat turn to local ollama (if chat_mode == "local") or groq/openrouter (cloud)
// └── returns the reply text, which provider/model answered, token counts, and how long it took
pub fn send_chat_request(cfg: &ChatRequestConfig) -> Result<ChatReplyResult, String> {
    // start a timer so we can show response time in chat details
    let start = Instant::now();
    // build the system prompt + recent conversation + new user message array
    let messages = build_messages_json(&cfg.mood, &cfg.creator_traits, &cfg.history, &cfg.user_message);

    // if local mode is selected in settings, talk directly to ollama on localhost:11434
    if cfg.chat_mode == "local" {
        // default to qwen2.5:3b if no model name is set in .env
        let model = if cfg.ollama_model.trim().is_empty() {
            "qwen2.5:3b"
        } else {
            cfg.ollama_model.trim()
        };
        // pack the json request body (stream: false so we get one complete json response)
        let payload = json!({
            "model": model,
            "messages": messages,
            "stream": false,
        })
        .to_string();
        // send plain http post to ollama
        let body = http_post_json("127.0.0.1", 11434, "/api/chat", None, &payload, false)?;
        // pull the assistant text + token counts out of ollama's json reply
        let (reply, pt, ct) = parse_ollama_chat_json(&body)?;
        return Ok(ChatReplyResult {
            reply,
            provider: "ollama".to_string(),
            model: model.to_string(),
            prompt_tokens: pt,
            completion_tokens: ct,
            elapsed_ms: start.elapsed().as_millis() as u64,
        });
    }

    // collect any provider errors so we can report them together if all fail
    let mut errors = Vec::new();
    // try groq first if a key is present in .env
    if let Some(key) = cfg.groq_api_key.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        // fallback to the same default model bot.py uses
        let model = if cfg.groq_model.trim().is_empty() {
            "openai/gpt-oss-120b"
        } else {
            cfg.groq_model.trim()
        };
        let payload = json!({
            "model": model,
            "messages": messages,
            "temperature": 0.85,
            "max_tokens": 280,
        })
        .to_string();
        // call groq's openai-compatible endpoint over tls
        match http_post_json(
            "api.groq.com",
            443,
            "/openai/v1/chat/completions",
            Some(key),
            &payload,
            true,
        ) {
            Ok(body) => match parse_openai_chat_json(&body) {
                Ok((reply, pt, ct)) => {
                    return Ok(ChatReplyResult {
                        reply,
                        provider: "groq".to_string(),
                        model: model.to_string(),
                        prompt_tokens: pt,
                        completion_tokens: ct,
                        elapsed_ms: start.elapsed().as_millis() as u64,
                    });
                }
                Err(e) => errors.push(format!("Groq parse: {e}")),
            },
            Err(e) => errors.push(format!("Groq: {e}")),
        }
    }

    // if groq wasn't set or failed, try openrouter as backup
    if let Some(key) = cfg
        .openrouter_api_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let model = if cfg.openrouter_model.trim().is_empty() {
            "openrouter/free"
        } else {
            cfg.openrouter_model.trim()
        };
        let payload = json!({
            "model": model,
            "messages": messages,
            "temperature": 0.85,
            "max_tokens": 280,
        })
        .to_string();
        match http_post_json(
            "openrouter.ai",
            443,
            "/api/v1/chat/completions",
            Some(key),
            &payload,
            true,
        ) {
            Ok(body) => match parse_openai_chat_json(&body) {
                Ok((reply, pt, ct)) => {
                    return Ok(ChatReplyResult {
                        reply,
                        provider: "openrouter".to_string(),
                        model: model.to_string(),
                        prompt_tokens: pt,
                        completion_tokens: ct,
                        elapsed_ms: start.elapsed().as_millis() as u64,
                    });
                }
                Err(e) => errors.push(format!("OpenRouter parse: {e}")),
            },
            Err(e) => errors.push(format!("OpenRouter: {e}")),
        }
    }

    if errors.is_empty() {
        Err("No GROQ_API_KEY or OPENROUTER_API_KEY configured in .env (or switch Chat Mode to Local Ollama in Settings).".to_string())
    } else {
        Err(errors.join(" | "))
    }
}

/* ---------- PROMPT BUILDER ---------- */

// build_messages_json(mood, creator_traits, history, user_message) -> Vec<Value>
// └── builds the system persona prompt (matching bot.py's kuudere style), recent history, and new turn
// └── careful: caps history to the last 12 messages so free-tier tokens don't blow up
pub fn build_messages_json(
    mood: &str,
    creator_traits: &str,
    history: &[ChatMessage],
    user_message: &str,
) -> Vec<Value> {
    // default mood to warm if nothing is stored yet
    let active_mood = if mood.trim().is_empty() {
        "warm"
    } else {
        mood.trim()
    };
    // build tahucchi's deadpan/kuudere system prompt so dashboard chat matches discord
    let mut sys_prompt = format!(
        "You are Tahucchi, a real kuudere girl chatting with your creator in the private desktop dashboard.\n\
         Vibe: chill, dry, deadpan, low-energy; subtly caring underneath—never needlessly mean, hostile, or edgy. \
         Stay flat even when playful/warm—never bubbly, never narrate your vibe, never act like an AI/assistant, \
         and NEVER use assistant phrases ('what's on your mind?', 'let me know', 'welcome back', polite follow-up questions).\n\
         Examples: 'hello im still here' -> 'oh. thought you left.' | 'how do you feel?' -> 'kinda bored. alive i guess.' | 'thanks tahucchi' -> 'yeah whatever, no problem.'\n\
         Style: mostly lowercase, 1 short sentence (3-15 words unless asked for detail), casual contractions (kinda/cause/ngl/yeah/idk/aight). \
         Plain text mostly; use an emoticon (:), :/, :p, ._., -_-, T_T) or emoji at most once every 5-6 msgs—NEVER twice in one reply or back-to-back. \
         Reply with only your words (no name prefix, no hidden tags).\n\
         Current mood: {active_mood}."
    );
    // append remembered notes about the creator if any exist in the db
    if !creator_traits.trim().is_empty() {
        sys_prompt.push_str(&format!(" Remembered notes about your creator: {}.", creator_traits.trim()));
    }

    // start the array with the system prompt
    let mut out = vec![json!({ "role": "system", "content": sys_prompt })];
    // only include the most recent 12 turns to save tokens
    let start_idx = history.len().saturating_sub(12);
    for msg in &history[start_idx..] {
        let role = if msg.role == "assistant" {
            "assistant"
        } else {
            "user"
        };
        out.push(json!({ "role": role, "content": msg.content }));
    }
    // finally tack on the brand-new message the user just sent
    out.push(json!({ "role": "user", "content": user_message }));
    out
}

/* ---------- RESPONSE PARSERS ---------- */

// parse_openai_chat_json(raw) -> Result<(reply, prompt_tokens, completion_tokens), String>
// └── extracts text + token usage from groq/openrouter (openai-format) json responses
pub fn parse_openai_chat_json(raw: &str) -> Result<(String, i64, i64), String> {
    let v: Value = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    // walk choices[0].message.content and reject empty replies
    let reply = v
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(|s| s.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "missing choices[0].message.content".to_string())?
        .to_string();
    // pull token counts (default to 0 if the provider didn't include usage)
    let pt = v
        .get("usage")
        .and_then(|u| u.get("prompt_tokens"))
        .and_then(|n| n.as_i64())
        .unwrap_or(0);
    let ct = v
        .get("usage")
        .and_then(|u| u.get("completion_tokens"))
        .and_then(|n| n.as_i64())
        .unwrap_or(0);
    Ok((reply, pt, ct))
}

// parse_ollama_chat_json(raw) -> Result<(reply, prompt_tokens, completion_tokens), String>
// └── extracts text + token counts from local ollama /api/chat json responses
pub fn parse_ollama_chat_json(raw: &str) -> Result<(String, i64, i64), String> {
    let v: Value = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    let reply = v
        .get("message")
        .and_then(|m| m.get("content"))
        .and_then(|s| s.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "missing message.content".to_string())?
        .to_string();
    let pt = v
        .get("prompt_eval_count")
        .and_then(|n| n.as_i64())
        .unwrap_or(0);
    let ct = v.get("eval_count").and_then(|n| n.as_i64()).unwrap_or(0);
    Ok((reply, pt, ct))
}

fn http_post_json(
    host: &str,
    port: u16,
    path: &str,
    bearer_key: Option<&str>,
    body_json: &str,
    use_tls: bool,
) -> Result<String, String> {
    let addr = (host, port)
        .to_socket_addrs()
        .map_err(|e| e.to_string())?
        .next()
        .ok_or_else(|| format!("could not resolve {host}:{port}"))?;
    let timeout = Duration::from_secs(20);
    let tcp = TcpStream::connect_timeout(&addr, Duration::from_secs(5))
        .map_err(|e| e.to_string())?;
    let _ = tcp.set_read_timeout(Some(timeout));
    let _ = tcp.set_write_timeout(Some(timeout));

    let auth_hdr = match bearer_key {
        Some(k) => format!("Authorization: Bearer {k}\r\n"),
        None => String::new(),
    };
    let req = format!(
        "POST {path} HTTP/1.1\r\n\
         Host: {host}\r\n\
         {auth_hdr}\
         Content-Type: application/json\r\n\
         Accept: application/json\r\n\
         User-Agent: TahucchiDashboard/0.1\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\r\n\
         {body_json}",
        body_json.len()
    );

    let mut raw = Vec::new();
    if use_tls {
        let connector = TlsConnector::new().map_err(|e| e.to_string())?;
        let mut tls = connector.connect(host, tcp).map_err(|e| e.to_string())?;
        tls.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
        let _ = tls.read_to_end(&mut raw);
    } else {
        let mut stream = tcp;
        stream.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
        let _ = stream.read_to_end(&mut raw);
    }

    let sep = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| "invalid HTTP response".to_string())?;
    let header_str = std::str::from_utf8(&raw[..sep]).map_err(|e| e.to_string())?;
    let status_line = header_str.lines().next().unwrap_or_default();
    let body_raw = &raw[sep + 4..];
    let body_bytes = if header_str
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked")
    {
        decode_chunked(body_raw)
    } else {
        body_raw.to_vec()
    };
    let body_text = String::from_utf8_lossy(&body_bytes).to_string();

    if !status_line.contains(" 200 ") && !status_line.contains(" 201 ") {
        let snippet: String = body_text.chars().take(160).collect();
        return Err(format!("{status_line} ({snippet})"));
    }
    Ok(body_text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_messages_with_mood_and_caps_history() {
        let history: Vec<ChatMessage> = (0..18)
            .map(|i| ChatMessage {
                role: if i % 2 == 0 { "user" } else { "assistant" }.to_string(),
                content: format!("m{i}"),
            })
            .collect();
        let built = build_messages_json("playful", "likes tea", &history, "hello!");
        assert_eq!(built.len(), 14); // 1 system + 12 history + 1 current
        assert!(built[0]["content"]
            .as_str()
            .unwrap()
            .contains("playful"));
        assert_eq!(built[13]["content"], "hello!");
    }

    #[test]
    fn parses_openai_and_ollama_responses() {
        let oai = r#"{"choices":[{"message":{"content":"Hmph, fine."}}],"usage":{"prompt_tokens":40,"completion_tokens":12}}"#;
        assert_eq!(
            parse_openai_chat_json(oai).unwrap(),
            ("Hmph, fine.".to_string(), 40, 12)
        );
        let oll = r#"{"message":{"content":"Yo."},"prompt_eval_count":18,"eval_count":5}"#;
        assert_eq!(
            parse_ollama_chat_json(oll).unwrap(),
            ("Yo.".to_string(), 18, 5)
        );
    }
}
