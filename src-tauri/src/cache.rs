//! SQLite cache of raw API responses, so the app opens instantly and still works offline.

use crate::error::AppError;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;

pub struct Cache {
    conn: Connection,
}

impl Cache {
    pub fn open(path: &Path) -> Result<Self, AppError> {
        Self::init(Connection::open(path)?)
    }

    fn init(conn: Connection) -> Result<Self, AppError> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS http_cache (
                 key        TEXT PRIMARY KEY,
                 fetched_at INTEGER NOT NULL,
                 body       TEXT NOT NULL
             );",
        )?;
        Ok(Cache { conn })
    }

    /// `(fetched_at, body)` for `key`, if present.
    pub fn get(&self, key: &str) -> Result<Option<(i64, String)>, AppError> {
        Ok(self
            .conn
            .query_row("SELECT fetched_at, body FROM http_cache WHERE key = ?1", params![key], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?)
    }

    pub fn put(&self, key: &str, fetched_at: i64, body: &str) -> Result<(), AppError> {
        self.conn.execute(
            "INSERT INTO http_cache (key, fetched_at, body) VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET fetched_at = excluded.fetched_at, body = excluded.body",
            params![key, fetched_at, body],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_and_replaces_entries() {
        let cache = Cache::init(Connection::open_in_memory().unwrap()).unwrap();
        assert_eq!(cache.get("k").unwrap(), None);
        cache.put("k", 100, "first").unwrap();
        assert_eq!(cache.get("k").unwrap(), Some((100, "first".to_string())));
        cache.put("k", 200, "second").unwrap();
        assert_eq!(cache.get("k").unwrap(), Some((200, "second".to_string())));
        assert_eq!(cache.get("other").unwrap(), None);
    }
}
