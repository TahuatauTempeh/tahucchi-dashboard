// discord rest api v10 client and json parsers

// imports for http client, domain structs, png decoding, and json parsing
use super::http_client::httpsGet;
use crate::domain::{DiscordGuild, DiscordUserMeta};
use image::ImageFormat;
use serde_json::Value;

// resolved friendly name and optional guild id for one discord channel
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedChannel {
    // formatted label such as "#general" or "DM: @username"
    pub name: String,
    // parent server snowflake id (None for direct messages)
    pub guild_id: Option<String>,
}

// parsed user fields extracted from discord api json before avatar download
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedDiscordUser {
    // display name (global_name falling back to username)
    pub display_name: Option<String>,
    // discord handle username
    pub username: Option<String>,
    // true if this account is a bot
    pub is_bot: bool,
    // optional profile banner accent rgb triplet
    pub accent_color: Option<[u8; 3]>,
    // optional avatar hash used to build the cdn url
    pub avatar_hash: Option<String>,
}

// parsed guild fields extracted from /users/@me/guilds json
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedGuild {
    // discord guild snowflake id
    pub guild_id: String,
    // guild display name
    pub name: String,
    // optional icon hash used to build the cdn url
    pub icon_hash: Option<String>,
}

// discord api fetchers

// fn resolveChannelInfo(bot_token: &str, channel_id: &str) -> Option<ResolvedChannel>
// └── resolves a numeric discord channel id into "#name" or "DM: @user" plus its guild id
pub fn resolveChannelInfo(bot_token: &str, channel_id: &str) -> Option<ResolvedChannel> {
    let trimmed_token = bot_token.trim();

    // skip empty tokens or non-numeric channel ids (like "chats" or "mc:<world>")
    if trimmed_token.is_empty()
        || channel_id.is_empty()
        || !channel_id.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }

    let response_bytes = httpsGet(
        "discord.com",
        &format!("/api/v10/channels/{channel_id}"),
        Some(trimmed_token),
    )?;
    let body_text = std::str::from_utf8(&response_bytes).ok()?;
    parseChannelInfoJson(body_text)
}

// fn fetchBotGuilds(bot_token: &str) -> Vec<DiscordGuild>
// └── fetches every server the bot belongs to along with its icon png and member ids
pub fn fetchBotGuilds(bot_token: &str) -> Vec<DiscordGuild> {
    let trimmed_token = bot_token.trim();
    if trimmed_token.is_empty() {
        return Vec::new();
    }

    let Some(response_bytes) =
        httpsGet("discord.com", "/api/v10/users/@me/guilds", Some(trimmed_token))
    else {
        return Vec::new();
    };
    let Ok(body_text) = std::str::from_utf8(&response_bytes) else {
        return Vec::new();
    };

    let parsed_guilds = parseGuildsJson(body_text);
    let mut result_guilds = Vec::with_capacity(parsed_guilds.len());

    for guild in parsed_guilds {
        // download and decode guild icon png when the server has one
        let icon_rgba = guild.icon_hash.as_deref().and_then(|hash| {
            let png_bytes = httpsGet(
                "cdn.discordapp.com",
                &format!("/icons/{}/{hash}.png?size=128", guild.guild_id),
                None,
            )?;
            let decoded_image = image::load_from_memory_with_format(&png_bytes, ImageFormat::Png).ok()?;
            let rgba_image = decoded_image.to_rgba8();
            let (image_width, image_height) = rgba_image.dimensions();
            Some((image_width as usize, image_height as usize, rgba_image.into_raw()))
        });

        // fetch up to 100 member ids so the servers tab can filter profiles per server
        let member_ids = httpsGet(
            "discord.com",
            &format!("/api/v10/guilds/{}/members?limit=100", guild.guild_id),
            Some(trimmed_token),
        )
        .and_then(|bytes| std::str::from_utf8(&bytes).ok().map(parseGuildMemberIdsJson))
        .unwrap_or_default();

        result_guilds.push(DiscordGuild {
            guild_id: guild.guild_id,
            name: guild.name,
            icon_rgba,
            member_ids,
        });
    }

    result_guilds
}

