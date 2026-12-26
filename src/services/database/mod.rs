// database service module exports

// split repository trait, postgres backend, sqlite backend, and background worker
pub mod database_worker;
pub mod postgres_repository;
pub mod repository_trait;
pub mod sqlite_repository;

// re-export public database types and helpers cleanly
#[allow(unused_imports)]
pub use database_worker::{nowEpoch, DbCommand, DbEvent, DbWorker};
#[allow(unused_imports)]
pub use postgres_repository::PostgresRepository;
#[allow(unused_imports)]
pub use repository_trait::BotRepository;
#[allow(unused_imports)]
pub use sqlite_repository::SqliteRepository;

// temporary compatibility alias while callers migrate
pub use database_worker::now_epoch;
