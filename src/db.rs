use chrono::Local;
use native_tls::TlsConnector;
use postgres::{Client, NoTls};
use postgres_native_tls::MakeTlsConnector;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct ChatRow {
    pub id: i64,
    pub channel_id: String,
    pub role: String,
    pub content: String,
    pub created_at: f64,
}

#[derive(Clone, Debug)]
pub struct UserProfile {
    pub user_id: String,
    pub username: String,
    pub display_name: String,
    pub traits: String,
    pub is_creator: bool,
    pub is_offended: bool,
    pub offended_reason: String,
    pub message_count: i64,
    pub last_seen: f64,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct McWorld {
    pub world_id: String,
    pub world_name: String,
    pub host_type: String,
    pub last_seen: f64,
}

#[derive(Clone, Debug)]
pub struct ModelUsage {
    pub model: String,
    pub requests: i64,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub total_tokens: i64,
    pub rate_limits: i64,
}

#[derive(Clone, Debug, Default)]
pub struct DbSnapshot {
    pub connected: bool,
    pub backend_label: String,
    pub error: Option<String>,
    pub mood: String,
    pub mood_next_shift: f64,
    pub messages: Vec<ChatRow>,
    pub profiles: Vec<UserProfile>,
    pub worlds: Vec<McWorld>,
    pub today_usage: Vec<ModelUsage>,
    pub week_usage: Vec<ModelUsage>,
    pub total_messages_count: i64,
}

pub enum DbCommand {
    Configure {
        database_url: Option<String>,
        sqlite_path: PathBuf,
    },
    Refresh,
    SetMood(String),
    ForgiveUser(String),
    UpdateTraits {
        user_id: String,
        traits: String,
    },
}

pub enum DbEvent {
    Snapshot(DbSnapshot),
    ActionStatus { ok: bool, message: String },
}

enum Backend {
    Postgres(Client),
    Sqlite(Connection),
}

pub struct DbWorker {
    tx: Sender<DbCommand>,
    rx: Receiver<DbEvent>,
}

impl DbWorker {
    pub fn spawn(database_url: Option<String>, sqlite_path: PathBuf) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<DbCommand>();
        let (evt_tx, evt_rx) = mpsc::channel::<DbEvent>();

        thread::spawn(move || {
            let mut db_url = database_url;
            let mut sq_path = sqlite_path;
            let mut backend = connect_backend(&db_url, &sq_path, &evt_tx);
            let snap = fetch_snapshot(&mut backend, &db_url, &sq_path);
            let _ = evt_tx.send(DbEvent::Snapshot(snap));

            while let Ok(cmd) = cmd_rx.recv() {
                match cmd {
                    DbCommand::Configure {
                        database_url,
                        sqlite_path,
                    } => {
                        db_url = database_url;
                        sq_path = sqlite_path;
                        backend = connect_backend(&db_url, &sq_path, &evt_tx);
                        let snap = fetch_snapshot(&mut backend, &db_url, &sq_path);
                        let _ = evt_tx.send(DbEvent::Snapshot(snap));
                    }
                    DbCommand::Refresh => {
                        if backend.is_none() {
                            backend = connect_backend(&db_url, &sq_path, &evt_tx);
                        }
                        let snap = fetch_snapshot(&mut backend, &db_url, &sq_path);
                        let _ = evt_tx.send(DbEvent::Snapshot(snap));
                    }
                    DbCommand::SetMood(mood) => {
                        if backend.is_none() {
                            backend = connect_backend(&db_url, &sq_path, &evt_tx);
                        }
                        let res = run_set_mood(&mut backend, &mood);
                        match res {
                            Ok(()) => {
                                let _ = evt_tx.send(DbEvent::ActionStatus {
                                    ok: true,
                                    message: format!("Mood updated to '{mood}'."),
                                });
                            }
                            Err(err) => {
                                backend = None;
                                let _ = evt_tx.send(DbEvent::ActionStatus {
                                    ok: false,
                                    message: format!("Failed to update mood: {err}"),
                                });
                            }
                        }
                        let snap = fetch_snapshot(&mut backend, &db_url, &sq_path);
                        let _ = evt_tx.send(DbEvent::Snapshot(snap));
                    }
                    DbCommand::ForgiveUser(user_id) => {
                        if backend.is_none() {
                            backend = connect_backend(&db_url, &sq_path, &evt_tx);
                        }
                        match run_forgive(&mut backend, &user_id) {
                            Ok(()) => {
                                let _ = evt_tx.send(DbEvent::ActionStatus {
                                    ok: true,
                                    message: "Cleared grudge for user.".to_string(),
                                });
                            }
                            Err(err) => {
                                backend = None;
                                let _ = evt_tx.send(DbEvent::ActionStatus {
                                    ok: false,
                                    message: format!("Failed to clear grudge: {err}"),
                                });
                            }
                        }
                        let snap = fetch_snapshot(&mut backend, &db_url, &sq_path);
                        let _ = evt_tx.send(DbEvent::Snapshot(snap));
                    }
                    DbCommand::UpdateTraits { user_id, traits } => {
                        if backend.is_none() {
                            backend = connect_backend(&db_url, &sq_path, &evt_tx);
                        }
                        match run_update_traits(&mut backend, &user_id, &traits) {
                            Ok(()) => {
                                let _ = evt_tx.send(DbEvent::ActionStatus {
                                    ok: true,
                                    message: "Saved updated traits.".to_string(),
                                });
                            }
                            Err(err) => {
                                backend = None;
                                let _ = evt_tx.send(DbEvent::ActionStatus {
                                    ok: false,
                                    message: format!("Failed to save traits: {err}"),
                                });
                            }
                        }
                        let snap = fetch_snapshot(&mut backend, &db_url, &sq_path);
                        let _ = evt_tx.send(DbEvent::Snapshot(snap));
                    }
                }
            }
        });

