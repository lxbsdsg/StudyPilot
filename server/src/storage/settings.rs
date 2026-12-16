use super::{StoreInner, now};
use rusqlite::params;
use serde_json::{Value, json};
#[cfg(test)]
use {super::json_value, rusqlite::OptionalExtension};

impl StoreInner {
    pub fn set_platform_check(
        &self,
        platform: &str,
        status: &str,
        note: &str,
    ) -> anyhow::Result<()> {
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        connection.execute(
            "INSERT INTO platform_checks(platform, status, note, checked_at)
             VALUES(?, ?, ?, ?)
             ON CONFLICT(platform) DO UPDATE SET status = excluded.status,
                note = excluded.note, checked_at = excluded.checked_at",
            params![platform, status, note, now()],
        )?;
        Ok(())
    }

    pub fn get_platform_checks(&self) -> anyhow::Result<serde_json::Map<String, Value>> {
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        let mut statement =
            connection.prepare("SELECT * FROM platform_checks ORDER BY platform")?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, String>("platform")?,
                json!({
                    "status": row.get::<_, String>("status")?,
                    "note": row.get::<_, String>("note")?,
                    "checked_at": row.get::<_, i64>("checked_at")?,
                }),
            ))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    #[cfg(test)]
    pub fn get_setting(&self, key: &str) -> anyhow::Result<Option<Value>> {
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        let value = connection
            .query_row("SELECT value FROM settings WHERE key = ?", [key], |row| {
                row.get::<_, String>(0)
            })
            .optional()?;
        Ok(value.map(|value| json_value(Some(value), Value::Null)))
    }
}