// fn resolveUserProfile(bot_token: &str, user_id: &str) -> Option<DiscordUserMeta>
// └── fetches a discord user's name, handle, accent color, and 128px avatar png
pub fn resolveUserProfile(bot_token: &str, user_id: &str) -> Option<DiscordUserMeta> {
    let trimmed_token = bot_token.trim();
    if trimmed_token.is_empty()
        || user_id.is_empty()
        || !user_id.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }

    let response_bytes = httpsGet(
        "discord.com",
        &format!("/api/v10/users/{user_id}"),
        Some(trimmed_token),
    )?;
    let body_text = std::str::from_utf8(&response_bytes).ok()?;
    let parsed_user = parseUserMetaJson(body_text)?;

    // download avatar png (or discord default embed avatar when no custom hash is set)
    let avatar_rgba = fetchAvatarRgba(user_id, parsed_user.avatar_hash.as_deref());

    Some(DiscordUserMeta {
        display_name: parsed_user.display_name,
        username: parsed_user.username,
        is_bot: parsed_user.is_bot,
        accent_color: parsed_user.accent_color,
        avatar_rgba,
    })
}

// fn resolveBotProfile(bot_token: &str) -> Option<DiscordUserMeta>
// └── fetches the bot account's own @me profile including its 128px avatar png
pub fn resolveBotProfile(bot_token: &str) -> Option<DiscordUserMeta> {
    let trimmed_token = bot_token.trim();
    if trimmed_token.is_empty() {
        return None;
    }

    let response_bytes = httpsGet("discord.com", "/api/v10/users/@me", Some(trimmed_token))?;
    let body_text = std::str::from_utf8(&response_bytes).ok()?;
    let (user_id, parsed_user) = parseBotMeJson(body_text)?;
    let avatar_rgba = fetchAvatarRgba(&user_id, parsed_user.avatar_hash.as_deref());

    Some(DiscordUserMeta {
        display_name: parsed_user.display_name,
        username: parsed_user.username,
        is_bot: parsed_user.is_bot,
        accent_color: parsed_user.accent_color,
        avatar_rgba,
    })
}

// fn fetchAvatarRgba(user_id: &str, avatar_hash: Option<&str>) -> Option<(usize, usize, Vec<u8>)>
// └── downloads a discord avatar png from the cdn and decodes it to raw rgba bytes
fn fetchAvatarRgba(user_id: &str, avatar_hash: Option<&str>) -> Option<(usize, usize, Vec<u8>)> {
    let avatar_path = match avatar_hash {
        Some(hash) if !hash.is_empty() => format!("/avatars/{user_id}/{hash}.png?size=128"),
        _ => {
            // discord assigns default avatars using (user_id >> 22) % 6
            let default_index = (user_id.parse::<u64>().unwrap_or(0) >> 22) % 6;
            format!("/embed/avatars/{default_index}.png")
        }
    };

    let png_bytes = httpsGet("cdn.discordapp.com", &avatar_path, None)?;
    let decoded_image = image::load_from_memory_with_format(&png_bytes, ImageFormat::Png).ok()?;
    let rgba_image = decoded_image.to_rgba8();
    let (image_width, image_height) = rgba_image.dimensions();
    Some((image_width as usize, image_height as usize, rgba_image.into_raw()))
}

// json parsers

// fn parseBotMeJson(json_text: &str) -> Option<(String, ParsedDiscordUser)>
// └── parses the bot's /users/@me json into (user_id, ParsedDiscordUser)
pub fn parseBotMeJson(json_text: &str) -> Option<(String, ParsedDiscordUser)> {
    let parsed_value: Value = serde_json::from_str(json_text).ok()?;
    let user_id = parsed_value
        .get("id")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|text| !text.is_empty())?
        .to_string();
    let parsed_user = parseUserMetaJson(json_text)?;
    Some((user_id, parsed_user))
}

