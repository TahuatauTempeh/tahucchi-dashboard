// direct http/tls chat client for groq, openrouter, and local ollama

// imports for chat types, prompt/response helpers, chunked decoding, and sockets
use super::chat_types::{ChatReplyResult, ChatRequestConfig};
use super::prompt_builder::{buildMessagesJson, parseOllamaChatJson, parseOpenAiChatJson};
use crate::services::discord::decodeChunked;
use native_tls::TlsConnector;
use serde_json::json;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

// chat request dispatcher

// fn sendChatRequest(request_config: &ChatRequestConfig) -> Result<ChatReplyResult, String>
// └── sends one chat turn to ollama in local mode, or groq with openrouter fallback in cloud mode
pub fn sendChatRequest(request_config: &ChatRequestConfig) -> Result<ChatReplyResult, String> {
    // record start time so we can measure reply latency
    let start_instant = Instant::now();

    // assemble system prompt, capped history, and new user message
    let messages_json = buildMessagesJson(
        &request_config.mood,
        &request_config.creator_traits,
        &request_config.history,
        &request_config.user_message,
    );

    // local mode sends plain http straight to ollama on localhost:11434
    if request_config.chat_mode == "local" {
        let model_name = if request_config.ollama_model.trim().is_empty() {
            "qwen2.5:3b"
        } else {
            request_config.ollama_model.trim()
        };

        let request_payload = json!({
            "model": model_name,
            "messages": messages_json,
            "stream": false,
        })
        .to_string();

        let response_body =
            httpPostJson("127.0.0.1", 11434, "/api/chat", None, &request_payload, false)?;
        let (reply_text, prompt_tokens, completion_tokens) = parseOllamaChatJson(&response_body)?;

        return Ok(ChatReplyResult {
            reply: reply_text,
            provider: "ollama".to_string(),
            model: model_name.to_string(),
            prompt_tokens,
            completion_tokens,
            elapsed_ms: start_instant.elapsed().as_millis() as u64,
        });
    }

    // collect errors so we can display all failed providers together
    let mut error_messages = Vec::new();

    // try groq first when GROQ_API_KEY is configured
    if let Some(api_key) = request_config
        .groq_api_key
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
    {
        let model_name = if request_config.groq_model.trim().is_empty() {
            "openai/gpt-oss-120b"
        } else {
            request_config.groq_model.trim()
        };

        let request_payload = json!({
            "model": model_name,
            "messages": messages_json,
            "temperature": 0.85,
            "max_tokens": 280,
        })
        .to_string();

        match httpPostJson(
            "api.groq.com",
            443,
            "/openai/v1/chat/completions",
            Some(api_key),
            &request_payload,
            true,
        ) {
            Ok(response_body) => match parseOpenAiChatJson(&response_body) {
                Ok((reply_text, prompt_tokens, completion_tokens)) => {
                    return Ok(ChatReplyResult {
                        reply: reply_text,
                        provider: "groq".to_string(),
                        model: model_name.to_string(),
                        prompt_tokens,
                        completion_tokens,
                        elapsed_ms: start_instant.elapsed().as_millis() as u64,
                    });
                }
                Err(error) => error_messages.push(format!("Groq parse: {error}")),
            },
            Err(error) => error_messages.push(format!("Groq: {error}")),
        }
    }

    // try openrouter as fallback when OPENROUTER_API_KEY is configured
    if let Some(api_key) = request_config
        .openrouter_api_key
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
    {
        let model_name = if request_config.openrouter_model.trim().is_empty() {
            "openrouter/free"
        } else {
            request_config.openrouter_model.trim()
        };

        let request_payload = json!({
            "model": model_name,
            "messages": messages_json,
            "temperature": 0.85,
            "max_tokens": 280,
        })
        .to_string();

        match httpPostJson(
            "openrouter.ai",
            443,
            "/api/v1/chat/completions",
            Some(api_key),
            &request_payload,
            true,
        ) {
            Ok(response_body) => match parseOpenAiChatJson(&response_body) {
                Ok((reply_text, prompt_tokens, completion_tokens)) => {
                    return Ok(ChatReplyResult {
                        reply: reply_text,
                        provider: "openrouter".to_string(),
                        model: model_name.to_string(),
                        prompt_tokens,
                        completion_tokens,
                        elapsed_ms: start_instant.elapsed().as_millis() as u64,
                    });
                }
                Err(error) => error_messages.push(format!("OpenRouter parse: {error}")),
            },
            Err(error) => error_messages.push(format!("OpenRouter: {error}")),
        }
    }

    // return a helpful error message explaining what to configure
    if error_messages.is_empty() {
        Err("No GROQ_API_KEY or OPENROUTER_API_KEY configured in .env (or switch Chat Mode to Local Ollama in Settings).".to_string())
    } else {
        Err(error_messages.join(" | "))
    }
}

