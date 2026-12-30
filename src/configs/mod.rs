//! UI settings trong GPUI Global; chỉ đọc/ghi phần theme và kích thước của `config.json`.

use crate::xcore::libs::{json, paths};
use gpui_kit::{
    App, Global,
    component::{Theme, ThemeMode},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs, io, path::Path};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub theme: ThemeMode,
    pub window_width: f32,
    pub window_height: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            window_width: 960.,
            window_height: 640.,
        }
    }
}

impl Global for Config {}

pub fn init(cx: &mut App) {
    let config = paths::config_file()
        .and_then(|path| load_ui(&path))
        .unwrap_or_else(|err| {
            tracing::warn!("using default config: {err}");
            Config::default()
        });
    config.apply(cx);
}

impl Config {
    pub fn get(cx: &App) -> &Self {
        cx.global()
    }

    /// Chỉ áp dụng theme mới khi lưu settings thành công.
    pub fn update(cx: &mut App, change: impl FnOnce(&mut Self)) -> io::Result<()> {
        let mut config = Self::get(cx).clone();
        change(&mut config);
        save_ui(&paths::config_file()?, &config)?;
        config.apply(cx);
        Ok(())
    }

    fn apply(self, cx: &mut App) {
        Theme::change(self.theme, None, cx);
        cx.set_global(self);
    }
}

fn load_ui(path: &Path) -> io::Result<Config> {
    let config = serde_json::from_value(Value::Object(json::read(path)?));
    if config.is_err() && path.exists() {
        fs::copy(path, path.with_extension("json.bak"))?;
    }
    Ok(config?)
}

fn save_ui(path: &Path, config: &Config) -> io::Result<()> {
    json::with_locked(path, |path| {
        load_ui(path)?; // File hỏng: sao lưu và không ghi đè credential.
        let mut data = json::read(path)?;
        let Value::Object(ui) = serde_json::to_value(config)? else {
            return Err(io::Error::other("UI config must be a JSON object"));
        };
        data.extend(ui);
        json::write(path, &data)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_settings_keep_account_and_old_json_shape() {
        let dir = std::env::temp_dir().join(format!("crawler-config-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        assert_eq!(load_ui(&path).unwrap(), Config::default());

        fs::write(
            &path,
            r#"{"theme":"light","account":{"username":"local","password":"secret"}}"#,
        )
        .unwrap();
        let light = load_ui(&path).unwrap();
        assert_eq!(light.theme, ThemeMode::Light);
        let dark = Config {
            theme: ThemeMode::Dark,
            ..Config::default()
        };
        save_ui(&path, &dark).unwrap();
        save_ui(&path, &dark).unwrap();
        let saved = json::read(&path).unwrap();
        assert_eq!(saved["account"]["username"], "local");
        assert_eq!(saved["account"]["password"], "secret");
        assert!(saved.get("ui").is_none());
        assert_eq!(load_ui(&path).unwrap(), dark);
        assert!(!serde_json::to_string(&dark).unwrap().contains("account"));

        fs::write(&path, r#"{"theme":"light"}"#).unwrap();
        assert_eq!(load_ui(&path).unwrap().theme, ThemeMode::Light);
        fs::write(&path, r#"{"theme":"unknown"}"#).unwrap();
        assert!(save_ui(&path, &dark).is_err());
        assert_eq!(
            fs::read(path.with_extension("json.bak")).unwrap(),
            fs::read(&path).unwrap()
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
