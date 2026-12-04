use std::path::PathBuf;
use std::time::Duration;

use cirnet_database::admin;
use cirnet_database::lock::{DatabaseLock, LockError, LockSpec};
use cirnet_database::{Pool, TransactionRef, WritePool};
use sqlx::{Connection, PgConnection};
use uuid::Uuid;

#[tokio::test]
#[ignore = "requires a disposable loopback PostgreSQL server and selected pg_dump/pg_restore binaries"]
async fn postgres_provision_backup_restore_and_dedicated_lock() {
    let admin_dsn = std::env::var("CIRNET_DATABASE_TEST_POSTGRES").unwrap();
    let parsed = url::Url::parse(&admin_dsn).unwrap();
    assert!(matches!(parsed.host_str(), Some("127.0.0.1" | "[::1]")));
    assert_eq!(parsed.path(), "/postgres");
    let dump = PathBuf::from(std::env::var_os("CIRNET_DATABASE_TEST_PG_DUMP").unwrap());
    let restore = PathBuf::from(std::env::var_os("CIRNET_DATABASE_TEST_PG_RESTORE").unwrap());

    let source = format!("cirnet_fixture_{}", Uuid::new_v4().simple());
    let recreated = format!("cirnet_fixture_{}", Uuid::new_v4().simple());
    admin::provision_postgres(&admin_dsn, &source)
        .await
        .unwrap();
    let mut source_dsn = parsed.clone();
    source_dsn.set_path(&source);
    let db = WritePool::open_existing(source_dsn.as_str()).await.unwrap();
    let mut tx = db.begin().await.unwrap();
    let TransactionRef::Postgres(connection) = tx.connection() else {
        panic!("expected PostgreSQL");
    };
    sqlx::query("CREATE TABLE fixture (id INTEGER PRIMARY KEY, content TEXT)")
        .execute(&mut *connection)
        .await
        .unwrap();
    sqlx::query("INSERT INTO fixture VALUES (1, 'example')")
        .execute(connection)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    let spec = LockSpec {
        postgres_key: 0x4349524e_54455354,
        sqlite_suffix: ".test.lock",
        deadline: Duration::from_secs(3),
    };
    let lock = DatabaseLock::acquire(source_dsn.as_str(), spec)
        .await
        .unwrap();
    assert!(matches!(
        DatabaseLock::acquire(source_dsn.as_str(), spec).await,
        Err(LockError::Busy)
    ));
    lock.check().await.unwrap();
    drop(lock);

    let dir = std::env::temp_dir().join(format!("cirnet-postgres-{}", Uuid::new_v4()));
    std::fs::create_dir(&dir).unwrap();
    let backup = dir.join("backup.dump");
    let historical_url = source_dsn
        .as_str()
        .replacen("postgresql://", "postgresql+psycopg://", 1);
    admin::backup_postgres(&historical_url, &backup, &dump)
        .await
        .unwrap();
    admin::restore_postgres(&admin_dsn, &recreated, &backup, &restore)
        .await
        .unwrap();
    assert!(
        admin::restore_postgres(&admin_dsn, &recreated, &backup, &restore)
            .await
            .is_err()
    );

    let mut recreated_dsn = parsed;
    recreated_dsn.set_path(&recreated);
    assert_eq!(
        admin::inventory(recreated_dsn.as_str())
            .await
            .unwrap()
            .tables,
        ["fixture"]
    );
    let read = Pool::open_readonly(recreated_dsn.as_str()).await.unwrap();
    let Pool::Postgres(pool) = read else {
        panic!("expected PostgreSQL");
    };
    let row: (i32, String) = sqlx::query_as("SELECT id, content FROM fixture")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(row, (1, "example".to_owned()));
    assert!(
        sqlx::query("DELETE FROM fixture")
            .execute(&pool)
            .await
            .is_err()
    );
    pool.close().await;
    let role = format!("cirnet_service_{}", Uuid::new_v4().simple());
    let mut connection = PgConnection::connect(recreated_dsn.as_str()).await.unwrap();
    for statement in [
        format!("CREATE ROLE {role} NOLOGIN"),
        "REVOKE CREATE ON SCHEMA public FROM PUBLIC".to_owned(),
        format!("GRANT USAGE ON SCHEMA public TO {role}"),
        format!("GRANT SELECT, INSERT ON fixture TO {role}"),
        format!("SET ROLE {role}"),
        "INSERT INTO fixture VALUES (2, 'service write')".to_owned(),
    ] {
        sqlx::query(&statement)
            .execute(&mut connection)
            .await
            .unwrap();
    }
    let refused = sqlx::query("CREATE TABLE forbidden (id INTEGER)")
        .execute(&mut connection)
        .await
        .unwrap_err();
    assert_eq!(
        refused.as_database_error().unwrap().code().as_deref(),
        Some("42501")
    );
    sqlx::query("RESET ROLE")
        .execute(&mut connection)
        .await
        .unwrap();
    connection.close().await.unwrap();
    db.close().await;
    std::fs::remove_file(backup).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[tokio::test]
#[ignore = "requires a disposable loopback PostgreSQL server"]
async fn postgres_advisory_lock_proves_unsigned_words_and_sticky_loss() {
    let admin_dsn = std::env::var("CIRNET_DATABASE_TEST_POSTGRES").unwrap();
    let parsed = url::Url::parse(&admin_dsn).unwrap();
    assert!(matches!(parsed.host_str(), Some("127.0.0.1" | "[::1]")));
    assert_eq!(parsed.path(), "/postgres");

    let name = format!("cirnet_lock_fixture_{}", Uuid::new_v4().simple());
    admin::provision_postgres(&admin_dsn, &name).await.unwrap();
    let mut url = parsed;
    url.set_path(&name);
    let url = url.as_str();
    let mut observer = PgConnection::connect(url).await.unwrap();
    for key in [
        -1,
        i64::MIN,
        0,
        0xffff_ffff,
        0x4349_524e_4554_0001,
        i64::MAX,
    ] {
        let spec = LockSpec {
            postgres_key: key,
            sqlite_suffix: ".test.lock",
            deadline: Duration::from_secs(3),
        };
        let lock = DatabaseLock::acquire(url, spec)
            .await
            .unwrap_or_else(|error| panic!("failed to acquire and prove key {key}: {error}"));
        lock.check().await.unwrap();
        assert!(matches!(
            DatabaseLock::acquire(url, spec).await,
            Err(LockError::Busy)
        ));

        let terminated: bool = sqlx::query_scalar(
            "SELECT pg_terminate_backend(pid, 1000) FROM pg_locks
             WHERE database = (SELECT oid FROM pg_database WHERE datname = current_database())
               AND locktype = 'advisory' AND mode = 'ExclusiveLock' AND granted AND objsubid = 1",
        )
        .fetch_one(&mut observer)
        .await
        .unwrap();
        assert!(
            terminated,
            "fixture advisory session should terminate for key {key}"
        );
        assert!(matches!(lock.check().await, Err(LockError::Lost)));
        assert!(lock.is_lost());
        let successor = DatabaseLock::acquire(url, spec).await.unwrap();
        assert!(matches!(lock.check().await, Err(LockError::Lost)));
        successor.check().await.unwrap();
        drop(successor);
    }
    observer.close().await.unwrap();
}
