//! SQLite ở `data/crawler.db` (xem `libs::paths::root`).
//! Mỗi tác vụ nền tự mở một connection bằng `open()` (rẻ, WAL cho đọc ghi song song),
//! không giữ connection chung để khỏi phải khóa Mutex giữa các thread.

use super::{Result, libs::paths};
use rusqlite::Connection;
use std::{path::Path, time::Duration};

/// Migration theo thứ tự, chỉ thêm vào cuối, không sửa bản đã phát hành.
/// `PRAGMA user_version` lưu số migration đã chạy.
const MIGRATIONS: &[&str] = &[
    // 1: job crawl và các trang đã tải. Bảng sẽ chốt lại khi làm tính năng crawl.
    "CREATE TABLE jobs (
        id         INTEGER PRIMARY KEY,
        url        TEXT NOT NULL,
        status     TEXT NOT NULL DEFAULT 'pending',
        created_at TEXT NOT NULL DEFAULT (datetime('now'))
    );
    CREATE TABLE pages (
        id          INTEGER PRIMARY KEY,
        job_id      INTEGER NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
        url         TEXT NOT NULL,
        status_code INTEGER,
        title       TEXT,
        fetched_at  TEXT NOT NULL DEFAULT (datetime('now')),
        UNIQUE (job_id, url)
    );",
];

/// Mở DB của app, tạo thư mục và chạy migration nếu cần.
pub fn open() -> Result<Connection> {
    open_at(&paths::dir("data")?.join("crawler.db"))
}

pub fn open_at(path: &Path) -> Result<Connection> {
    let mut conn = Connection::open(path)?;
    conn.busy_timeout(Duration::from_secs(5))?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "foreign_keys", true)?;
    migrate(&mut conn)?;
    Ok(conn)
}

fn migrate(conn: &mut Connection) -> Result<()> {
    let version: u32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let version = version as usize;
    if version > MIGRATIONS.len() {
        // DB do bản app mới hơn tạo: không đụng vào để khỏi hỏng dữ liệu.
        return Err(format!(
            "database version {version} is newer than this app ({})",
            MIGRATIONS.len()
        )
        .into());
    }
    for (ix, sql) in MIGRATIONS.iter().enumerate().skip(version) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", ix as u32 + 1)?;
        tx.commit()?;
        tracing::info!("database migrated to version {}", ix + 1);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn migrate_once_and_reopen() {
        let dir = std::env::temp_dir().join(format!("crawler-db-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.db");

        let conn = open_at(&path).unwrap();
        conn.execute("INSERT INTO jobs (url) VALUES ('https://example.com')", [])
            .unwrap();
        conn.execute(
            "INSERT INTO pages (job_id, url) VALUES (1, 'https://example.com')",
            [],
        )
        .unwrap();
        drop(conn);

        // Mở lại: không migrate lại, dữ liệu còn nguyên.
        let conn = open_at(&path).unwrap();
        let version: u32 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version as usize, MIGRATIONS.len());
        let pages: i64 = conn
            .query_row("SELECT count(*) FROM pages", [], |row| row.get(0))
            .unwrap();
        assert_eq!(pages, 1);

        // foreign_keys bật: xóa job thì xóa luôn page.
        conn.execute("DELETE FROM jobs", []).unwrap();
        let pages: i64 = conn
            .query_row("SELECT count(*) FROM pages", [], |row| row.get(0))
            .unwrap();
        assert_eq!(pages, 0);

        // DB của bản mới hơn: từ chối mở.
        conn.pragma_update(None, "user_version", MIGRATIONS.len() as u32 + 1)
            .unwrap();
        drop(conn);
        assert!(open_at(&path).is_err());

        fs::remove_dir_all(dir).unwrap();
    }
}
