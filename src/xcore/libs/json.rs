//! JSON map trên đĩa: đọc, khóa và ghi nguyên tử. Không biết account hay UI settings.

use serde_json::{Map, Value};
use std::{fs, io, path::Path};

pub fn read(path: &Path) -> io::Result<Map<String, Value>> {
    if !path.exists() {
        return Ok(Map::new());
    }
    let data = serde_json::from_slice(&fs::read(path)?);
    if data.is_err() {
        fs::copy(path, path.with_extension("json.bak"))?;
    }
    Ok(data?)
}

/// Khóa xuyên tiến trình suốt vòng đọc–sửa–ghi.
pub fn with_locked<T>(path: &Path, f: impl FnOnce(&Path) -> io::Result<T>) -> io::Result<T> {
    fs::create_dir_all(
        path.parent()
            .ok_or_else(|| io::Error::other("missing parent"))?,
    )?;
    let lock = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(path.with_extension("json.lock"))?;
    lock.lock()?;
    f(path)
}

pub fn write(path: &Path, data: &Map<String, Value>) -> io::Result<()> {
    fs::create_dir_all(
        path.parent()
            .ok_or_else(|| io::Error::other("missing parent"))?,
    )?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(data)?)?;
    fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_unrelated_keys_and_backs_up_invalid_json() {
        let dir = std::env::temp_dir().join(format!("crawler-json-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        with_locked(&path, |path| {
            let mut data = read(path)?;
            data.insert("theme".into(), Value::String("light".into()));
            write(path, &data)
        })
        .unwrap();
        with_locked(&path, |path| {
            let mut data = read(path)?;
            data.insert("account".into(), serde_json::json!({"username":"local"}));
            write(path, &data)
        })
        .unwrap();
        assert_eq!(read(&path).unwrap()["theme"], "light");
        fs::write(&path, "{broken").unwrap();
        assert!(read(&path).is_err());
        assert_eq!(
            fs::read(path.with_extension("json.bak")).unwrap(),
            b"{broken"
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
