use std::path::Path;

use cirnet_database::{Pool, TransactionRef, WritePool, WriteTransaction, admin, migration};

fn sqlite_url(path: &Path) -> String {
    format!("sqlite:///{}", path.to_string_lossy().replace('\\', "/"))
}

fn session() -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("cirnet-database-test-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&path).unwrap();
    path
}

fn sqlite(tx: &mut WriteTransaction) -> &mut sqlx::SqliteConnection {
    let TransactionRef::Sqlite(connection) = tx.connection() else {
        panic!("expected SQLite");
    };
    connection
}

#[tokio::test]
async fn sqlite_backup_and_restore_preserve_data_without_clobbering() {
    let dir = session();
    let original = dir.join("live.sqlite");
    let backup = dir.join("backup.sqlite");
    let recovered = dir.join("restore.sqlite");
    let url = sqlite_url(&original);
    let db = WritePool::open_for_migration(&url).await.unwrap();
    let mut tx = db.begin().await.unwrap();
    sqlx::query("CREATE TABLE data (id INTEGER PRIMARY KEY, content TEXT)")
        .execute(sqlite(&mut tx))
        .await
        .unwrap();
    sqlx::query("INSERT INTO data VALUES (1, 'example')")
        .execute(sqlite(&mut tx))
        .await
        .unwrap();
    tx.commit().await.unwrap();

    admin::backup_sqlite(&url, &backup).await.unwrap();
    let first = std::fs::read(&backup).unwrap();
    assert!(matches!(
        admin::backup_sqlite(&url, &backup).await,
        Err(admin::AdminError::Destination)
    ));
    assert_eq!(std::fs::read(&backup).unwrap(), first);
    let old_journal = dir.join("restore.sqlite-journal");
    std::fs::write(&old_journal, b"fixture journal").unwrap();
    assert!(matches!(
        admin::restore_sqlite(&backup, &recovered).await,
        Err(admin::AdminError::Destination)
    ));
    assert!(!recovered.exists());
    assert_eq!(std::fs::read(&old_journal).unwrap(), b"fixture journal");
    std::fs::remove_file(old_journal).unwrap();
    admin::restore_sqlite(&backup, &recovered).await.unwrap();
    assert_eq!(
        admin::inventory(&sqlite_url(&recovered))
            .await
            .unwrap()
            .tables,
        ["data"]
    );
    admin::health(&sqlite_url(&recovered)).await.unwrap();
    let read = Pool::open_readonly(&sqlite_url(&recovered)).await.unwrap();
    let Pool::Sqlite(pool) = read else {
        panic!("expected SQLite");
    };
    let pair: (i64, String) = sqlx::query_as("SELECT id, content FROM data")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(pair, (1, "example".to_string()));
    pool.close().await;
    admin::optimize(&url).await.unwrap();
    db.close().await;
    for path in [original, backup, recovered] {
        std::fs::remove_file(path).unwrap();
    }
    std::fs::remove_dir(dir).unwrap();
}

#[tokio::test]
async fn sqlite_archive_accepts_native_paths_with_special_characters() {
    use sqlx::{Connection, sqlite::SqliteConnectOptions};

    let dir = session();
    let root = dir.canonicalize().unwrap();
    #[cfg(windows)]
    let backup = root.join("backup #%25.sqlite");
    #[cfg(not(windows))]
    let backup = root.join("backup ?#%25.sqlite");
    let output = root.join("restored #%25.sqlite");
    let live = dir.join("live.sqlite");
    let db = WritePool::open_for_migration(&sqlite_url(&live))
        .await
        .unwrap();
    let mut tx = db.begin().await.unwrap();
    sqlx::query("CREATE TABLE records (id INTEGER PRIMARY KEY)")
        .execute(sqlite(&mut tx))
        .await
        .unwrap();
    sqlx::query("INSERT INTO records VALUES (41)")
        .execute(sqlite(&mut tx))
        .await
        .unwrap();
    tx.commit().await.unwrap();
    db.close().await;

    admin::backup_sqlite(&sqlite_url(&live), &backup)
        .await
        .unwrap();
    admin::restore_sqlite(&backup, &output).await.unwrap();
    let options = SqliteConnectOptions::new()
        .filename(&output)
        .read_only(true);
    let mut connection = sqlx::SqliteConnection::connect_with(&options)
        .await
        .unwrap();
    let id: i64 = sqlx::query_scalar("SELECT id FROM records")
        .fetch_one(&mut connection)
        .await
        .unwrap();
    assert_eq!(id, 41);
    connection.close().await.unwrap();
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 3);
    for path in [live, backup, output] {
        std::fs::remove_file(path).unwrap();
    }
    std::fs::remove_dir(dir).unwrap();
}

struct FixtureMigrations {
    fail: bool,
}

impl migration::AlembicMigrations for FixtureMigrations {
    type Error = sqlx::Error;

    fn revisions(&self) -> &'static [&'static str] {
        &["0001", "0002"]
    }
    fn lock_key(&self) -> i64 {
        0x4349524e
    }
    async fn apply(&self, tx: &mut WriteTransaction, index: usize) -> Result<(), Self::Error> {
        let sql = match index {
            0 => "CREATE TABLE data (id INTEGER PRIMARY KEY)",
            1 if self.fail => "INSERT INTO data VALUES (1), (1)",
            1 => "INSERT INTO data VALUES (1)",
            _ => unreachable!(),
        };
        sqlx::query(sql).execute(sqlite(tx)).await.map(|_| ())
    }
}

#[tokio::test]
async fn migration_rolls_back_schema_and_marker_together_on_failure() {
    let dir = session();
    let path = dir.join("migration.sqlite");
    let url = sqlite_url(&path);
    let error = migration::migrate(&url, &FixtureMigrations { fail: true })
        .await
        .unwrap_err();
    assert!(matches!(error, migration::MigrationFailure::Step(_)));
    assert!(admin::inventory(&url).await.unwrap().tables.is_empty());
    let first = migration::migrate(&url, &FixtureMigrations { fail: false })
        .await
        .unwrap();
    assert_eq!((first.from, first.to, first.applied), (None, "0002", 2));
    let repeat = migration::migrate(&url, &FixtureMigrations { fail: false })
        .await
        .unwrap();
    assert_eq!(
        (repeat.from, repeat.to, repeat.applied),
        (Some("0002"), "0002", 0)
    );
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