        Self { tx: cmd_tx, rx: evt_rx }
    }

    pub fn send(&self, cmd: DbCommand) {
        let _ = self.tx.send(cmd);
    }

    pub fn poll_events(&self) -> Vec<DbEvent> {
        let mut out = Vec::new();
        while let Ok(evt) = self.rx.try_recv() {
            out.push(evt);
        }
        out
    }
}

fn sanitize_pg_url(raw: &str) -> (String, bool) {
    let trimmed = raw.trim();
    if let Some((base, query)) = trimmed.split_once('?') {
        let use_tls = query.contains("sslmode=require")
            || query.contains("sslmode=verify")
            || base.contains("supabase");
        let kept: Vec<&str> = query
            .split('&')
            .filter(|kv| {
                let k = kv.split('=').next().unwrap_or("");
                matches!(k, "sslmode" | "connect_timeout" | "application_name")
            })
            .collect();
        let clean = if kept.is_empty() {
            base.to_string()
        } else {
            format!("{base}?{}", kept.join("&"))
        };
        (clean, use_tls)
    } else {
        (trimmed.to_string(), trimmed.contains("supabase"))
    }
}

fn connect_backend(
    db_url: &Option<String>,
    sqlite_path: &PathBuf,
    evt_tx: &Sender<DbEvent>,
) -> Option<Backend> {
    if let Some(raw_url) = db_url.as_ref().filter(|s| !s.trim().is_empty()) {
        let (clean_url, use_tls) = sanitize_pg_url(raw_url);
        let pg_res = if use_tls {
            TlsConnector::builder()
                .build()
                .map_err(|e| e.to_string())
                .and_then(|tls| {
                    Client::connect(&clean_url, MakeTlsConnector::new(tls))
                        .map_err(|e| e.to_string())
                })
        } else {
            Client::connect(&clean_url, NoTls).map_err(|e| e.to_string())
        };
        match pg_res {
            Ok(client) => return Some(Backend::Postgres(client)),
            Err(err) => {
                let _ = evt_tx.send(DbEvent::Snapshot(DbSnapshot {
                    connected: false,
                    backend_label: "Supabase (Error)".to_string(),
                    error: Some(err),
                    ..Default::default()
                }));
                return None;
            }
        }
    }

    if sqlite_path.exists() {
        if let Ok(conn) = Connection::open(sqlite_path) {
            return Some(Backend::Sqlite(conn));
        }
    }
    None
}

fn now_epoch() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

fn local_day_bounds() -> (f64, f64) {
    let now_local = Local::now();
    let start_today = now_local
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|dt| dt.and_local_timezone(Local).single())
        .map(|dt| dt.timestamp() as f64)
        .unwrap_or_else(|| now_epoch() - 86_400.0);
    let week_ago = start_today - 6.0 * 86_400.0;
    (start_today, week_ago)
}

