use super::migrations::LEGACY_SCHEMA;
use super::*;
use crate::domain::TaskSnapshot;
use serde_json::json;

fn sample_task(title: &str) -> TaskSnapshot {
    TaskSnapshot {
        platform: "pigai".to_owned(),
        course_id: "pigai:all".to_owned(),
        course_name: "批改网作业".to_owned(),
        title: title.to_owned(),
        task_id: "1".to_owned(),
        status: "pending".to_owned(),
        deadline: Some("2026-11-11 23:59".to_owned()),
        url: "https://www.pigai.org/".to_owned(),
        detail: "作文".to_owned(),
        source: "wait-complete".to_owned(),
        raw: json!({}),
    }
}

#[test]
fn account_and_task_cache_lifecycle() {
    let directory = tempfile::tempdir().unwrap();
    let store = StoreInner::open(directory.path().join("test.db")).unwrap();
    let account = store
        .add_legacy_account("pigai", "tester", "test-password", "测试账号")
        .unwrap();
    let id = account.id.as_str();
    assert_eq!(account.username, "tester");
    store
        .replace_account_data(id, &[], &[sample_task("第1号 作文")])
        .unwrap();
    assert_eq!(store.list_tasks(None, None, None).unwrap().len(), 1);
    store.replace_account_data(id, &[], &[]).unwrap();
    assert!(store.list_tasks(None, None, None).unwrap().is_empty());
    assert!(store.delete_account(id).unwrap());
}

#[test]
fn completed_tasks_can_be_restored() {
    let directory = tempfile::tempdir().unwrap();
    let store = StoreInner::open(directory.path().join("test.db")).unwrap();
    let account = store
        .add_legacy_account("pigai", "tester", "test-password", "")
        .unwrap();
    let id = account.id.as_str();
    let task_id = store
        .upsert_task_snapshot(id, &sample_task("第1号 作文"))
        .unwrap();
    assert!(store.update_task_status(&task_id, "completed").unwrap());
    let completed = store.list_completed_tasks(7).unwrap();
    assert_eq!(completed[0]["title"], "第1号 作文");
    assert!(store.update_task_status(&task_id, "pending").unwrap());
    assert!(store.list_completed_tasks(7).unwrap().is_empty());
}

#[test]
fn refresh_keeps_manual_task_status() {
    let directory = tempfile::tempdir().unwrap();
    let store = StoreInner::open(directory.path().join("test.db")).unwrap();
    let account = store
        .add_legacy_account("pigai", "tester", "test-password", "")
        .unwrap();
    let id = account.id.as_str();
    let task = sample_task("第1号 作文");
    let task_id = store.upsert_task_snapshot(id, &task).unwrap();
    assert!(store.update_task_status(&task_id, "completed").unwrap());

    store
        .replace_account_data(id, &[], std::slice::from_ref(&task))
        .unwrap();

    let tasks = store.list_tasks(Some(id), None, None).unwrap();
    assert_eq!(tasks[0]["status"], "completed");
    assert_eq!(store.list_completed_tasks(7).unwrap().len(), 1);
}

#[test]
fn refresh_keeps_manual_tasks_removed_upstream() {
    let directory = tempfile::tempdir().unwrap();
    let store = StoreInner::open(directory.path().join("test.db")).unwrap();
    let account = store
        .add_legacy_account("pigai", "tester", "test-password", "")
        .unwrap();
    let id = account.id.as_str();
    let task_id = store
        .upsert_task_snapshot(id, &sample_task("第1号 作文"))
        .unwrap();
    assert!(store.update_task_status(&task_id, "completed").unwrap());

    store.replace_account_data(id, &[], &[]).unwrap();

    let completed = store.list_completed_tasks(7).unwrap();
    assert_eq!(completed.len(), 1);
    assert_eq!(completed[0]["id"], task_id);
}

