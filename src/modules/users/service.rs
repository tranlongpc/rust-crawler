//! Tài khoản cục bộ: đọc/ghi credential trong config.json. Sau này thay bằng API.

use crate::xcore::libs::{json, paths};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::{io, path::Path};

// ponytail: password còn là chữ thường trong config.json; khi có API, service này đổi sang token server cấp.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Account {
    pub username: String,
    pub password: String,
}

impl Default for Account {
    fn default() -> Self {
        Self {
            username: "admin".into(),
            password: "admin".into(),
        }
    }
}

pub(super) fn load() -> io::Result<Account> {
    load_at(&paths::config_file()?)
}

fn load_at(path: &Path) -> io::Result<Account> {
    decode(&json::read(path)?)
}

fn decode(data: &Map<String, Value>) -> io::Result<Account> {
    match data.get("account") {
        Some(value) => Ok(serde_json::from_value(value.clone())?),
        None => Ok(Account::default()),
    }
}

/// Xác thực và ghi credential dưới một khóa; lỗi nhập liệu không thay file.
pub(super) fn update(
    change: impl FnOnce(&Account) -> Result<Account, &'static str>,
) -> io::Result<Result<(), &'static str>> {
    update_at(&paths::config_file()?, change)
}

fn update_at(
    path: &Path,
    change: impl FnOnce(&Account) -> Result<Account, &'static str>,
) -> io::Result<Result<(), &'static str>> {
    json::with_locked(path, |path| {
        let mut data = json::read(path)?;
        let account = match change(&decode(&data)?) {
            Ok(account) => account,
            Err(message) => return Ok(Err(message)),
        };
        data.insert("account".into(), serde_json::to_value(account)?);
        json::write(path, &data)?;
        Ok(Ok(()))
    })
}

#[cfg(test)]
pub(super) fn reset_for_test() -> io::Result<()> {
    update(|_| Ok(Account::default())).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn saves_account_without_touching_ui_settings() {
        let dir = std::env::temp_dir().join(format!("crawler-account-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        fs::write(
            &path,
            r#"{"theme":"light","account":{"username":"old","password":"old-pass"}}"#,
        )
        .unwrap();
        assert_eq!(load_at(&path).unwrap().username, "old");
        assert_eq!(
            update_at(&path, |_| Err("Mật khẩu hiện tại không đúng")).unwrap(),
            Err("Mật khẩu hiện tại không đúng")
        );
        assert_eq!(load_at(&path).unwrap().username, "old");

        update_at(&path, |_| {
            Ok(Account {
                username: "new".into(),
                password: "new-pass".into(),
            })
        })
        .unwrap()
        .unwrap();
        assert_eq!(load_at(&path).unwrap().password, "new-pass");
        assert_eq!(json::read(&path).unwrap()["theme"], "light");
        fs::remove_dir_all(dir).unwrap();
    }
}
