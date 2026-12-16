use super::{StoreInner, json_value, now};
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde_json::{Value, json};
use uuid::Uuid;

fn task_json(row: &Row<'_>) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": row.get::<_, String>("id")?,
        "account_id": row.get::<_, String>("account_id")?,
        "platform": row.get::<_, String>("platform")?,
        "course_id": row.get::<_, String>("course_id")?,
        "course_name": row.get::<_, String>("course_name")?,
        "title": row.get::<_, String>("title")?,
        "task_id": row.get::<_, String>("remote_id")?,
        "status": row.get::<_, String>("status")?,
        "deadline": row.get::<_, Option<String>>("deadline")?,
        "url": row.get::<_, String>("url")?,
        "detail": row.get::<_, String>("detail")?,
        "source": row.get::<_, String>("source")?,
        "raw": json_value(row.get("raw")?, json!({})),
        "first_seen": row.get::<_, i64>("first_seen")?,
        "updated_at": row.get::<_, i64>("updated_at")?,
    }))
}

fn completed_task_json(row: &Row<'_>) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": row.get::<_, String>("task_id")?,
        "completion_id": row.get::<_, String>("id")?,
        "account_id": row.get::<_, String>("account_id")?,
        "platform": row.get::<_, String>("platform")?,
        "course_id": row.get::<_, String>("course_id")?,
        "course_name": row.get::<_, String>("course_name")?,
        "title": row.get::<_, String>("title")?,
        "task_id": row.get::<_, String>("remote_id")?,
        "status": "completed",
        "deadline": row.get::<_, Option<String>>("deadline")?,
        "url": row.get::<_, String>("url")?,
        "detail": row.get::<_, String>("detail")?,
        "source": row.get::<_, String>("source")?,
        "raw": json_value(row.get("raw")?, json!({})),
        "completed_at": row.get::<_, i64>("completed_at")?,
    }))
}

fn purge_completed(connection: &Connection) -> rusqlite::Result<()> {
    connection.execute(
        "DELETE FROM completed_tasks WHERE completed_at < ?",
        [now() - 7 * 24 * 60 * 60],
    )?;
    Ok(())
}

impl StoreInner {
    pub fn list_tasks(
        &self,
        account_id: Option<&str>,
        status: Option<&str>,
        platform: Option<&str>,
    ) -> anyhow::Result<Vec<Value>> {
        let mut query = "SELECT * FROM tasks WHERE 1=1".to_owned();
        let mut params = Vec::<rusqlite::types::Value>::new();
        for (column, value) in [
            ("account_id", account_id),
            ("status", status),
            ("platform", platform),
        ] {
            if let Some(value) = value {
                query.push_str(&format!(" AND {column} = ?"));
                params.push(rusqlite::types::Value::Text(value.to_owned()));
            }
        }
        query.push_str(
            " ORDER BY CASE WHEN deadline IS NULL OR deadline = '' THEN 1 ELSE 0 END,
              deadline ASC, updated_at DESC",
        );
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        let mut statement = connection.prepare(&query)?;
        let rows = statement.query_map(rusqlite::params_from_iter(params), task_json)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn get_task(&self, task_id: &str) -> anyhow::Result<Option<Value>> {
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        Ok(connection
            .query_row("SELECT * FROM tasks WHERE id = ?", [task_id], task_json)
            .optional()?)
    }

    pub fn update_task_status(&self, task_id: &str, status: &str) -> anyhow::Result<bool> {
        let timestamp = now();
        let _guard = self.lock.lock().unwrap();
        let mut connection = self.connect()?;
        let transaction = connection.transaction()?;
        let mut statement = transaction.prepare("SELECT * FROM tasks WHERE id = ?")?;
        let task = statement.query_row([task_id], task_json).optional()?;
        drop(statement);
        let Some(task) = task else {
            return Ok(false);
        };
        if status == "completed" {
            transaction.execute(
                "INSERT INTO completed_tasks
                 (id, task_id, account_id, platform, course_id, course_name, title,
                  remote_id, deadline, url, detail, source, raw, completed_at)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                 ON CONFLICT(task_id) DO UPDATE SET course_name = excluded.course_name,
                    title = excluded.title, deadline = completed_tasks.deadline,
                    url = excluded.url, detail = excluded.detail, raw = excluded.raw,
                    completed_at = excluded.completed_at",
                params![
                    Uuid::new_v4().simple().to_string(),
                    task_id,
                    task["account_id"].as_str().unwrap_or(""),
                    task["platform"].as_str().unwrap_or(""),
                    task["course_id"].as_str().unwrap_or(""),
                    task["course_name"].as_str().unwrap_or(""),
                    task["title"].as_str().unwrap_or(""),
                    task["task_id"].as_str().unwrap_or(""),
                    task["deadline"].as_str(),
                    task["url"].as_str().unwrap_or(""),
                    task["detail"].as_str().unwrap_or(""),
                    task["source"].as_str().unwrap_or(""),
                    task["raw"].to_string(),
                    timestamp,
                ],
            )?;
        } else {
            transaction.execute("DELETE FROM completed_tasks WHERE task_id = ?", [task_id])?;
        }
        let affected = transaction.execute(
            "UPDATE tasks SET status = ?, updated_at = ? WHERE id = ?",
            params![status, timestamp, task_id],
        )?;
        purge_completed(&transaction)?;
        transaction.commit()?;
        Ok(affected > 0)
    }

    pub fn list_completed_tasks(&self, days: i64) -> anyhow::Result<Vec<Value>> {
        let cutoff = now() - days.clamp(1, 365) * 24 * 60 * 60;
        let _guard = self.lock.lock().unwrap();
        let mut connection = self.connect()?;
        let transaction = connection.transaction()?;
        purge_completed(&transaction)?;
        let mut statement = transaction.prepare(
            "SELECT * FROM completed_tasks WHERE completed_at >= ? ORDER BY completed_at DESC",
        )?;
        let tasks = statement
            .query_map([cutoff], completed_task_json)?
            .collect::<Result<Vec<_>, _>>()?;
        drop(statement);
        transaction.commit()?;
        Ok(tasks)
    }

    pub fn list_courses(&self, account_id: Option<&str>) -> anyhow::Result<Vec<Value>> {
        let _guard = self.lock.lock().unwrap();
        let connection = self.connect()?;
        let (query, params) = match account_id {
            Some(id) => (
                "SELECT * FROM courses WHERE account_id = ? ORDER BY progress ASC, name ASC",
                vec![rusqlite::types::Value::Text(id.to_owned())],
            ),
            None => (
                "SELECT * FROM courses ORDER BY progress ASC, name ASC",
                Vec::new(),
            ),
        };
        let mut statement = connection.prepare(query)?;
        let rows = statement.query_map(rusqlite::params_from_iter(params), |row| {
            Ok(json!({
                "account_id": row.get::<_, String>("account_id")?,
                "platform": row.get::<_, String>("platform")?,
                "id": row.get::<_, String>("course_id")?,
                "name": row.get::<_, String>("name")?,
                "progress": row.get::<_, i64>("progress")?,
                "raw": json_value(row.get("raw")?, json!({})),
                "updated_at": row.get::<_, i64>("updated_at")?,
            }))
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }
}
