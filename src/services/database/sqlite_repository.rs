// local sqlite repository fallback implementation

// imports for trait, domain models, rusqlite connection, and path handling
use super::repository_trait::BotRepository;
use crate::domain::{ChatRow, DbSnapshot, ModelUsage, UsagePoint, UserProfile};
use rusqlite::Connection;
use std::path::PathBuf;

// wraps a local sqlite database file (used when DATABASE_URL is absent)
pub struct SqliteRepository {
    // open rusqlite connection
    connection: Connection,
}

impl SqliteRepository {
    // fn open(database_path: &PathBuf) -> Result<Self, String>
    // └── opens the sqlite database file on disk
    pub fn open(database_path: &PathBuf) -> Result<Self, String> {
        let connection = Connection::open(database_path).map_err(|error| error.to_string())?;
        Ok(Self { connection })
    }

    // fn fromConnection(connection: Connection) -> Self
    // └── constructs a repository from an in-memory sqlite connection for unit tests
    #[cfg(test)]
    pub fn fromConnection(connection: Connection) -> Self {
        Self { connection }
    }
}

impl BotRepository for SqliteRepository {
    // fn backendLabel(&self) -> &'static str
    // └── returns the display label for the local sqlite backend
    fn backendLabel(&self) -> &'static str {
        "Local SQLite"
    }

    // fn fetchSnapshot(&mut self, today_timestamp, week_timestamp) -> Result<DbSnapshot, String>
    // └── reads mood, heartbeat, chats, profiles, and usage metrics from local sqlite
    fn fetchSnapshot(&mut self, today_timestamp: f64, week_timestamp: f64) -> Result<DbSnapshot, String> {
        let mut snapshot = DbSnapshot {
            connected: true,
            backend_label: self.backendLabel().to_string(),
            ..Default::default()
        };

        // load mood and heartbeat entries from bot_state
        if let Ok(mut statement) = self
            .connection
            .prepare("SELECT key, value, updated_at FROM bot_state")
        {
            if let Ok(rows) = statement.query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, f64>(2)?,
                ))
            }) {
                for entry in rows.flatten() {
                    if entry.0 == "mood" {
                        snapshot.mood = entry.1;
                    } else if entry.0 == "mood_next_shift" {
                        snapshot.mood_next_shift = entry.1.parse::<f64>().unwrap_or(0.0);
                    } else if entry.0 == "bot_heartbeat" {
                        snapshot.bot_host = entry.1;
                        snapshot.bot_heartbeat_at = entry.2;
                    }
                }
            }
        }

        // count total chat history rows
        snapshot.total_messages_count = self
            .connection
            .query_row("SELECT COUNT(*) FROM chat_history", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap_or(0);

        // read newest 150 chat messages then reverse to chronological order
        if let Ok(mut statement) = self.connection.prepare(
            "SELECT id, channel_id, role, content, created_at FROM chat_history ORDER BY id DESC LIMIT 150",
        ) {
            if let Ok(rows) = statement.query_map([], |row| {
                Ok(ChatRow {
                    id: row.get(0)?,
                    channel_id: row.get(1)?,
                    role: row.get(2)?,
                    content: row.get(3)?,
                    created_at: row.get(4)?,
                })
            }) {
                let mut messages: Vec<ChatRow> = rows.filter_map(Result::ok).collect();
                messages.reverse();
                snapshot.messages = messages;
            }
        }

        // read tracked user profiles with creator first
        if let Ok(mut statement) = self.connection.prepare(
            "SELECT user_id, username, display_name, traits, is_creator, is_offended, offended_reason, message_count, last_seen \
             FROM user_profiles ORDER BY is_creator DESC, last_seen DESC",
        ) {
            if let Ok(rows) = statement.query_map([], |row| {
                Ok(UserProfile {
                    user_id: row.get(0)?,
                    username: row.get(1)?,
                    display_name: row.get(2)?,
                    traits: row.get(3)?,
                    is_creator: row.get::<_, i64>(4)? != 0,
                    is_offended: row.get::<_, i64>(5)? != 0,
                    offended_reason: row.get(6)?,
                    message_count: row.get(7)?,
                    last_seen: row.get(8)?,
                })
            }) {
                snapshot.profiles = rows.filter_map(Result::ok).collect();
            }
        }

        // aggregate per-model usage totals for today and the past 7 days
        let usage_sql = "\
            SELECT model, \
                   COUNT(*), \
                   COALESCE(SUM(prompt_tokens), 0), \
                   COALESCE(SUM(completion_tokens), 0), \
                   COALESCE(SUM(total_tokens), 0), \
                   COALESCE(SUM(CASE WHEN status_code = 429 THEN 1 ELSE 0 END), 0) \
            FROM usage_logs \
            WHERE created_at >= ?1 \
            GROUP BY model \
            ORDER BY COALESCE(SUM(total_tokens), 0) DESC";

        if let Ok(mut statement) = self.connection.prepare(usage_sql) {
            if let Ok(rows) = statement.query_map([today_timestamp], mapSqliteUsage) {
                snapshot.today_usage = rows.filter_map(Result::ok).collect();
            }
            if let Ok(rows) = statement.query_map([week_timestamp], mapSqliteUsage) {
                snapshot.week_usage = rows.filter_map(Result::ok).collect();
            }
        }

        // fetch up to 90 days of raw usage points for the chart
        let history_since = today_timestamp - 89.0 * 86_400.0;
        if let Ok(mut statement) = self.connection.prepare(
            "SELECT created_at, total_tokens, status_code \
             FROM usage_logs WHERE created_at >= ?1 ORDER BY created_at ASC LIMIT 5000",
        ) {
            if let Ok(rows) = statement.query_map([history_since], |row| {
                Ok(UsagePoint {
                    created_at: row.get(0)?,
                    total_tokens: row.get(1)?,
                    status_code: row.get(2)?,
                })
            }) {
                snapshot.usage_history = rows.filter_map(Result::ok).collect();
            }
        }

        Ok(snapshot)
    }

    // fn setMood(&mut self, mood_name: &str, timestamp: f64) -> Result<(), String>
    // └── writes the active mood into bot_state
    fn setMood(&mut self, mood_name: &str, timestamp: f64) -> Result<(), String> {
        self.connection
            .execute(
                "INSERT OR REPLACE INTO bot_state (key, value, updated_at) VALUES ('mood', ?1, ?2)",
                rusqlite::params![mood_name, timestamp],
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    // fn forgiveUser(&mut self, user_id: &str) -> Result<(), String>
    // └── clears grudge flags for one user
    fn forgiveUser(&mut self, user_id: &str) -> Result<(), String> {
        self.connection
            .execute(
                "UPDATE user_profiles SET is_offended = 0, offended_reason = '' WHERE user_id = ?1",
                rusqlite::params![user_id],
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    // fn updateTraits(&mut self, user_id: &str, traits_text: &str) -> Result<(), String>
    // └── updates remembered traits text for one user
    fn updateTraits(&mut self, user_id: &str, traits_text: &str) -> Result<(), String> {
        self.connection
            .execute(
                "UPDATE user_profiles SET traits = ?1 WHERE user_id = ?2",
                rusqlite::params![traits_text, user_id],
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    // fn saveChatTurn(...) -> Result<(), String>
    // └── inserts user message, assistant reply, and usage row into local sqlite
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
        self.connection
            .execute(
                "INSERT INTO chat_history (channel_id, role, content, created_at) VALUES (?1, 'user', ?2, ?3)",
                rusqlite::params![channel_id, user_content, timestamp],
            )
            .map_err(|error| error.to_string())?;

        // nudge assistant timestamp slightly so reply sorts after prompt
        let reply_timestamp = timestamp + 0.001;
        self.connection
            .execute(
                "INSERT INTO chat_history (channel_id, role, content, created_at) VALUES (?1, 'assistant', ?2, ?3)",
                rusqlite::params![channel_id, assistant_content, reply_timestamp],
            )
            .map_err(|error| error.to_string())?;

        let prompt_count = prompt_tokens.max(0);
        let completion_count = completion_tokens.max(0);
        let total_count = prompt_count + completion_count;
        self.connection
            .execute(
                "INSERT INTO usage_logs (provider, model, prompt_tokens, completion_tokens, total_tokens, status_code, created_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, 200, ?6)",
                rusqlite::params![
                    provider_name,
                    model_name,
                    prompt_count,
                    completion_count,
                    total_count,
                    reply_timestamp
                ],
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
    }
}

// row mapper helper

// fn mapSqliteUsage(row: &rusqlite::Row<'_>) -> rusqlite::Result<ModelUsage>
// └── maps one aggregated sqlite row into a ModelUsage struct
fn mapSqliteUsage(row: &rusqlite::Row<'_>) -> rusqlite::Result<ModelUsage> {
    Ok(ModelUsage {
        model: row.get(0)?,
        requests: row.get(1)?,
        prompt_tokens: row.get(2)?,
        completion_tokens: row.get(3)?,
        total_tokens: row.get(4)?,
        rate_limits: row.get(5)?,
    })
}

// unit tests

#[cfg(test)]
mod tests {
    // bring sqlite repository and trait into test scope
    use super::*;

    // fn sqliteRepositoryReadsAndUpdatesSnapshot()
    // └── verifies reading, mood change, forgive, trait edits, and chat turn saving in memory
    #[test]
    fn sqlite_repository_reads_and_updates_snapshot() {
        let connection = Connection::open_in_memory().unwrap();
        connection
            .execute_batch(
                "
                CREATE TABLE bot_state (key TEXT PRIMARY KEY, value TEXT NOT NULL, updated_at REAL NOT NULL DEFAULT 0);
                CREATE TABLE chat_history (id INTEGER PRIMARY KEY AUTOINCREMENT, channel_id TEXT NOT NULL, role TEXT NOT NULL, content TEXT NOT NULL, created_at REAL NOT NULL DEFAULT 0);
                CREATE TABLE user_profiles (user_id TEXT PRIMARY KEY, username TEXT NOT NULL, display_name TEXT NOT NULL, traits TEXT NOT NULL DEFAULT '', is_creator INTEGER NOT NULL DEFAULT 0, is_offended INTEGER NOT NULL DEFAULT 0, offended_reason TEXT NOT NULL DEFAULT '', message_count INTEGER NOT NULL DEFAULT 0, last_seen REAL NOT NULL DEFAULT 0);
                CREATE TABLE usage_logs (id INTEGER PRIMARY KEY AUTOINCREMENT, provider TEXT NOT NULL, model TEXT NOT NULL, prompt_tokens INTEGER NOT NULL DEFAULT 0, completion_tokens INTEGER NOT NULL DEFAULT 0, total_tokens INTEGER NOT NULL DEFAULT 0, status_code INTEGER NOT NULL DEFAULT 200, created_at REAL NOT NULL DEFAULT 0);

                INSERT INTO bot_state VALUES ('mood', 'chill', 100.0);
                INSERT INTO bot_state VALUES ('bot_heartbeat', 'wispbyte', 999.0);
                INSERT INTO user_profiles VALUES ('1', 'friend', 'Friend', 'likes coffee', 0, 1, 'teased too hard', 5, 200.0);
                INSERT INTO usage_logs (provider, model, prompt_tokens, completion_tokens, total_tokens, status_code, created_at)
                VALUES ('groq', 'openai/gpt-oss-120b', 300, 40, 340, 200, 1000.0);
                ",
            )
            .unwrap();

        let mut repository = SqliteRepository::fromConnection(connection);
        let initial_snapshot = repository.fetchSnapshot(500.0, 500.0).unwrap();
        assert_eq!(initial_snapshot.mood, "chill");
        assert_eq!(initial_snapshot.bot_host, "wispbyte");
        assert_eq!(initial_snapshot.bot_heartbeat_at, 999.0);
        assert_eq!(initial_snapshot.profiles.len(), 1);
        assert!(initial_snapshot.profiles[0].is_offended);
        assert_eq!(initial_snapshot.today_usage[0].total_tokens, 340);

        repository.setMood("playful", 200.0).unwrap();
        repository.forgiveUser("1").unwrap();
        repository.updateTraits("1", "likes coffee | chill").unwrap();
        repository
            .saveChatTurn(
                "chats",
                "hello",
                "hi there",
                "groq",
                "openai/gpt-oss-120b",
                12,
                8,
                1001.0,
            )
            .unwrap();

        let updated_snapshot = repository.fetchSnapshot(500.0, 500.0).unwrap();
        assert_eq!(updated_snapshot.mood, "playful");
        assert!(!updated_snapshot.profiles[0].is_offended);
        assert_eq!(updated_snapshot.profiles[0].traits, "likes coffee | chill");
        assert_eq!(updated_snapshot.messages.len(), 2);
        assert_eq!(updated_snapshot.messages[0].channel_id, "chats");
        assert_eq!(updated_snapshot.messages[1].content, "hi there");
        assert_eq!(updated_snapshot.today_usage[0].total_tokens, 360);
    }
}
