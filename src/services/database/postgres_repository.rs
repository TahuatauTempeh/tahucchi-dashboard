// supabase postgresql repository implementation

// imports for trait, domain structs, tls connector, and postgres client
use super::repository_trait::BotRepository;
use crate::domain::{ChatRow, DbSnapshot, McWorld, ModelUsage, UsagePoint, UserProfile};
use native_tls::TlsConnector;
use postgres::{Client, NoTls};
use postgres_native_tls::MakeTlsConnector;

// wraps an open postgresql client connected to supabase
pub struct PostgresRepository {
    // underlying synchronous postgres connection
    client: Client,
}

impl PostgresRepository {
    // fn connect(raw_url: &str) -> Result<Self, String>
    // └── strips unsupported query parameters, enables tls for supabase, and connects
    pub fn connect(raw_url: &str) -> Result<Self, String> {
        // clean the url and decide whether tls is required
        let (clean_url, use_tls) = sanitizePostgresUrl(raw_url);

        // open a tls connection for supabase or plain tcp for local postgres
        let client = if use_tls {
            let tls_connector = TlsConnector::builder()
                .danger_accept_invalid_certs(true)
                .build()
                .map_err(|error| error.to_string())?;
            Client::connect(&clean_url, MakeTlsConnector::new(tls_connector))
                .map_err(|error| error.to_string())?
        } else {
            Client::connect(&clean_url, NoTls).map_err(|error| error.to_string())?
        };

        Ok(Self { client })
    }
}

