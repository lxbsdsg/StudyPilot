use rusqlite::Connection;
use std::{
    fs,
    path::{Path, PathBuf},
};

const SCHEMA_VERSION: i64 = 2;

pub(super) const LEGACY_SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS accounts (
    id TEXT PRIMARY KEY,
    platform TEXT NOT NULL,
    username TEXT NOT NULL,
    label TEXT NOT NULL DEFAULT '',
    secret BLOB,
    display_name TEXT NOT NULL DEFAULT '',
    user_id TEXT NOT NULL DEFAULT '',
    school TEXT NOT NULL DEFAULT '',
    session TEXT NOT NULL DEFAULT '{}',
    status TEXT NOT NULL DEFAULT 'ready',
    last_error TEXT NOT NULL DEFAULT '',
    last_refresh INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    UNIQUE(platform, username)
);

CREATE TABLE IF NOT EXISTS courses (
    account_id TEXT NOT NULL,
    platform TEXT NOT NULL,
    course_id TEXT NOT NULL,
    name TEXT NOT NULL,
    progress INTEGER NOT NULL DEFAULT 0,
    raw TEXT NOT NULL DEFAULT '{}',
    updated_at INTEGER NOT NULL,
    PRIMARY KEY(account_id, course_id)
);

CREATE TABLE IF NOT EXISTS tasks (
    id TEXT PRIMARY KEY,
    account_id TEXT NOT NULL,
    platform TEXT NOT NULL,
    course_id TEXT NOT NULL,
    course_name TEXT NOT NULL,
    title TEXT NOT NULL,
    remote_id TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'pending',
    deadline TEXT,
    url TEXT NOT NULL DEFAULT '',
    detail TEXT NOT NULL DEFAULT '',
    source TEXT NOT NULL DEFAULT 'task-list',
    raw TEXT NOT NULL DEFAULT '{}',
    first_seen INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    UNIQUE(account_id, platform, course_id, remote_id, title)
);

CREATE TABLE IF NOT EXISTS reminders (
    id TEXT PRIMARY KEY,
    account_id TEXT,
    task_id TEXT,
    title TEXT NOT NULL,
    remind_at TEXT NOT NULL,
    repeat_rule TEXT NOT NULL DEFAULT 'once',
    enabled INTEGER NOT NULL DEFAULT 1,
    last_triggered INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS completed_tasks (
    id TEXT PRIMARY KEY,
    task_id TEXT NOT NULL,
    account_id TEXT NOT NULL,
    platform TEXT NOT NULL,
    course_id TEXT NOT NULL,
    course_name TEXT NOT NULL,
    title TEXT NOT NULL,
    remote_id TEXT NOT NULL DEFAULT '',
    deadline TEXT,
    url TEXT NOT NULL DEFAULT '',
    detail TEXT NOT NULL DEFAULT '',
    source TEXT NOT NULL DEFAULT '',
    raw TEXT NOT NULL DEFAULT '{}',
    completed_at INTEGER NOT NULL,
    UNIQUE(task_id)
);

CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS platform_checks (
    platform TEXT PRIMARY KEY,
    status TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    checked_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_tasks_account ON tasks(account_id);
CREATE INDEX IF NOT EXISTS idx_tasks_deadline ON tasks(deadline);
CREATE INDEX IF NOT EXISTS idx_reminders_time ON reminders(remind_at, enabled);
CREATE INDEX IF NOT EXISTS idx_completed_at ON completed_tasks(completed_at);
"#;

pub(super) fn has_application_tables(connection: &Connection) -> anyhow::Result<bool> {
    let found = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master
          WHERE type = 'table' AND name IN
            ('accounts', 'courses', 'tasks', 'reminders', 'completed_tasks',
             'settings', 'platform_checks'))",
        [],
        |row| row.get::<_, i64>(0),
    )?;
    Ok(found != 0)
}

pub(super) fn migrate(connection: &Connection, path: &Path, legacy: bool) -> anyhow::Result<()> {
    let current =
        connection.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))?;
    anyhow::ensure!(
        current <= SCHEMA_VERSION,
        "Database schema v{current} is newer than supported v{SCHEMA_VERSION}"
    );
    if current == SCHEMA_VERSION {
        return Ok(());
    }

    let backup = if legacy {
        Some(backup_database(connection, path, current)?)
    } else {
        None
    };
    connection.execute_batch("BEGIN IMMEDIATE")?;
    let result = (|| -> anyhow::Result<()> {
        if legacy || current < 1 {
            connection.execute_batch(LEGACY_SCHEMA)?;
            connection.execute_batch(
                "CREATE INDEX IF NOT EXISTS idx_tasks_account ON tasks(account_id);
                 CREATE INDEX IF NOT EXISTS idx_tasks_deadline ON tasks(deadline);
                 CREATE INDEX IF NOT EXISTS idx_reminders_time ON reminders(remind_at, enabled);
                 CREATE INDEX IF NOT EXISTS idx_completed_at ON completed_tasks(completed_at);",
            )?;
        }
        if current < 2 {
            connection.execute_batch(
                "CREATE INDEX IF NOT EXISTS idx_accounts_activity
                    ON accounts(platform, status, last_refresh);",
            )?;
        }
        connection.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        connection.execute_batch("COMMIT")?;
        Ok(())
    })();
    if let Err(error) = result {
        let _ = connection.execute_batch("ROLLBACK");
        if let Some(backup) = backup.as_deref() {
            fs::copy(backup, path)?;
        }
        return Err(error);
    }
    if backup.is_some() {
        prune_backups(path);
    }
    Ok(())
}

fn backup_database(connection: &Connection, path: &Path, version: i64) -> anyhow::Result<PathBuf> {
    let directory = path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("backups");
    fs::create_dir_all(&directory)?;
    let timestamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("studypilot");
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("db");
    let destination = directory.join(format!("{stem}-v{version}-{timestamp}.{extension}"));
    let mut destination = destination;
    let mut suffix = 1;
    while destination.exists() {
        destination = directory.join(format!(
            "{stem}-v{version}-{timestamp}-{suffix}.{extension}"
        ));
        suffix += 1;
    }
    let mut target = Connection::open(&destination)?;
    {
        let backup = rusqlite::backup::Backup::new(connection, &mut target)?;
        backup.run_to_completion(100, std::time::Duration::from_millis(10), None)?;
    }
    Ok(destination)
}

fn prune_backups(path: &Path) {
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("studypilot");
    let directory = path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("backups");
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    let mut backups = entries
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with(&format!("{stem}-v"))
        })
        .collect::<Vec<_>>();
    backups.sort_by_key(|entry| {
        entry
            .metadata()
            .and_then(|metadata| metadata.modified())
            .ok()
    });
    backups.reverse();
    for entry in backups.into_iter().skip(5) {
        let _ = fs::remove_file(entry.path());
    }
}
