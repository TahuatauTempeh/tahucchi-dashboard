use native_tls::TlsConnector;
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

/// Resolve a Discord numeric channel ID to `#channel-name` or `DM: @user` using the Bot token.
pub fn resolve_channel_name(bot_token: &str, channel_id: &str) -> Option<String> {
    let token = bot_token.trim();
    if token.is_empty() || channel_id.is_empty() || !channel_id.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }

    let addr = ("discord.com", 443).to_socket_addrs().ok()?.next()?;
    let timeout = Duration::from_secs(3);
    let tcp = TcpStream::connect_timeout(&addr, timeout).ok()?;
    let _ = tcp.set_read_timeout(Some(timeout));
    let _ = tcp.set_write_timeout(Some(timeout));

    let connector = TlsConnector::new().ok()?;
    let mut tls = connector.connect("discord.com", tcp).ok()?;

    let req = format!(
        "GET /api/v10/channels/{channel_id} HTTP/1.1\r\n\
         Host: discord.com\r\n\
         Authorization: Bot {token}\r\n\
         User-Agent: TahucchiDashboard/0.1\r\n\
         Accept: application/json\r\n\
         Connection: close\r\n\r\n"
    );
    tls.write_all(req.as_bytes()).ok()?;

    let mut raw = Vec::new();
    let _ = tls.read_to_end(&mut raw);
    parse_http_channel_response(&raw)
}

fn parse_http_channel_response(raw: &[u8]) -> Option<String> {
    let sep = raw.windows(4).position(|w| w == b"\r\n\r\n")?;
    let header_str = std::str::from_utf8(&raw[..sep]).ok()?;
    let status_line = header_str.lines().next()?;
    if !status_line.contains(" 200 ") {
        return None;
    }

    let body_raw = &raw[sep + 4..];
    let is_chunked = header_str
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked");
    let body_bytes = if is_chunked {
        decode_chunked(body_raw)
    } else {
        body_raw.to_vec()
    };
    let body_str = std::str::from_utf8(&body_bytes).ok()?;
    parse_channel_name_json(body_str)
}

pub fn decode_chunked(mut data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let Some(crlf) = data.windows(2).position(|w| w == b"\r\n") else {
            break;
        };
        let Ok(size_str) = std::str::from_utf8(&data[..crlf]) else {
            break;
        };
        let hex = size_str.split(';').next().unwrap_or("").trim();
        let Ok(len) = usize::from_str_radix(hex, 16) else {
            break;
        };
        data = &data[crlf + 2..];
        if len == 0 || data.len() < len {
            break;
        }
        out.extend_from_slice(&data[..len]);
        data = &data[len..];
        if data.starts_with(b"\r\n") {
            data = &data[2..];
        }
    }
    out
}

pub fn parse_channel_name_json(json_str: &str) -> Option<String> {
    let v: Value = serde_json::from_str(json_str).ok()?;
    if let Some(name) = v.get("name").and_then(|n| n.as_str()) {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            return Some(format!("#{trimmed}"));
        }
    }
    if let Some(user) = v
        .get("recipients")
        .and_then(|r| r.as_array())
        .and_then(|a| a.first())
        .and_then(|u| u.get("username"))
        .and_then(|u| u.as_str())
    {
        let trimmed = user.trim();
        if !trimmed.is_empty() {
            return Some(format!("DM: @{trimmed}"));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_guild_and_dm_channel_json() {
        assert_eq!(
            parse_channel_name_json(r#"{"id":"123","type":0,"name":"bots-living-room"}"#),
            Some("#bots-living-room".to_string())
        );
        assert_eq!(
            parse_channel_name_json(r#"{"id":"456","type":1,"recipients":[{"username":"kouooo"}]}"#),
            Some("DM: @kouooo".to_string())
        );
    }

    #[test]
    fn decodes_chunked_http_response() {
        let raw = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n12\r\n{\"name\":\"general\"}\r\n0\r\n\r\n";
        assert_eq!(
            parse_http_channel_response(raw),
            Some("#general".to_string())
        );
    }
}
