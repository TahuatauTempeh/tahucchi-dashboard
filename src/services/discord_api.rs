use crate::domain::DiscordUserMeta;
use image::ImageFormat;
use native_tls::TlsConnector;
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

fn https_get(host: &str, path: &str, auth_bot_token: Option<&str>) -> Option<Vec<u8>> {
    let addr = (host, 443).to_socket_addrs().ok()?.next()?;
    let timeout = Duration::from_secs(3);
    let tcp = TcpStream::connect_timeout(&addr, timeout).ok()?;
    let _ = tcp.set_read_timeout(Some(timeout));
    let _ = tcp.set_write_timeout(Some(timeout));

    let connector = TlsConnector::new().ok()?;
    let mut tls = connector.connect(host, tcp).ok()?;

    let auth_hdr = match auth_bot_token {
        Some(tok) => format!("Authorization: Bot {tok}\r\n"),
        None => String::new(),
    };
    let req = format!(
        "GET {path} HTTP/1.1\r\n\
         Host: {host}\r\n\
         {auth_hdr}\
         User-Agent: TahucchiDashboard/0.1\r\n\
         Accept: */*\r\n\
         Connection: close\r\n\r\n"
    );
    tls.write_all(req.as_bytes()).ok()?;

    let mut raw = Vec::new();
    let _ = tls.read_to_end(&mut raw);
    parse_http_body(&raw)
}

fn parse_http_body(raw: &[u8]) -> Option<Vec<u8>> {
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
    if is_chunked {
        Some(decode_chunked(body_raw))
    } else {
        Some(body_raw.to_vec())
    }
}

/// Resolve a Discord numeric channel ID to `#channel-name` or `DM: @user` using the Bot token.
pub fn resolve_channel_name(bot_token: &str, channel_id: &str) -> Option<String> {
    let token = bot_token.trim();
    if token.is_empty() || channel_id.is_empty() || !channel_id.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let body = https_get(
        "discord.com",
        &format!("/api/v10/channels/{channel_id}"),
        Some(token),
    )?;
    let body_str = std::str::from_utf8(&body).ok()?;
    parse_channel_name_json(body_str)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedDiscordUser {
    pub display_name: Option<String>,
    pub username: Option<String>,
    pub is_bot: bool,
    pub accent_color: Option<[u8; 3]>,
    pub avatar_hash: Option<String>,
}

/// Fetch a Discord user's display name, handle, accent color, and 128px PNG avatar using the Bot token.
pub fn resolve_user_profile(bot_token: &str, user_id: &str) -> Option<DiscordUserMeta> {
    let token = bot_token.trim();
    if token.is_empty() || user_id.is_empty() || !user_id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }

    let body = https_get(
        "discord.com",
        &format!("/api/v10/users/{user_id}"),
        Some(token),
    )?;
    let body_str = std::str::from_utf8(&body).ok()?;
    let parsed = parse_user_meta_json(body_str)?;

    let avatar_path = match parsed.avatar_hash.as_deref() {
        Some(hash) if !hash.is_empty() => format!("/avatars/{user_id}/{hash}.png?size=128"),
        _ => {
            let idx = (user_id.parse::<u64>().unwrap_or(0) >> 22) % 6;
            format!("/embed/avatars/{idx}.png")
        }
    };

    let avatar_rgba = https_get("cdn.discordapp.com", &avatar_path, None).and_then(|png| {
        let img = image::load_from_memory_with_format(&png, ImageFormat::Png).ok()?;
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        Some((w as usize, h as usize, rgba.into_raw()))
    });

    Some(DiscordUserMeta {
        display_name: parsed.display_name,
        username: parsed.username,
        is_bot: parsed.is_bot,
        accent_color: parsed.accent_color,
        avatar_rgba,
    })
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

pub fn parse_user_meta_json(json_str: &str) -> Option<ParsedDiscordUser> {
    let v: Value = serde_json::from_str(json_str).ok()?;
    let username = v
        .get("username")
        .and_then(|s| s.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let global_name = v
        .get("global_name")
        .and_then(|s| s.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let display_name = global_name.or_else(|| username.clone());
    let is_bot = v.get("bot").and_then(|b| b.as_bool()).unwrap_or(false);
    let accent_color = v
        .get("accent_color")
        .and_then(|c| c.as_u64())
        .map(|c| [((c >> 16) & 0xff) as u8, ((c >> 8) & 0xff) as u8, (c & 0xff) as u8]);
    let avatar_hash = v
        .get("avatar")
        .and_then(|s| s.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);

    Some(ParsedDiscordUser {
        display_name,
        username,
        is_bot,
        accent_color,
        avatar_hash,
    })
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
        let body = parse_http_body(raw).unwrap();
        let text = std::str::from_utf8(&body).unwrap();
        assert_eq!(parse_channel_name_json(text), Some("#general".to_string()));
    }

    #[test]
    fn parses_discord_user_json() {
        let raw = r#"{"id":"12345","username":"kouooo","global_name":"Tahu","bot":false,"accent_color":15035969,"avatar":"a_deadbeef"}"#;
        let parsed = parse_user_meta_json(raw).unwrap();
        assert_eq!(parsed.display_name.as_deref(), Some("Tahu"));
        assert_eq!(parsed.username.as_deref(), Some("kouooo"));
        assert!(!parsed.is_bot);
        assert_eq!(parsed.accent_color, Some([0xe5, 0x6e, 0x41]));
        assert_eq!(parsed.avatar_hash.as_deref(), Some("a_deadbeef"));
    }
}
