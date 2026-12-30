//! Lõi của app: DB, log, service dùng chung (HTTP, HTML), tiện ích. Không chứa UI hay nghiệp vụ.

pub mod db;
pub mod libs;
pub mod logs;
pub mod services;

/// Lỗi chung cho tác vụ chạy nền: gửi được qua thread, gom mọi loại lỗi.
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