#[test]
fn refresh_keeps_existing_deadline_when_upstream_has_none() {
    let directory = tempfile::tempdir().unwrap();
    let store = StoreInner::open(directory.path().join("test.db")).unwrap();
    let account = store
        .add_legacy_account("pigai", "tester", "test-password", "")
        .unwrap();
    let id = account.id.as_str();
    let task = sample_task("第1号 作文");
    store
        .upsert_task_snapshot(id, &task)
        .expect("initial task insert");
    store
        .upsert_task_snapshot(
            id,
            &TaskSnapshot {
                deadline: None,
                ..task
            },
        )
        .expect("refresh task update");

    assert_eq!(
        store.list_tasks(Some(id), None, None).unwrap()[0]["deadline"],
        "2026-11-11 23:59"
    );
}

#[test]
fn reminder_lifecycle() {
    let directory = tempfile::tempdir().unwrap();
    let store = StoreInner::open(directory.path().join("test.db")).unwrap();
    let reminder = store
        .add_reminder("完成作文", "2026-11-11T20:00", None, None, "once")
        .unwrap();
    let id = reminder["id"].as_str().unwrap();
    assert!(
        store
            .update_reminder(id, &json!({"enabled": false}))
            .unwrap()
    );
    assert_eq!(store.get_reminder(id).unwrap().unwrap()["enabled"], false);
    assert!(store.delete_reminder(id).unwrap());
}

#[test]
fn secret_file_is_created_once() {
    let directory = tempfile::tempdir().unwrap();
    let store = StoreInner::open(directory.path().join("test.db")).unwrap();
    let first = fs::read(store.secret_file.clone()).unwrap();
    store.ensure_secret_key().unwrap();
    let second = fs::read(store.secret_file.clone()).unwrap();
    assert_eq!(first, second);
    assert_eq!(first.len(), 32);
}

#[test]
fn legacy_database_is_backed_up_and_keeps_sessions() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("legacy.db");
    let connection = Connection::open(&path).unwrap();
    connection.execute_batch(LEGACY_SCHEMA).unwrap();
    connection
        .execute(
            "INSERT INTO accounts
             (id, platform, username, label, session, display_name, status,
              last_refresh, created_at, updated_at)
             VALUES ('legacy-account', 'pigai', 'student', 'Legacy',
                     '{\"cookies\": [{\"name\": \"auth\"}]}', 'Student',
                     'ready', 42, 1, 1)",
            [],
        )
        .unwrap();
    drop(connection);

    let store = StoreInner::open(&path).unwrap();
    let account = store.get_account("legacy-account").unwrap().unwrap();
    assert_eq!(account.display_name, "Student");
    assert_eq!(account.session["cookies"][0]["name"], "auth");
    let connection = store.connect().unwrap();
    assert_eq!(
        connection
            .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
            .unwrap(),
        2
    );
    let mut statement = connection
        .prepare("SELECT name FROM sqlite_master WHERE type = 'index'")
        .unwrap();
    let indexes = statement
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert!(indexes.iter().any(|name| name == "idx_accounts_activity"));
    assert_eq!(
        directory.path().join("backups").read_dir().unwrap().count(),
        1
    );
    assert!(
        store
            .add_legacy_account("pigai", "student", "new-secret", "")
            .is_ok()
    );
}