// fn parseChannelInfoJson(json_text: &str) -> Option<ResolvedChannel>
// └── parses a discord channel object into "#channel" or "DM: @username"
pub fn parseChannelInfoJson(json_text: &str) -> Option<ResolvedChannel> {
    let parsed_value: Value = serde_json::from_str(json_text).ok()?;
    let guild_id = parsed_value
        .get("guild_id")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(ToOwned::to_owned);

    // regular guild channel name
    if let Some(channel_name) = parsed_value.get("name").and_then(|value| value.as_str()) {
        let trimmed_name = channel_name.trim();
        if !trimmed_name.is_empty() {
            return Some(ResolvedChannel {
                name: format!("#{trimmed_name}"),
                guild_id,
            });
        }
    }

    // direct message channel falls back to the first recipient's username
    if let Some(recipient_name) = parsed_value
        .get("recipients")
        .and_then(|value| value.as_array())
        .and_then(|list| list.first())
        .and_then(|user| user.get("username"))
        .and_then(|value| value.as_str())
    {
        let trimmed_name = recipient_name.trim();
        if !trimmed_name.is_empty() {
            return Some(ResolvedChannel {
                name: format!("DM: @{trimmed_name}"),
                guild_id,
            });
        }
    }

    None
}

// fn parseGuildsJson(json_text: &str) -> Vec<ParsedGuild>
// └── parses the /users/@me/guilds array into ParsedGuild entries
pub fn parseGuildsJson(json_text: &str) -> Vec<ParsedGuild> {
    let Ok(Value::Array(items)) = serde_json::from_str::<Value>(json_text) else {
        return Vec::new();
    };
    let mut parsed_guilds = Vec::new();

    for item in items {
        let Some(guild_id) = item
            .get("id")
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|text| !text.is_empty())
        else {
            continue;
        };
        let Some(name) = item
            .get("name")
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|text| !text.is_empty())
        else {
            continue;
        };
        let icon_hash = item
            .get("icon")
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(ToOwned::to_owned);

        parsed_guilds.push(ParsedGuild {
            guild_id: guild_id.to_string(),
            name: name.to_string(),
            icon_hash,
        });
    }

    parsed_guilds
}

// fn parseGuildMemberIdsJson(json_text: &str) -> Vec<String>
// └── extracts user id strings from the guild members list json
pub fn parseGuildMemberIdsJson(json_text: &str) -> Vec<String> {
    let Ok(Value::Array(items)) = serde_json::from_str::<Value>(json_text) else {
        return Vec::new();
    };

    items
        .into_iter()
        .filter_map(|item| {
            item.get("user")
                .and_then(|user| user.get("id"))
                .and_then(|id| id.as_str())
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(ToOwned::to_owned)
        })
        .collect()
}

// fn parseUserMetaJson(json_text: &str) -> Option<ParsedDiscordUser>
// └── extracts display name, username, bot flag, accent color, and avatar hash from user json
pub fn parseUserMetaJson(json_text: &str) -> Option<ParsedDiscordUser> {
    let parsed_value: Value = serde_json::from_str(json_text).ok()?;
    let username = parsed_value
        .get("username")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(ToOwned::to_owned);
    let global_name = parsed_value
        .get("global_name")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(ToOwned::to_owned);
    let display_name = global_name.or_else(|| username.clone());
    let is_bot = parsed_value
        .get("bot")
        .and_then(|value| value.as_bool())
        .unwrap_or(false);
    let accent_color = parsed_value
        .get("accent_color")
        .and_then(|value| value.as_u64())
        .map(|color| {
            [
                ((color >> 16) & 0xff) as u8,
                ((color >> 8) & 0xff) as u8,
                (color & 0xff) as u8,
            ]
        });
    let avatar_hash = parsed_value
        .get("avatar")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(ToOwned::to_owned);

    Some(ParsedDiscordUser {
        display_name,
        username,
        is_bot,
        accent_color,
        avatar_hash,
    })
}