impl BotRepository for PostgresRepository {
    // fn backendLabel(&self) -> &'static str
    // └── returns the display label for the postgres backend
    fn backendLabel(&self) -> &'static str {
        "Supabase (PostgreSQL)"
    }

    // fn fetchSnapshot(&mut self, today_timestamp, week_timestamp) -> Result<DbSnapshot, String>
    // └── queries every dashboard table from supabase and returns a fresh snapshot
    fn fetchSnapshot(&mut self, today_timestamp: f64, week_timestamp: f64) -> Result<DbSnapshot, String> {
        // start with a connected empty snapshot
        let mut snapshot = DbSnapshot {
            connected: true,
            backend_label: self.backendLabel().to_string(),
            ..Default::default()
        };

        // load mood, next mood shift time, and bot heartbeat from bot_state
        if let Ok(state_rows) = self
            .client
            .query("SELECT key, value, updated_at FROM bot_state", &[])
        {
            for row in state_rows {
                let key: String = row.get(0);
                let value: String = row.get(1);
                let updated_at: f64 = row.get(2);

                if key == "mood" {
                    snapshot.mood = value;
                } else if key == "mood_next_shift" {
                    snapshot.mood_next_shift = value.parse::<f64>().unwrap_or(0.0);
                } else if key == "bot_heartbeat" {
                    snapshot.bot_host = value;
                    snapshot.bot_heartbeat_at = updated_at;
                }
            }
        }

        // count total logged messages across all channels
        snapshot.total_messages_count = self
            .client
            .query_one("SELECT COUNT(*) FROM chat_history", &[])
            .map(|row| row.get::<_, i64>(0))
            .unwrap_or(0);

        // fetch the newest 150 messages then reverse so they read oldest-to-newest
        let message_rows = self
            .client
            .query(
                "SELECT id, channel_id, role, content, created_at FROM chat_history ORDER BY id DESC LIMIT 150",
                &[],
            )
            .map_err(|error| error.to_string())?;
        let mut messages: Vec<ChatRow> = message_rows
            .into_iter()
            .map(|row| ChatRow {
                id: row.get(0),
                channel_id: row.get(1),
                role: row.get(2),
                content: row.get(3),
                created_at: row.get(4),
            })
            .collect();
        messages.reverse();
        snapshot.messages = messages;

        // fetch tracked user profiles with creator pinned at the top
        let profile_rows = self
            .client
            .query(
                "SELECT user_id, username, display_name, traits, is_creator, is_offended, offended_reason, message_count, last_seen \
                 FROM user_profiles ORDER BY is_creator DESC, last_seen DESC",
                &[],
            )
            .map_err(|error| error.to_string())?;
        snapshot.profiles = profile_rows
            .into_iter()
            .map(|row| UserProfile {
                user_id: row.get(0),
                username: row.get(1),
                display_name: row.get(2),
                traits: row.get(3),
                is_creator: row.get(4),
                is_offended: row.get(5),
                offended_reason: row.get(6),
                message_count: row.get::<_, i32>(7) as i64,
                last_seen: row.get(8),
            })
            .collect();

        // fetch recent minecraft worlds when the table exists
        if let Ok(world_rows) = self.client.query(
            "SELECT world_id, world_name, host_type, last_seen FROM mc_worlds ORDER BY last_seen DESC LIMIT 10",
            &[],
        ) {
            snapshot.worlds = world_rows
                .into_iter()
                .map(|row| McWorld {
                    world_id: row.get(0),
                    world_name: row.get(1),
                    host_type: row.get(2),
                    last_seen: row.get(3),
                })
                .collect();
        }

        // shared aggregation sql for today and 7-day per-model usage totals
        let usage_sql = "\
            SELECT model, \
                   COUNT(*)::BIGINT, \
                   COALESCE(SUM(prompt_tokens), 0)::BIGINT, \
                   COALESCE(SUM(completion_tokens), 0)::BIGINT, \
                   COALESCE(SUM(total_tokens), 0)::BIGINT, \
                   COALESCE(SUM(CASE WHEN status_code = 429 THEN 1 ELSE 0 END), 0)::BIGINT \
            FROM usage_logs \
            WHERE created_at >= $1 \
            GROUP BY model \
            ORDER BY COALESCE(SUM(total_tokens), 0) DESC";

        if let Ok(rows) = self.client.query(usage_sql, &[&today_timestamp]) {
            snapshot.today_usage = rows.into_iter().map(mapPostgresUsage).collect();
        }
        if let Ok(rows) = self.client.query(usage_sql, &[&week_timestamp]) {
            snapshot.week_usage = rows.into_iter().map(mapPostgresUsage).collect();
        }

        // load up to 90 days of raw points for the interactive usage chart
        let history_since = today_timestamp - 89.0 * 86_400.0;
        if let Ok(rows) = self.client.query(
            "SELECT created_at, total_tokens::BIGINT, status_code::BIGINT \
             FROM usage_logs WHERE created_at >= $1 ORDER BY created_at ASC LIMIT 5000",
            &[&history_since],
        ) {
            snapshot.usage_history = rows
                .into_iter()
                .map(|row| UsagePoint {
                    created_at: row.get(0),
                    total_tokens: row.get(1),
                    status_code: row.get(2),
                })
                .collect();
        }

        Ok(snapshot)
    }

    // fn setMood(&mut self, mood_name: &str, timestamp: f64) -> Result<(), String>
    // └── upserts the active mood into bot_state
    fn setMood(&mut self, mood_name: &str, timestamp: f64) -> Result<(), String> {
        self.client
            .execute(
                "INSERT INTO bot_state (key, value, updated_at) VALUES ('mood', $1, $2) \
                 ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = EXCLUDED.updated_at",
                &[&mood_name, &timestamp],
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    // fn forgiveUser(&mut self, user_id: &str) -> Result<(), String>
    // └── clears is_offended and offended_reason for one user
    fn forgiveUser(&mut self, user_id: &str) -> Result<(), String> {
        self.client
            .execute(
                "UPDATE user_profiles SET is_offended = FALSE, offended_reason = '' WHERE user_id = $1",
                &[&user_id],
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    // fn updateTraits(&mut self, user_id: &str, traits_text: &str) -> Result<(), String>
    // └── updates the remembered traits string for one user
    fn updateTraits(&mut self, user_id: &str, traits_text: &str) -> Result<(), String> {
        self.client
            .execute(
                "UPDATE user_profiles SET traits = $1 WHERE user_id = $2",
                &[&traits_text, &user_id],
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    // fn saveChatTurn(...) -> Result<(), String>
    // └── commits user message, assistant reply, and usage row inside one atomic transaction
    fn saveChatTurn(
        &mut self,
        channel_id: &str,
        user_content: &str,
        assistant_content: &str,
        provider_name: &str,
        model_name: &str,
        prompt_tokens: i64,
        completion_tokens: i64,
        timestamp: f64,
    ) -> Result<(), String> {
        // begin an atomic transaction so partial writes cannot happen on disconnect
        let mut transaction = self.client.transaction().map_err(|error| error.to_string())?;

        // insert the user's message first
        transaction
            .execute(
                "INSERT INTO chat_history (channel_id, role, content, created_at) VALUES ($1, 'user', $2, $3)",
                &[&channel_id, &user_content, &timestamp],
            )
            .map_err(|error| error.to_string())?;

        // nudge assistant timestamp slightly forward so ordering stays deterministic
        let reply_timestamp = timestamp + 0.001;
        transaction
            .execute(
                "INSERT INTO chat_history (channel_id, role, content, created_at) VALUES ($1, 'assistant', $2, $3)",
                &[&channel_id, &assistant_content, &reply_timestamp],
            )
            .map_err(|error| error.to_string())?;

        // postgres usage_logs columns expect 32-bit integers
        let prompt_count = prompt_tokens.max(0) as i32;
        let completion_count = completion_tokens.max(0) as i32;
        let total_count = prompt_count.saturating_add(completion_count);
        transaction
            .execute(
                "INSERT INTO usage_logs (provider, model, prompt_tokens, completion_tokens, total_tokens, status_code, created_at) \
                 VALUES ($1, $2, $3, $4, $5, 200, $6)",
                &[
                    &provider_name,
                    &model_name,
                    &prompt_count,
                    &completion_count,
                    &total_count,
                    &reply_timestamp,
                ],
            )
            .map_err(|error| error.to_string())?;

        // commit all three inserts together
        transaction.commit().map_err(|error| error.to_string())
    }
}

// helper functions

// fn sanitizePostgresUrl(raw_url: &str) -> (String, bool)
// └── removes query parameters unsupported by rust-postgres and detects whether tls is needed
fn sanitizePostgresUrl(raw_url: &str) -> (String, bool) {
    let trimmed_url = raw_url.trim();

    if let Some((base_url, query_string)) = trimmed_url.split_once('?') {
        let use_tls = query_string.contains("sslmode=require")
            || query_string.contains("sslmode=verify")
            || base_url.contains("supabase");
        let kept_params: Vec<&str> = query_string
            .split('&')
            .filter(|pair| {
                let key = pair.split('=').next().unwrap_or("");
                matches!(key, "sslmode" | "connect_timeout" | "application_name")
            })
            .collect();
        let clean_url = if kept_params.is_empty() {
            base_url.to_string()
        } else {
            format!("{base_url}?{}", kept_params.join("&"))
        };
        (clean_url, use_tls)
    } else {
        (trimmed_url.to_string(), trimmed_url.contains("supabase"))
    }
}

// fn mapPostgresUsage(row: postgres::Row) -> ModelUsage
// └── converts one aggregated postgres row into a ModelUsage struct
fn mapPostgresUsage(row: postgres::Row) -> ModelUsage {
    ModelUsage {
        model: row.get(0),
        requests: row.get(1),
        prompt_tokens: row.get(2),
        completion_tokens: row.get(3),
        total_tokens: row.get(4),
        rate_limits: row.get(5),
    }
}
