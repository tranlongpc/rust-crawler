use std::{fs, io, path::PathBuf};

/// Gốc chứa `data/` và `logs/`: bản debug dùng thư mục project, bản release dùng `~/.crawler`.
// ponytail: release ghi vào ~/.crawler; muốn đúng chuẩn từng OS (~/Library/Application Support...) thì đổi ở đây.
pub fn root() -> io::Result<PathBuf> {
    if cfg!(test) {
        // Test không bao giờ ghi vào data/ thật.
        return Ok(std::env::temp_dir().join(format!("crawler-test-{}", std::process::id())));
    }
    if cfg!(debug_assertions) {
        return Ok(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    }
    let home = std::env::home_dir().ok_or_else(|| io::Error::other("home directory not found"))?;
    Ok(home.join(".crawler"))
}

/// Thư mục con của `root()` (`"data"`, `"logs"`), tạo nếu chưa có.
pub fn dir(name: &str) -> io::Result<PathBuf> {
    let dir = root()?.join(name);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Tệp cấu hình dùng chung cho UI settings và users service.
pub fn config_file() -> io::Result<PathBuf> {
    Ok(dir("data")?.join("config.json"))
}
