# Decisions

Format and rules: `memory/README.md`. Newest at the bottom.
Add `rejected:` for options considered and not taken.

### No tokio
- date: 2026-12-30   hits: 1   status: active
- what: all blocking work runs on gpui's executor via `cx.background_spawn`.
- why: running tokio alongside gpui's executor adds complexity with no gain at current scale.
- rejected: tokio runtime. Revisit only if many concurrent requests are needed.

### SQLite via rusqlite (`bundled`)
- date: 2026-12-30   hits: 1   status: active
- what: `~/.crawler/crawler.db`, `PRAGMA journal_mode=WAL`, migrations via `PRAGMA user_version` (ordered SQL list, no migration crate).
- why: sync API fits `background_spawn`; SQL needed to filter and aggregate crawl results.
- rejected: sqlx (needs tokio), redb / sled (key-value, no SQL).

### HTTP via ureq, HTML via scraper
- date: 2026-12-30   hits: 1   status: planned
- what: `ureq` (sync, light) inside background tasks; `scraper` for parsing.
- why: no async runtime needed.
- rejected: reqwest + tokio, unless parallel crawling demands it.

### Config as JSON with atomic write
- date: 2026-12-30   hits: 3   status: active
- what: `~/.crawler/config.json`, `#[serde(default)]` so missing fields fall back; write `.tmp` then rename; broken file copied to `.json.bak` before overwrite. Đọc–sửa–ghi dùng khóa file để theme và credential không ghi đè nhau.
- why: crash mid-write hoặc ghi song song hai cửa sổ không được làm mất dữ liệu.

### Reauthenticate after account change
- date: 2026-12-30   hits: 1   status: active
- what: after changing username or password in profile, save config first, delete current session, then show login. Blank new password keeps old password.
- why: avoid a stale session username or an old login continuing after credentials change.
- rejected: silently preserve the session and manually synchronize its username/password; revisit when API tokens define server-side session semantics.

### Credential thuộc users service, ngoài GPUI Global
- date: 2026-12-30   hits: 2   status: active
- what: `configs::Config` chỉ chứa UI settings; `modules::users::service` sở hữu Account, đọc/ghi trường account trong config.json qua `xcore::libs::json` mà không đổi schema cũ.
- why: người dùng muốn toàn bộ account ở service của users, không chỉ gọi users qua API nhưng vẫn đặt kiểu/lưu account trong configs.
- rejected: tách account sang file khác (phải migrate dữ liệu), hoặc thêm static/global mới cho credential (vẫn lẫn ownership).
