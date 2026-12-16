use super::{StoreInner, now};
use crate::domain::{CourseSnapshot, TaskSnapshot};
use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

fn json_text(value: &Value) -> String {
    if value.is_null() {
        "{}".to_owned()
    } else if let Some(value) = value.as_str() {
        value.to_owned()
    } else {
        value.to_string()
    }
}

fn nonempty<'a>(value: &'a str, fallback: &'a str) -> &'a str {
    if value.is_empty() { fallback } else { value }
}

fn save_task(
    transaction: &Transaction<'_>,
    account_id: &str,
    task_id: &str,
    task: &TaskSnapshot,
    timestamp: i64,
    default_source: &str,
) -> rusqlite::Result<()> {
    transaction.execute(
        "INSERT INTO tasks
             (id, account_id, platform, course_id, course_name, title, remote_id,
              status, deadline, url, detail, source, raw, first_seen, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(account_id, platform, course_id, remote_id, title)
             DO UPDATE SET course_name = excluded.course_name,
                           status = CASE
                               WHEN tasks.status IN ('completed', 'ignored')
                               THEN tasks.status
                               ELSE excluded.status
                           END,
                           deadline = COALESCE(tasks.deadline, excluded.deadline),
                           url = excluded.url, detail = excluded.detail,
                           source = excluded.source, raw = excluded.raw,
                           updated_at = excluded.updated_at",
        params![
            task_id,
            account_id,
            task.platform,
            task.course_id,
            &task.course_name,
            task.title,
            task.task_id,
            nonempty(&task.status, "pending"),
            task.deadline,
            &task.url,
            &task.detail,
            nonempty(&task.source, default_source),
            json_text(&task.raw),
            timestamp,
            timestamp,
        ],
    )?;
    Ok(())
}

fn replace_courses_and_tasks(
    transaction: &Transaction<'_>,
    account_id: &str,
    courses: &[CourseSnapshot],
    tasks: &[TaskSnapshot],
    timestamp: i64,
) -> anyhow::Result<()> {
    transaction.execute("DELETE FROM courses WHERE account_id = ?", [account_id])?;
    for course in courses {
        transaction.execute(
            "INSERT INTO courses
                 (account_id, platform, course_id, name, progress, raw, updated_at)
                 VALUES (?, ?, ?, ?, ?, ?, ?)",
            params![
                account_id,
                &course.platform,
                &course.id,
                &course.name,
                course.progress,
                json_text(&course.raw),
                timestamp,
            ],
        )?;
    }
    let previous: HashMap<String, (String, String)> = transaction
        .prepare(
            "SELECT id, status, account_id || '|' || platform || '|' || course_id || '|' ||
                        remote_id || '|' || title AS task_key
                 FROM tasks WHERE account_id = ?",
        )?
        .query_map([account_id], |row| {
            Ok((row.get(2)?, (row.get(0)?, row.get(1)?)))
        })?
        .collect::<Result<_, _>>()?;
    let mut current_keys = HashSet::new();
    for task in tasks {
        let platform = &task.platform;
        let course_id = &task.course_id;
        let remote_id = &task.task_id;
        let title = &task.title;
        let key = format!("{account_id}|{platform}|{course_id}|{remote_id}|{title}");
        current_keys.insert(key.clone());
        let task_id = previous
            .get(&key)
            .map(|(id, _)| id.clone())
            .unwrap_or_else(|| Uuid::new_v4().simple().to_string());
        save_task(
            transaction,
            account_id,
            &task_id,
            task,
            timestamp,
            "task-list",
        )?;
    }
    for (key, (task_id, status)) in previous {
        if !current_keys.contains(&key) {
            if status == "completed" || status == "ignored" {
                continue;
            }
            transaction.execute("DELETE FROM tasks WHERE id = ?", [task_id])?;
        }
    }
    Ok(())
}

impl StoreInner {
    pub fn replace_account_data(
        &self,
        account_id: &str,
        courses: &[CourseSnapshot],
        tasks: &[TaskSnapshot],
    ) -> anyhow::Result<()> {
        let timestamp = now();
        let _guard = self.lock.lock().unwrap();
        let mut connection = self.connect()?;
        let transaction = connection.transaction()?;
        replace_courses_and_tasks(&transaction, account_id, courses, tasks, timestamp)?;
        transaction.commit()?;
        Ok(())
    }

    pub fn replace_account_snapshot(
        &self,
        account_id: &str,
        session: &Value,
        display_name: Option<&str>,
        user_id: Option<&str>,
        school: Option<&str>,
        last_refresh: i64,
        courses: &[CourseSnapshot],
        tasks: &[TaskSnapshot],
    ) -> anyhow::Result<bool> {
        let _guard = self.lock.lock().unwrap();
        let mut connection = self.connect()?;
        let transaction = connection.transaction()?;
        let changed = transaction.execute(
            "UPDATE accounts
             SET status = 'ready', last_error = '', session = ?,
                 display_name = COALESCE(?, display_name),
                 user_id = COALESCE(?, user_id),
                 school = COALESCE(?, school),
                 last_refresh = CASE WHEN ? > 0 THEN ? ELSE last_refresh END,
                 updated_at = ?
             WHERE id = ?",
            params![
                session.to_string(),
                display_name,
                user_id,
                school,
                last_refresh,
                last_refresh,
                now(),
                account_id
            ],
        )?;
        if changed == 0 {
            transaction.rollback()?;
            return Ok(false);
        }
        replace_courses_and_tasks(&transaction, account_id, courses, tasks, now())?;
        transaction.commit()?;
        Ok(true)
    }

    pub fn upsert_task(&self, account_id: &str, task: &Value) -> anyhow::Result<String> {
        let snapshot: TaskSnapshot = serde_json::from_value(task.clone())?;
        self.upsert_task_snapshot(account_id, &snapshot)
    }

    pub fn upsert_task_snapshot(
        &self,
        account_id: &str,
        task: &TaskSnapshot,
    ) -> anyhow::Result<String> {
        let timestamp = now();
        let platform = &task.platform;
        let course_id = &task.course_id;
        let remote_id = &task.task_id;
        let title = &task.title;
        let _guard = self.lock.lock().unwrap();
        let mut connection = self.connect()?;
        let transaction = connection.transaction()?;
        let existing: Option<String> = transaction
            .query_row(
                "SELECT id FROM tasks WHERE account_id = ? AND platform = ? AND
                 course_id = ? AND remote_id = ? AND title = ?",
                params![account_id, platform, course_id, remote_id, title],
                |row| row.get(0),
            )
            .optional()?;
        let task_id = existing.unwrap_or_else(|| Uuid::new_v4().simple().to_string());
        save_task(
            &transaction,
            account_id,
            &task_id,
            task,
            timestamp,
            "essay-lookup",
        )?;
        transaction.commit()?;
        Ok(task_id)
    }
}
