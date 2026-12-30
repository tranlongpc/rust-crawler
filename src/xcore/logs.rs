//! Ghi log ra `logs/crawler.<ngày>.log` (xem `libs::paths::root`), xoay vòng theo ngày, giữ 14 file.
//! Bản debug in thêm ra stderr. Đổi mức log bằng `RUST_LOG` (mặc định `info`).

use super::libs::paths;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

pub fn init() {
    // Tạo thư mục trước: appender dọn file cũ trước khi tạo thư mục, lần đầu sẽ báo lỗi.
    let file = paths::dir("logs")
        .map_err(|err| err.to_string())
        .and_then(|dir| {
            RollingFileAppender::builder()
                .rotation(Rotation::DAILY)
                .filename_prefix("crawler")
                .filename_suffix("log")
                .max_log_files(14)
                .build(dir)
                .map_err(|err| err.to_string())
        });
    let (file, file_err) = match file {
        Ok(file) => (Some(file), None),
        Err(err) => (None, Some(err)),
    };
    // Ghi đồng bộ (không dùng non_blocking): gpui thoát app không chạy drop,
    // nên guard của non_blocking không kịp flush. Lượng log ít nên không đáng kể.
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(file.map(|file| fmt::layer().with_writer(file).with_ansi(false)))
        .with(
            (cfg!(debug_assertions) || file_err.is_some())
                .then(|| fmt::layer().with_writer(std::io::stderr)),
        )
        .init();
    if let Some(err) = file_err {
        tracing::warn!("cannot write log file, logging to stderr only: {err}");
    }
}
