//! Người dùng: kiểm tra đăng nhập và phiên đăng nhập lưu ở `data/session.json`.
//! Phiên hết hạn khi không hoạt động quá `IDLE_LIMIT` (7 ngày).

mod service;

use self::service::Account;
use crate::xcore::libs::paths;
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// Không hoạt động quá lâu thì phải đăng nhập lại.
const IDLE_LIMIT: u64 = 7 * 24 * 3600;
/// Chỉ ghi lại `last_active` khi đã cũ hơn mức này, để không ghi đĩa mỗi lần click.
const TOUCH_EVERY: u64 = 3600;

// ponytail: phiên chỉ là file JSON, không ký; ai sửa được file thì vào được app.
// Khi chuyển sang API thì lưu token server cấp ở đây.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub username: String,
    /// Unix giây, lần cuối hoạt động.
    last_active: u64,
}

/// Đăng nhập bằng tài khoản đang lưu, không để view đọc credential.
pub fn login_current(username: &str, password: &str) -> io::Result<Option<Session>> {
    Ok(login(&service::load()?, username, password))
}

/// Đăng nhập bằng một tài khoản cụ thể (dùng trong test).
fn login(account: &Account, username: &str, password: &str) -> Option<Session> {
    if username != account.username || password != account.password {
        return None;
    }
    let session = Session {
        username: username.into(),
        last_active: now(),
    };
    session.save();
    Some(session)
}

/// Đổi tài khoản đang lưu; lỗi nhập liệu tách khỏi lỗi đọc/ghi file.
pub fn change_current_account(
    username: &str,
    current_password: &str,
    new_password: &str,
    confirmation: &str,
) -> io::Result<Result<(), &'static str>> {
    service::update(|account| {
        change_account(
            account,
            username,
            current_password,
            new_password,
            confirmation,
        )
    })
}

/// Đổi tên đăng nhập / mật khẩu sau khi xác thực mật khẩu hiện tại.
fn change_account(
    account: &Account,
    username: &str,
    current_password: &str,
    new_password: &str,
    confirmation: &str,
) -> Result<Account, &'static str> {
    if current_password != account.password {
        return Err("Mật khẩu hiện tại không đúng");
    }
    let username = username.trim();
    if username.is_empty() {
        return Err("Tên đăng nhập không được để trống");
    }
    if new_password != confirmation {
        return Err("Mật khẩu mới không khớp");
    }
    if username == account.username && new_password.is_empty() {
        return Err("Chưa có thay đổi");
    }
    Ok(Account {
        username: username.into(),
        password: if new_password.is_empty() {
            account.password.clone()
        } else {
            new_password.into()
        },
    })
}

#[cfg(test)]
pub(crate) fn reset_account_for_test() -> io::Result<()> {
    service::reset_for_test()
}

#[cfg(test)]
pub(crate) fn account_for_test() -> io::Result<(String, String)> {
    service::load().map(|account| (account.username, account.password))
}

/// Xóa phiên đã lưu.
pub fn logout() {
    let result = path().and_then(fs::remove_file);
    if let Err(err) = result
        && err.kind() != io::ErrorKind::NotFound
    {
        tracing::warn!("cannot remove session: {err}");
    }
}

impl Session {
    /// Phiên đã lưu và còn hạn. Còn hạn thì tính là vừa hoạt động.
    pub fn restore() -> Option<Self> {
        let mut session = load(&path().ok()?)?;
        if session.username != service::load().ok()?.username {
            return None;
        }
        session.touch().then_some(session)
    }

    /// Ghi nhận hoạt động. Trả về `false` nếu phiên đã hết hạn.
    pub fn touch(&mut self) -> bool {
        let now = now();
        if self.expired(now) {
            return false;
        }
        if now.saturating_sub(self.last_active) >= TOUCH_EVERY {
            self.last_active = now;
            self.save();
        }
        true
    }

    fn expired(&self, now: u64) -> bool {
        now.saturating_sub(self.last_active) > IDLE_LIMIT
    }

    /// Lỗi ghi chỉ làm mất "ghi nhớ đăng nhập", không mất dữ liệu: log rồi bỏ qua.
    fn save(&self) {
        if let Err(err) = path().and_then(|path| save(self, &path)) {
            tracing::warn!("cannot save session: {err}");
        }
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn path() -> io::Result<PathBuf> {
    Ok(paths::dir("data")?.join("session.json"))
}

/// File thiếu hoặc hỏng thì coi như chưa đăng nhập.
fn load(path: &Path) -> Option<Session> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

fn save(session: &Session, path: &Path) -> io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_string(session)?)?;
    fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_checks_account() {
        let account = Account::default();
        assert!(login(&account, "admin", "wrong").is_none());
        assert!(login(&account, "other", "admin").is_none());
        assert_eq!(login(&account, "admin", "admin").unwrap().username, "admin");
    }

    #[test]
    fn change_account_requires_current_password_and_confirmation() {
        let account = Account::default();
        assert_eq!(
            change_account(&account, "new", "wrong", "secret", "secret"),
            Err("Mật khẩu hiện tại không đúng")
        );
        assert_eq!(
            change_account(&account, "  ", "admin", "secret", "secret"),
            Err("Tên đăng nhập không được để trống")
        );
        assert_eq!(
            change_account(&account, "new", "admin", "secret", "wrong"),
            Err("Mật khẩu mới không khớp")
        );
        assert_eq!(
            change_account(&account, "admin", "admin", "", ""),
            Err("Chưa có thay đổi")
        );
        assert_eq!(
            change_account(&account, " new ", "admin", "", "").unwrap(),
            Account {
                username: "new".into(),
                password: "admin".into(),
            }
        );
        assert_eq!(
            change_account(&account, "new", "admin", "secret", "secret").unwrap(),
            Account {
                username: "new".into(),
                password: "secret".into(),
            }
        );
    }

    #[test]
    fn expires_after_idle_limit() {
        let session = Session {
            username: "admin".into(),
            last_active: 1_000,
        };
        assert!(!session.expired(1_000 + IDLE_LIMIT));
        assert!(session.expired(1_000 + IDLE_LIMIT + 1));
        assert!(!session.expired(0)); // đồng hồ lùi: không đá ra
    }

    #[test]
    fn save_and_load() {
        let dir = std::env::temp_dir().join(format!("crawler-session-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("session.json");
        assert_eq!(load(&path), None);

        let session = Session {
            username: "admin".into(),
            last_active: 42,
        };
        save(&session, &path).unwrap();
        assert_eq!(load(&path), Some(session));

        fs::write(&path, "{broken").unwrap();
        assert_eq!(load(&path), None);
        fs::remove_dir_all(dir).unwrap();
    }
}
