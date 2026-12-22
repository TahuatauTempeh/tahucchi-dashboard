// --- FILE PURPOSE ---
// Lightweight Discord REST API v10 client (zero extra HTTP crates).
// Fetches guild lists, channel names, user profiles, the bot's own @me avatar,
// and decodes PNG icons/avatars plus HTTP chunked responses.

use crate::domain::{DiscordGuild, DiscordUserMeta};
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedChannel {
    pub name: String,
    pub guild_id: Option<String>,
}

/// Resolve a Discord numeric channel ID to `#channel-name` / `DM: @user` and its optional `guild_id`.
pub fn resolve_channel_info(bot_token: &str, channel_id: &str) -> Option<ResolvedChannel> {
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
    parse_channel_info_json(body_str)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedDiscordUser {
    pub display_name: Option<String>,
    pub username: Option<String>,
    pub is_bot: bool,
    pub accent_color: Option<[u8; 3]>,
    pub avatar_hash: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedGuild {
    pub guild_id: String,
    pub name: String,
    pub icon_hash: Option<String>,
}

/// Fetch all Discord guilds/servers the bot belongs to, plus their icon PNGs and cached member IDs.
pub fn fetch_bot_guilds(bot_token: &str) -> Vec<DiscordGuild> {
    let token = bot_token.trim();
    if token.is_empty() {
        return Vec::new();
    }

    let Some(body) = https_get("discord.com", "/api/v10/users/@me/guilds", Some(token)) else {
        return Vec::new();
    };
    let Ok(body_str) = std::str::from_utf8(&body) else {
        return Vec::new();
    };

    let parsed = parse_guilds_json(body_str);
    let mut out = Vec::with_capacity(parsed.len());
    for g in parsed {
        let icon_rgba = g.icon_hash.as_deref().and_then(|hash| {
            let png = https_get(
                "cdn.discordapp.com",
                &format!("/icons/{}/{hash}.png?size=128", g.guild_id),
                None,
            )?;
            let img = image::load_from_memory_with_format(&png, ImageFormat::Png).ok()?;
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            Some((w as usize, h as usize, rgba.into_raw()))
        });

        let member_ids = https_get(
            "discord.com",
            &format!("/api/v10/guilds/{}/members?limit=100", g.guild_id),
            Some(token),
        )
        .and_then(|bytes| std::str::from_utf8(&bytes).ok().map(parse_guild_member_ids_json))
        .unwrap_or_default();

        out.push(DiscordGuild {
            guild_id: g.guild_id,
            name: g.name,
            icon_rgba,
            member_ids,
        });
    }
    out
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

/// Fetch the bot's own Discord profile (`@me`) including its 128px PNG avatar using the Bot token.
pub fn resolve_bot_profile(bot_token: &str) -> Option<DiscordUserMeta> {
    let token = bot_token.trim();
    if token.is_empty() {
        return None;
    }

    let body = https_get("discord.com", "/api/v10/users/@me", Some(token))?;
    let body_str = std::str::from_utf8(&body).ok()?;
    let (user_id, parsed) = parse_bot_me_json(body_str)?;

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

pub fn parse_bot_me_json(json_str: &str) -> Option<(String, ParsedDiscordUser)> {
    let v: Value = serde_json::from_str(json_str).ok()?;
    let id = v
        .get("id")
        .and_then(|s| s.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())?
        .to_string();
    let parsed = parse_user_meta_json(json_str)?;
    Some((id, parsed))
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

pub fn parse_channel_info_json(json_str: &str) -> Option<ResolvedChannel> {
    let v: Value = serde_json::from_str(json_str).ok()?;
    let guild_id = v
        .get("guild_id")
        .and_then(|g| g.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);

    if let Some(name) = v.get("name").and_then(|n| n.as_str()) {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            return Some(ResolvedChannel {
                name: format!("#{trimmed}"),
                guild_id,
            });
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
            return Some(ResolvedChannel {
                name: format!("DM: @{trimmed}"),
                guild_id,
            });
        }
    }
    None
}

pub fn parse_guilds_json(json_str: &str) -> Vec<ParsedGuild> {
    let Ok(Value::Array(items)) = serde_json::from_str::<Value>(json_str) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in items {
        let Some(guild_id) = item
            .get("id")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let Some(name) = item
            .get("name")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let icon_hash = item
            .get("icon")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);

        out.push(ParsedGuild {
            guild_id: guild_id.to_string(),
            name: name.to_string(),
            icon_hash,
        });
    }
    out
}

pub fn parse_guild_member_ids_json(json_str: &str) -> Vec<String> {
    let Ok(Value::Array(items)) = serde_json::from_str::<Value>(json_str) else {
        return Vec::new();
    };
    items
        .into_iter()
        .filter_map(|item| {
            item.get("user")
                .and_then(|u| u.get("id"))
                .and_then(|id| id.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned)
        })
        .collect()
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
            parse_channel_info_json(
                r#"{"id":"123","type":0,"guild_id":"999","name":"bots-living-room"}"#
            ),
            Some(ResolvedChannel {
                name: "#bots-living-room".to_string(),
                guild_id: Some("999".to_string()),
            })
        );
        assert_eq!(
            parse_channel_info_json(r#"{"id":"456","type":1,"recipients":[{"username":"kouooo"}]}"#),
            Some(ResolvedChannel {
                name: "DM: @kouooo".to_string(),
                guild_id: None,
            })
        );
    }

    #[test]
    fn parses_guilds_and_member_ids_json() {
        let guilds = parse_guilds_json(
            r#"[{"id":"111","name":"Twilight","icon":"ico_1"},{"id":"222","name":"Dev","icon":null}]"#,
        );
        assert_eq!(guilds.len(), 2);
        assert_eq!(guilds[0].guild_id, "111");
        assert_eq!(guilds[0].name, "Twilight");
        assert_eq!(guilds[0].icon_hash.as_deref(), Some("ico_1"));
        assert_eq!(guilds[1].icon_hash, None);

        let members = parse_guild_member_ids_json(
            r#"[{"user":{"id":"10"}},{"user":{"id":"20"}}]"#,
        );
        assert_eq!(members, vec!["10".to_string(), "20".to_string()]);
    }

    #[test]
    fn decodes_chunked_http_response() {
        let raw = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n12\r\n{\"name\":\"general\"}\r\n0\r\n\r\n";
        let body = parse_http_body(raw).unwrap();
        let text = std::str::from_utf8(&body).unwrap();
        assert_eq!(
            parse_channel_info_json(text),
            Some(ResolvedChannel {
                name: "#general".to_string(),
                guild_id: None,
            })
        );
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

    #[test]
    fn parses_bot_me_json() {
        let raw = r#"{"id":"987654321","username":"Tahucchi","bot":true,"avatar":"abc123"}"#;
        let (id, parsed) = parse_bot_me_json(raw).unwrap();
        assert_eq!(id, "987654321");
        assert_eq!(parsed.username.as_deref(), Some("Tahucchi"));
        assert!(parsed.is_bot);
        assert_eq!(parsed.avatar_hash.as_deref(), Some("abc123"));
    }
}