// raw http/https post helper

// fn httpPostJson(host, port, path, bearer_key, body_json, use_tls) -> Result<String, String>
// └── performs a minimal http/1.1 json post using tcpstream and optional native tls
fn httpPostJson(
    host: &str,
    port: u16,
    path: &str,
    bearer_key: Option<&str>,
    body_json: &str,
    use_tls: bool,
) -> Result<String, String> {
    // resolve host:port to a socket address
    let socket_address = (host, port)
        .to_socket_addrs()
        .map_err(|error| error.to_string())?
        .next()
        .ok_or_else(|| format!("could not resolve {host}:{port}"))?;

    // allow generous 20s read/write timeout while llms generate tokens
    let io_timeout = Duration::from_secs(20);
    let tcp_stream = TcpStream::connect_timeout(&socket_address, Duration::from_secs(5))
        .map_err(|error| error.to_string())?;
    let _ = tcp_stream.set_read_timeout(Some(io_timeout));
    let _ = tcp_stream.set_write_timeout(Some(io_timeout));

    // add bearer authorization header when calling cloud apis
    let auth_header = match bearer_key {
        Some(key) => format!("Authorization: Bearer {key}\r\n"),
        None => String::new(),
    };

    // format the complete http/1.1 post request
    let http_request = format!(
        "POST {path} HTTP/1.1\r\n\
         Host: {host}\r\n\
         {auth_header}\
         Content-Type: application/json\r\n\
         Accept: application/json\r\n\
         User-Agent: TahucchiDashboard/0.1\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\r\n\
         {body_json}",
        body_json.len()
    );

    // send over tls for cloud hosts or plain tcp for localhost ollama
    let mut raw_response = Vec::new();
    if use_tls {
        let tls_connector = TlsConnector::new().map_err(|error| error.to_string())?;
        let mut tls_stream = tls_connector
            .connect(host, tcp_stream)
            .map_err(|error| error.to_string())?;
        tls_stream
            .write_all(http_request.as_bytes())
            .map_err(|error| error.to_string())?;
        let _ = tls_stream.read_to_end(&mut raw_response);
    } else {
        let mut plain_stream = tcp_stream;
        plain_stream
            .write_all(http_request.as_bytes())
            .map_err(|error| error.to_string())?;
        let _ = plain_stream.read_to_end(&mut raw_response);
    }

    // locate header/body separator
    let header_separator = raw_response
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or_else(|| "invalid HTTP response".to_string())?;
    let header_text =
        std::str::from_utf8(&raw_response[..header_separator]).map_err(|error| error.to_string())?;
    let status_line = header_text.lines().next().unwrap_or_default();

    // decode chunked transfer encoding if present
    let raw_body = &raw_response[header_separator + 4..];
    let body_bytes = if header_text
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked")
    {
        decodeChunked(raw_body)
    } else {
        raw_body.to_vec()
    };
    let body_text = String::from_utf8_lossy(&body_bytes).to_string();

    // surface non-200/201 responses with a short snippet for debugging
    if !status_line.contains(" 200 ") && !status_line.contains(" 201 ") {
        let snippet: String = body_text.chars().take(160).collect();
        return Err(format!("{status_line} ({snippet})"));
    }

    Ok(body_text)
}

// compatibility alias while callers migrate
pub use sendChatRequest as send_chat_request;
