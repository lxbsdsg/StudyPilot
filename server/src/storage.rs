mod accounts;
mod migrations;
mod reminders;
mod settings;
mod snapshots;
mod tasks;

#[cfg(test)]
mod tests;

use anyhow::Context;
use migrations::{has_application_tables, migrate};
use rusqlite::Connection;
use serde_json::Value;
#[cfg(test)]
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

pub type Store = Arc<StoreInner>;

pub struct StoreInner {
    path: PathBuf,
    lock: Mutex<()>,
    secret_file: PathBuf,
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

fn json_value(value: Option<String>, default: Value) -> Value {
    value
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or(default)
}

#[cfg(test)]
pub fn create_test_task(
    store: &Store,
    account_id: &str,
    task_id: &str,
    title: &str,
) -> anyhow::Result<String> {
    store.upsert_task(
        account_id,
        &json!({
            "platform": "pigai",
            "course_id": "pigai:all",
            "course_name": "批改网作业",
            "title": title,
            "task_id": task_id,
            "status": "pending",
            "deadline": "2099-12-31 23:59",
            "url": "https://www.pigai.org/",
            "detail": "Rust API 回归测试",
            "source": "rust-test",
            "raw": {},
        }),
    )
}

impl StoreInner {
    pub fn open(path: impl AsRef<Path>) -> anyhow::Result<Store> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let existed = path.exists();
        let secret_file = path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("secret.key");
        let store = Arc::new(Self {
            secret_file,
            path: path.clone(),
            lock: Mutex::new(()),
        });
        let connection = store.connect()?;
        migrate(
            &connection,
            &path,
            existed || has_application_tables(&connection)?,
        )?;
        store.ensure_secret_key()?;
        Ok(store)
    }

    fn connect(&self) -> anyhow::Result<Connection> {
        let connection = Connection::open(&self.path)
            .with_context(|| format!("无法打开数据库 {}", self.path.display()))?;
        connection.busy_timeout(std::time::Duration::from_secs(20))?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        Ok(connection)
    }

    #[cfg(test)]
    pub fn connect_for_test(&self) -> anyhow::Result<Connection> {
        self.connect()
    }

    pub fn database_path(&self) -> &Path {
        &self.path
    }

    fn ensure_secret_key(&self) -> anyhow::Result<()> {
        if self.secret_file.exists() {
            return Ok(());
        }
        self.write_secret_key()
    }

    fn write_secret_key(&self) -> anyhow::Result<()> {
        use std::io::Write;
        if let Some(parent) = self.secret_file.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut key = [0_u8; 32];
        getrandom::fill(&mut key).map_err(|error| anyhow::anyhow!("无法生成凭据密钥：{error}"))?;
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&self.secret_file) {
            Ok(mut file) => {
                file.write_all(&key)?;
                Ok(())
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
            Err(error) => Err(error.into()),
        }
    }
}
