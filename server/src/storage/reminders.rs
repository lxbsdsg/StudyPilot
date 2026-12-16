use super::{StoreInner, now};
use rusqlite::{OptionalExtension, Row, params};
use serde_json::{Value, json};
use uuid::Uuid;

fn reminder_json(row: &Row<'_>) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": row.get::<_, String>("id")?,
        "account_id": row.get::<_, Option<String>>("account_id")?,
        "task_id": row.get::<_, Option<String>>("task_id")?,
        "title": row.get::<_, String>("title")?,
        "remind_at": row.get::<_, String>("remind_at")?,
        "repeat_rule": row.get::<_, String>("repeat_rule")?,
        "enabled": row.get::<_, i64>("enabled")? != 0,
        "last_triggered": row.get::<_, i64>("last_triggered")?,
        "created_at": row.get::<_, i64>("created_at")?,
    }))
}

impl StoreInner {
    pub fn add_reminder(
        &self,
        title: &str,
        remind_at: &str,
        account_id: Option<&str>,
        task_id: Option<&str>,
        repeat_rule: &str,
    ) -> anyhow::Result<Value> {
        let reminder_id = Uuid::new_v4().simple().to_string();
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        connection.execute(
            "INSERT INTO reminders
             (id, account_id, task_id, title, remind_at, repeat_rule, enabled, created_at)
             VALUES (?, ?, ?, ?, ?, ?, 1, ?)",
            params![
                reminder_id,
                account_id,
                task_id,
                title,
                remind_at,
                repeat_rule,
                now()
            ],
        )?;
        drop(_guard);
        self.get_reminder(&reminder_id)?
            .ok_or_else(|| anyhow::anyhow!("提醒创建后未能读取"))
    }

    pub fn get_reminder(&self, reminder_id: &str) -> anyhow::Result<Option<Value>> {
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        Ok(connection
            .query_row(
                "SELECT * FROM reminders WHERE id = ?",
                [reminder_id],
                reminder_json,
            )
            .optional()?)
    }

    pub fn list_reminders(&self) -> anyhow::Result<Vec<Value>> {
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        let mut statement = connection.prepare(
            "SELECT r.*, t.title AS task_title, a.platform, a.label AS account_label
             FROM reminders r
             LEFT JOIN tasks t ON t.id = r.task_id
             LEFT JOIN accounts a ON a.id = r.account_id
             ORDER BY r.enabled DESC, r.remind_at ASC",
        )?;
        let rows = statement.query_map([], |row| {
            let mut value = reminder_json(row)?;
            value["task_title"] = row
                .get::<_, Option<String>>("task_title")?
                .map_or(Value::Null, Value::String);
            value["platform"] = row
                .get::<_, Option<String>>("platform")?
                .map_or(Value::Null, Value::String);
            value["account_label"] = row
                .get::<_, Option<String>>("account_label")?
                .map_or(Value::Null, Value::String);
            Ok(value)
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn update_reminder(&self, reminder_id: &str, fields: &Value) -> anyhow::Result<bool> {
        let mut columns = Vec::new();
        let mut values = Vec::new();
        for key in ["title", "remind_at", "repeat_rule"] {
            if let Some(value) = fields.get(key).and_then(Value::as_str) {
                columns.push(format!("{key} = ?"));
                values.push(rusqlite::types::Value::Text(value.to_owned()));
            }
        }
        if let Some(value) = fields.get("enabled").and_then(Value::as_bool) {
            columns.push("enabled = ?".to_owned());
            values.push(rusqlite::types::Value::Integer(i64::from(value)));
        }
        if columns.is_empty() {
            return Ok(false);
        }
        values.push(rusqlite::types::Value::Text(reminder_id.to_owned()));
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        Ok(connection.execute(
            &format!("UPDATE reminders SET {} WHERE id = ?", columns.join(", ")),
            rusqlite::params_from_iter(values),
        )? > 0)
    }

    pub fn delete_reminder(&self, reminder_id: &str) -> anyhow::Result<bool> {
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        Ok(connection.execute("DELETE FROM reminders WHERE id = ?", [reminder_id])? > 0)
    }

    pub fn claim_due_reminder(
        &self,
        reminder_id: &str,
        now: chrono::NaiveDateTime,
    ) -> anyhow::Result<Option<Value>> {
        let _guard = self.lock.lock().unwrap();
        let mut connection = self.connect()?;
        crate::reminders::claim_due_reminder(&mut connection, reminder_id, now)
    }
}
