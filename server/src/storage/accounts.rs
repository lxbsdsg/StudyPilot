use super::{StoreInner, json_value, now};
use crate::domain::Account;
use rusqlite::{OptionalExtension, Row, params};
use serde_json::{Value, json};
#[cfg(test)]
use std::path::PathBuf;
use uuid::Uuid;

fn account_row(row: &Row<'_>) -> rusqlite::Result<Account> {
    Ok(Account {
        id: row.get("id")?,
        platform: row.get("platform")?,
        username: row.get("username")?,
        label: row.get("label")?,
        secret: None,
        display_name: row.get("display_name")?,
        user_id: row.get("user_id")?,
        school: row.get("school")?,
        session: json_value(row.get("session")?, json!({})),
        status: row.get("status")?,
        last_error: row.get("last_error")?,
        last_refresh: row.get("last_refresh")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
    })
}

impl StoreInner {
    pub fn list_accounts(&self) -> anyhow::Result<Vec<Account>> {
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        let mut statement =
            connection.prepare("SELECT * FROM accounts ORDER BY created_at DESC")?;
        let rows = statement.query_map([], account_row)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn get_account(&self, account_id: &str) -> anyhow::Result<Option<Account>> {
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        let account = connection
            .query_row(
                "SELECT * FROM accounts WHERE id = ?",
                [account_id],
                account_row,
            )
            .optional()?;
        Ok(account)
    }

    pub fn load_credentials(&self, account_id: &str) -> anyhow::Result<Option<(Account, String)>> {
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        let row = connection
            .query_row("SELECT * FROM accounts WHERE id = ?", [account_id], |row| {
                Ok((account_row(row)?, row.get::<_, Option<Vec<u8>>>("secret")?))
            })
            .optional()?;
        let Some((account, protected)) = row else {
            return Ok(None);
        };
        let password = match protected {
            Some(value) => crate::security::unprotect_password(&value, &self.secret_file)?,
            None => String::new(),
        };
        Ok(Some((account, password)))
    }

    #[cfg(test)]
    pub fn secret_file(&self) -> PathBuf {
        self.secret_file.clone()
    }

    #[cfg(test)]
    pub fn credential_bytes(&self, account_id: &str) -> anyhow::Result<Vec<u8>> {
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        connection
            .query_row(
                "SELECT COALESCE(secret, X'') FROM accounts WHERE id = ?",
                [account_id],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| anyhow::anyhow!("账号不存在"))
    }

    #[cfg(test)]
    pub fn account_session(&self, account_id: &str) -> anyhow::Result<Option<Value>> {
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        let session = connection
            .query_row(
                "SELECT session FROM accounts WHERE id = ?",
                [account_id],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        Ok(session
            .map(|value| json_value(Some(value), json!({})))
            .filter(Value::is_object))
    }

    pub fn session_bytes(&self, account_id: &str) -> anyhow::Result<Vec<u8>> {
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        let session = connection
            .query_row(
                "SELECT session FROM accounts WHERE id = ?",
                [account_id],
                |row| row.get::<_, String>(0),
            )
            .optional()?
            .ok_or_else(|| anyhow::anyhow!("账号不存在"))?;
        Ok(session.into_bytes())
    }

    pub fn add_legacy_account(
        &self,
        platform: &str,
        username: &str,
        password: &str,
        label: &str,
    ) -> anyhow::Result<Account> {
        if username.trim().is_empty() {
            anyhow::bail!("账号不能为空");
        }
        if password.is_empty() {
            anyhow::bail!("密码不能为空");
        }
        let protected = self.protect_password(password)?;
        let _guard = self.lock.lock().unwrap();
        let mut connection = self.connect()?;
        let transaction = connection.transaction()?;
        let existing: Option<String> = transaction
            .query_row(
                "SELECT id FROM accounts WHERE platform = ? AND username = ?",
                [platform, username],
                |row| row.get(0),
            )
            .optional()?;
        let timestamp = now();
        let id = existing
            .as_ref()
            .cloned()
            .unwrap_or_else(|| Uuid::new_v4().simple().to_string());
        if existing.is_some() {
            transaction.execute(
                "UPDATE accounts SET label = ?, secret = ?, status = 'ready',
                 last_error = '', updated_at = ? WHERE id = ?",
                params![label, protected, timestamp, id],
            )?;
        } else {
            transaction.execute(
                "INSERT INTO accounts
                 (id, platform, username, label, secret, created_at, updated_at)
                 VALUES (?, ?, ?, ?, ?, ?, ?)",
                params![
                    id, platform, username, label, protected, timestamp, timestamp
                ],
            )?;
        }
        transaction.commit()?;
        drop(_guard);
        self.get_account(&id)?
            .ok_or_else(|| anyhow::anyhow!("账号创建后未能读取"))
    }

    pub fn delete_account(&self, account_id: &str) -> anyhow::Result<bool> {
        let _guard = self.lock.lock().unwrap();
        let mut connection = self.connect()?;
        let transaction = connection.transaction()?;
        transaction.execute("DELETE FROM tasks WHERE account_id = ?", [account_id])?;
        transaction.execute("DELETE FROM courses WHERE account_id = ?", [account_id])?;
        transaction.execute("DELETE FROM reminders WHERE account_id = ?", [account_id])?;
        let affected = transaction.execute("DELETE FROM accounts WHERE id = ?", [account_id])?;
        transaction.commit()?;
        Ok(affected > 0)
    }

    pub fn mark_refreshing(&self, account_id: &str) -> anyhow::Result<bool> {
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        Ok(connection.execute(
            "UPDATE accounts
             SET status = 'refreshing', last_error = '', updated_at = ?
             WHERE id = ?",
            params![now(), account_id],
        )? > 0)
    }

    pub fn update_account(
        &self,
        account_id: &str,
        status: &str,
        last_error: &str,
        session: &Value,
        display_name: Option<&str>,
        user_id: Option<&str>,
        school: Option<&str>,
        last_refresh: i64,
    ) -> anyhow::Result<bool> {
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        Ok(connection.execute(
            "UPDATE accounts
             SET status = ?, last_error = ?, session = ?,
                 display_name = COALESCE(?, display_name),
                 user_id = COALESCE(?, user_id),
                 school = COALESCE(?, school),
                 last_refresh = CASE WHEN ? > 0 THEN ? ELSE last_refresh END,
                 updated_at = ?
             WHERE id = ?",
            params![
                status,
                last_error,
                session.to_string(),
                display_name,
                user_id,
                school,
                last_refresh,
                last_refresh,
                now(),
                account_id
            ],
        )? > 0)
    }

    pub fn note_refresh_error(&self, account_id: &str, error: &str) -> anyhow::Result<bool> {
        let status = if error.contains("登录态已失效") || error.contains("登录失败") {
            "auth_error"
        } else {
            "error"
        };
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        Ok(connection.execute(
            "UPDATE accounts
             SET status = ?, last_error = ?, updated_at = ?
             WHERE id = ?",
            params![status, error, now(), account_id],
        )? > 0)
    }

    fn protect_password(&self, password: &str) -> anyhow::Result<Vec<u8>> {
        crate::security::protect_password(password, &self.secret_file)
    }
}