fn fetch_snapshot(
    backend: &mut Option<Backend>,
    db_url: &Option<String>,
    sqlite_path: &PathBuf,
) -> DbSnapshot {
    let mut snap = DbSnapshot::default();
    let Some(b) = backend.as_mut() else {
        snap.backend_label = if db_url.as_ref().is_some_and(|u| !u.trim().is_empty()) {
            "Supabase (Disconnected)".to_string()
        } else if sqlite_path.exists() {
            "SQLite (Disconnected)".to_string()
        } else {
            "No Database Configured".to_string()
        };
        return snap;
    };

    let (today_ts, week_ts) = local_day_bounds();

    match b {
        Backend::Postgres(client) => {
            snap.backend_label = "Supabase (PostgreSQL)".to_string();
            match fetch_pg(client, today_ts, week_ts, &mut snap) {
                Ok(()) => snap.connected = true,
                Err(err) => {
                    snap.connected = false;
                    snap.error = Some(err);
                    *backend = None;
                }
            }
        }
        Backend::Sqlite(conn) => {
            snap.backend_label = "Local SQLite".to_string();
            match fetch_sqlite(conn, today_ts, week_ts, &mut snap) {
                Ok(()) => snap.connected = true,
                Err(err) => {
                    snap.connected = false;
                    snap.error = Some(err);
                    *backend = None;
                }
            }
        }
    }
    snap
}

fn fetch_pg(
    client: &mut Client,
    today_ts: f64,
    week_ts: f64,
    snap: &mut DbSnapshot,
) -> Result<(), String> {
    if let Ok(rows) = client.query("SELECT key, value FROM bot_state", &[]) {
        for r in rows {
            let k: String = r.get(0);
            let v: String = r.get(1);
            if k == "mood" {
                snap.mood = v;
            } else if k == "mood_next_shift" {
                snap.mood_next_shift = v.parse::<f64>().unwrap_or(0.0);
            }
        }
    }

    snap.total_messages_count = client
        .query_one("SELECT COUNT(*) FROM chat_history", &[])
        .map(|r| r.get::<_, i64>(0))
        .unwrap_or(0);

    let msg_rows = client
        .query(
            "SELECT id, channel_id, role, content, created_at FROM chat_history ORDER BY id DESC LIMIT 150",
            &[],
        )
        .map_err(|e| e.to_string())?;
    let mut msgs: Vec<ChatRow> = msg_rows
        .into_iter()
        .map(|r| ChatRow {
            id: r.get(0),
            channel_id: r.get(1),
            role: r.get(2),
            content: r.get(3),
            created_at: r.get(4),
        })
        .collect();
    msgs.reverse();
    snap.messages = msgs;

    let prof_rows = client
        .query(
            "SELECT user_id, username, display_name, traits, is_creator, is_offended, offended_reason, message_count, last_seen \
             FROM user_profiles ORDER BY is_creator DESC, last_seen DESC",
            &[],
        )
        .map_err(|e| e.to_string())?;
    snap.profiles = prof_rows
        .into_iter()
        .map(|r| UserProfile {
            user_id: r.get(0),
            username: r.get(1),
            display_name: r.get(2),
            traits: r.get(3),
            is_creator: r.get(4),
            is_offended: r.get(5),
            offended_reason: r.get(6),
            message_count: r.get::<_, i32>(7) as i64,
            last_seen: r.get(8),
        })
        .collect();

    if let Ok(world_rows) = client.query(
        "SELECT world_id, world_name, host_type, last_seen FROM mc_worlds ORDER BY last_seen DESC LIMIT 10",
        &[],
    ) {
        snap.worlds = world_rows
            .into_iter()
            .map(|r| McWorld {
                world_id: r.get(0),
                world_name: r.get(1),
                host_type: r.get(2),
                last_seen: r.get(3),
            })
            .collect();
    }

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

    if let Ok(rows) = client.query(usage_sql, &[&today_ts]) {
        snap.today_usage = rows.into_iter().map(map_pg_usage).collect();
    }
    if let Ok(rows) = client.query(usage_sql, &[&week_ts]) {
        snap.week_usage = rows.into_iter().map(map_pg_usage).collect();
    }

    Ok(())
}

fn map_pg_usage(r: postgres::Row) -> ModelUsage {
    ModelUsage {
        model: r.get(0),
        requests: r.get(1),
        prompt_tokens: r.get(2),
        completion_tokens: r.get(3),
        total_tokens: r.get(4),
        rate_limits: r.get(5),
    }
}