// compatibility aliases while callers migrate
pub use fetchBotGuilds as fetch_bot_guilds;
pub use resolveBotProfile as resolve_bot_profile;
pub use resolveChannelInfo as resolve_channel_info;
pub use resolveUserProfile as resolve_user_profile;

// unit tests

#[cfg(test)]
mod tests {
    // bring discord parsers and http body helper into test scope
    use super::super::http_client::parseHttpBody;
    use super::*;

    #[test]
    fn parses_guild_and_dm_channel_json() {
        assert_eq!(
            parseChannelInfoJson(
                r#"{"id":"123","type":0,"guild_id":"999","name":"bots-living-room"}"#
            ),
            Some(ResolvedChannel {
                name: "#bots-living-room".to_string(),
                guild_id: Some("999".to_string()),
            })
        );
        assert_eq!(
            parseChannelInfoJson(r#"{"id":"456","type":1,"recipients":[{"username":"kouooo"}]}"#),
            Some(ResolvedChannel {
                name: "DM: @kouooo".to_string(),
                guild_id: None,
            })
        );
    }

    #[test]
    fn parses_guilds_and_member_ids_json() {
        let guilds = parseGuildsJson(
            r#"[{"id":"111","name":"Twilight","icon":"ico_1"},{"id":"222","name":"Dev","icon":null}]"#,
        );
        assert_eq!(guilds.len(), 2);
        assert_eq!(guilds[0].guild_id, "111");
        assert_eq!(guilds[0].name, "Twilight");
        assert_eq!(guilds[0].icon_hash.as_deref(), Some("ico_1"));
        assert_eq!(guilds[1].icon_hash, None);

        let member_ids =
            parseGuildMemberIdsJson(r#"[{"user":{"id":"10"}},{"user":{"id":"20"}}]"#);
        assert_eq!(member_ids, vec!["10".to_string(), "20".to_string()]);
    }

    #[test]
    fn decodes_chunked_http_response() {
        let raw_response = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n12\r\n{\"name\":\"general\"}\r\n0\r\n\r\n";
        let body = parseHttpBody(raw_response).unwrap();
        let text = std::str::from_utf8(&body).unwrap();
        assert_eq!(
            parseChannelInfoJson(text),
            Some(ResolvedChannel {
                name: "#general".to_string(),
                guild_id: None,
            })
        );
    }

    #[test]
    fn parses_discord_user_json() {
        let raw_json = r#"{"id":"12345","username":"kouooo","global_name":"Tahu","bot":false,"accent_color":15035969,"avatar":"a_deadbeef"}"#;
        let parsed = parseUserMetaJson(raw_json).unwrap();
        assert_eq!(parsed.display_name.as_deref(), Some("Tahu"));
        assert_eq!(parsed.username.as_deref(), Some("kouooo"));
        assert!(!parsed.is_bot);
        assert_eq!(parsed.accent_color, Some([0xe5, 0x6e, 0x41]));
        assert_eq!(parsed.avatar_hash.as_deref(), Some("a_deadbeef"));
    }

    #[test]
    fn parses_bot_me_json() {
        let raw_json =
            r#"{"id":"987654321","username":"Tahucchi","bot":true,"avatar":"abc123"}"#;
        let (user_id, parsed) = parseBotMeJson(raw_json).unwrap();
        assert_eq!(user_id, "987654321");
        assert_eq!(parsed.username.as_deref(), Some("Tahucchi"));
        assert!(parsed.is_bot);
        assert_eq!(parsed.avatar_hash.as_deref(), Some("abc123"));
    }
}