#[test]
fn copied_legacy_database_keeps_credentials_and_cached_workflows() {
    let directory = tempfile::tempdir().unwrap();
    let source_dir = directory.path().join("source");
    fs::create_dir_all(&source_dir).unwrap();
    let source = StoreInner::open(source_dir.join("studypilot.db")).unwrap();
    let account = source
        .add_legacy_account("pigai", "legacy-student", "legacy-secret", "旧账号")
        .unwrap();
    let task = TaskSnapshot {
        status: "completed".to_owned(),
        ..sample_task("旧任务")
    };
    let task_id = source.upsert_task_snapshot(&account.id, &task).unwrap();
    source
        .add_reminder(
            "旧提醒",
            "2099-12-31T20:00",
            Some(&account.id),
            Some(&task_id),
            "weekly",
        )
        .unwrap();
    source
        .set_platform_check("pigai", "verified", "旧数据库验证")
        .unwrap();
    source
        .connect()
        .unwrap()
        .execute(
            "INSERT INTO settings(key, value) VALUES ('legacy-key', ?)",
            [r#"{"enabled":true}"#],
        )
        .unwrap();

    let copied_dir = directory.path().join("copied");
    fs::create_dir_all(&copied_dir).unwrap();
    fs::copy(
        source_dir.join("studypilot.db"),
        copied_dir.join("studypilot.db"),
    )
    .unwrap();
    fs::copy(source_dir.join("secret.key"), copied_dir.join("secret.key")).unwrap();
    assert!(
        fs::read(copied_dir.join("secret.key"))
            .unwrap()
            .iter()
            .any(|byte| *byte != 0)
    );

    let copied = StoreInner::open(copied_dir.join("studypilot.db")).unwrap();
    let copied_account = copied.get_account(&account.id).unwrap().unwrap();
    assert_eq!(copied_account.session["version"], Value::Null);
    assert_eq!(copied_account.last_refresh, 0);
    let (_, password) = copied.load_credentials(&account.id).unwrap().unwrap();
    assert_eq!(password, "legacy-secret");
    let copied_tasks = copied.list_tasks(Some(&account.id), None, None).unwrap();
    assert_eq!(copied_tasks.len(), 1);
    assert_eq!(copied_tasks[0]["status"], "completed");
    let reminders = copied.list_reminders().unwrap();
    assert_eq!(reminders.len(), 1);
    assert_eq!(reminders[0]["repeat_rule"], "weekly");
    assert_eq!(
        copied.get_setting("legacy-key").unwrap().unwrap()["enabled"],
        true
    );
    assert_eq!(
        copied.get_platform_checks().unwrap()["pigai"]["status"],
        "verified"
    );
}

#[test]
fn failed_snapshot_rolls_back_both_account_and_course_changes() {
    use crate::domain::CourseSnapshot;

    let directory = tempfile::tempdir().unwrap();
    let store = StoreInner::open(directory.path().join("test.db")).unwrap();
    let account = store
        .add_legacy_account("pigai", "student", "secret", "")
        .unwrap();
    let course = CourseSnapshot {
        id: "original".into(),
        ..Default::default()
    };
    store
        .replace_account_data(&account.id, &[course], &[])
        .unwrap();
    let before = store.list_courses(Some(&account.id)).unwrap();

    // Duplicate course IDs force a failure after the account and first course were written.
    let next = CourseSnapshot {
        id: "new".into(),
        ..Default::default()
    };
    let result = store.replace_account_snapshot(
        &account.id,
        &json!({"version": 2}),
        Some("changed"),
        None,
        None,
        123,
        &[next.clone(), next],
        &[],
    );
    assert!(result.is_err());
    assert_eq!(store.list_courses(Some(&account.id)).unwrap(), before);
    let after = store.get_account(&account.id).unwrap().unwrap();
    assert_eq!(after.display_name, account.display_name);
    assert_eq!(after.session, account.session);
}

#[test]
fn task_sources_and_manual_status_survive_shared_snapshot_writes() {
    let directory = tempfile::tempdir().unwrap();
    let store = StoreInner::open(directory.path().join("test.db")).unwrap();
    let account = store
        .add_legacy_account("pigai", "student", "secret", "")
        .unwrap();
    let mut task = sample_task("作文");
    task.source.clear();
    task.status.clear();
    let id = store.upsert_task_snapshot(&account.id, &task).unwrap();
    let original = store.get_task(&id).unwrap().unwrap();
    assert_eq!(original["source"], "essay-lookup");
    assert_eq!(original["status"], "pending");
    store.update_task_status(&id, "ignored").unwrap();
    assert!(
        store
            .replace_account_snapshot(&account.id, &json!({}), None, None, None, 123, &[], &[task],)
            .unwrap()
    );
    let refreshed = store.get_task(&id).unwrap().unwrap();
    assert_eq!(refreshed["source"], "task-list");
    assert_eq!(refreshed["status"], "ignored");
}