fn fetch_sqlite(
    conn: &Connection,
    today_ts: f64,
    week_ts: f64,
    snap: &mut DbSnapshot,
) -> Result<(), String> {
    if let Ok(mut stmt) = conn.prepare("SELECT key, value FROM bot_state") {
        if let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
            for r in rows.flatten() {
                if r.0 == "mood" {
                    snap.mood = r.1;
                } else if r.0 == "mood_next_shift" {
                    snap.mood_next_shift = r.1.parse::<f64>().unwrap_or(0.0);
                }
            }
        }
    }

    snap.total_messages_count = conn
        .query_row("SELECT COUNT(*) FROM chat_history", [], |r| r.get::<_, i64>(0))
        .unwrap_or(0);

    let mut stmt = conn
        .prepare("SELECT id, channel_id, role, content, created_at FROM chat_history ORDER BY id DESC LIMIT 150")
        .map_err(|e| e.to_string())?;
    let mut msgs: Vec<ChatRow> = stmt
        .query_map([], |r| {
            Ok(ChatRow {
                id: r.get(0)?,
                channel_id: r.get(1)?,
                role: r.get(2)?,
                content: r.get(3)?,
                created_at: r.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .collect();
    msgs.reverse();
    snap.messages = msgs;

    let mut pstmt = conn
        .prepare(
            "SELECT user_id, username, display_name, traits, is_creator, is_offended, offended_reason, message_count, last_seen \
             FROM user_profiles ORDER BY is_creator DESC, last_seen DESC",
        )
        .map_err(|e| e.to_string())?;
    snap.profiles = pstmt
        .query_map([], |r| {
            Ok(UserProfile {
                user_id: r.get(0)?,
                username: r.get(1)?,
                display_name: r.get(2)?,
                traits: r.get(3)?,
                is_creator: r.get::<_, i64>(4)? != 0,
                is_offended: r.get::<_, i64>(5)? != 0,
                offended_reason: r.get(6)?,
                message_count: r.get(7)?,
                last_seen: r.get(8)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .collect();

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

    if let Ok(mut ustmt) = conn.prepare(usage_sql) {
        if let Ok(rows) = ustmt.query_map([today_ts], map_sqlite_usage) {
            snap.today_usage = rows.filter_map(Result::ok).collect();
        }
        if let Ok(rows) = ustmt.query_map([week_ts], map_sqlite_usage) {
            snap.week_usage = rows.filter_map(Result::ok).collect();
        }
    }

    Ok(())
}

fn map_sqlite_usage(r: &rusqlite::Row<'_>) -> rusqlite::Result<ModelUsage> {
    Ok(ModelUsage {
        model: r.get(0)?,
        requests: r.get(1)?,
        prompt_tokens: r.get(2)?,
        completion_tokens: r.get(3)?,
        total_tokens: r.get(4)?,
        rate_limits: r.get(5)?,
    })
}

fn run_set_mood(backend: &mut Option<Backend>, mood: &str) -> Result<(), String> {
    let ts = now_epoch();
    match backend.as_mut() {
        Some(Backend::Postgres(client)) => {
            client
                .execute(
                    "INSERT INTO bot_state (key, value, updated_at) VALUES ('mood', $1, $2) \
                     ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = EXCLUDED.updated_at",
                    &[&mood, &ts],
                )
                .map_err(|e| e.to_string())?;
            Ok(())
        }
        Some(Backend::Sqlite(conn)) => {
            conn.execute(
                "INSERT OR REPLACE INTO bot_state (key, value, updated_at) VALUES ('mood', ?1, ?2)",
                rusqlite::params![mood, ts],
            )
            .map_err(|e| e.to_string())?;
            Ok(())
        }
        None => Err("Not connected to database".to_string()),
    }
}

fn run_forgive(backend: &mut Option<Backend>, user_id: &str) -> Result<(), String> {
    match backend.as_mut() {
        Some(Backend::Postgres(client)) => {
            client
                .execute(
                    "UPDATE user_profiles SET is_offended = FALSE, offended_reason = '' WHERE user_id = $1",
                    &[&user_id],
                )
                .map_err(|e| e.to_string())?;
            Ok(())
        }
        Some(Backend::Sqlite(conn)) => {
            conn.execute(
                "UPDATE user_profiles SET is_offended = 0, offended_reason = '' WHERE user_id = ?1",
                rusqlite::params![user_id],
            )
            .map_err(|e| e.to_string())?;
            Ok(())
        }
        None => Err("Not connected to database".to_string()),
    }
}

fn run_update_traits(
    backend: &mut Option<Backend>,
    user_id: &str,
    traits: &str,
) -> Result<(), String> {
    match backend.as_mut() {
        Some(Backend::Postgres(client)) => {
            client
                .execute(
                    "UPDATE user_profiles SET traits = $1 WHERE user_id = $2",
                    &[&traits, &user_id],
                )
                .map_err(|e| e.to_string())?;
            Ok(())
        }
        Some(Backend::Sqlite(conn)) => {
            conn.execute(
                "UPDATE user_profiles SET traits = ?1 WHERE user_id = ?2",
                rusqlite::params![traits, user_id],
            )
            .map_err(|e| e.to_string())?;
            Ok(())
        }
        None => Err("Not connected to database".to_string()),
    }
}
