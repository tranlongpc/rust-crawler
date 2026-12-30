//! Đọc, ghi `~/.crawler/config.json` và áp dụng config vào app.

use super::Config;
use gpui_kit::{App, Global, component::Theme};
use std::{fs, io, path::Path, path::PathBuf};

impl Global for Config {}

pub fn init(cx: &mut App) {
    let config = path().and_then(|path| load(&path)).unwrap_or_else(|err| {
        eprintln!("using default config: {err}");
        Config::default()
    });
    config.apply(cx);
}

impl Config {
    pub fn get(cx: &App) -> &Self {
        cx.global()
    }

    /// Sửa config, áp dụng ngay, rồi lưu.
    pub fn update(cx: &mut App, change: impl FnOnce(&mut Self)) -> io::Result<()> {
        let mut config = Self::get(cx).clone();
        change(&mut config);
        config.clone().apply(cx);
        save(&config, &path()?)
    }

    fn apply(self, cx: &mut App) {
        Theme::change(self.theme, None, cx);
        cx.set_global(self);
    }
}

fn path() -> io::Result<PathBuf> {
    let home = std::env::home_dir().ok_or_else(|| io::Error::other("home directory not found"))?;
    Ok(home.join(".crawler").join("config.json"))
}

fn load(path: &Path) -> io::Result<Config> {
    if !path.exists() {
        return Ok(Config::default());
    }
    let config = serde_json::from_str(&fs::read_to_string(path)?);
    if config.is_err() {
        // Giữ bản hỏng, vì lần lưu sau sẽ ghi đè.
        fs::copy(path, path.with_extension("json.bak"))?;
    }
    Ok(config?)
}

fn save(config: &Config, path: &Path) -> io::Result<()> {
    fs::create_dir_all(path.parent().unwrap())?;
    // Ghi file tạm rồi rename: crash giữa chừng không làm hỏng config cũ.
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_string_pretty(config)?)?;
    fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::component::ThemeMode;

    #[test]
    fn load_and_save() {
        let dir = std::env::temp_dir().join(format!("crawler-config-{}", std::process::id()));
        let path = dir.join("config.json");
        assert_eq!(load(&path).unwrap(), Config::default());

        let light = Config {
            theme: ThemeMode::Light,
            ..Config::default()
        };
        save(&light, &path).unwrap();
        save(&light, &path).unwrap(); // ghi đè được file đã có
        assert_eq!(load(&path).unwrap(), light);

        fs::write(&path, r#"{"theme":"light"}"#).unwrap(); // thiếu field: dùng mặc định
        assert_eq!(load(&path).unwrap(), light);

        fs::write(&path, "{broken").unwrap();
        assert!(load(&path).is_err());
        assert_eq!(
            fs::read(path.with_extension("json.bak")).unwrap(),
            b"{broken"
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
