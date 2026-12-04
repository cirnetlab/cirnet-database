use cirnet_database::{DbError, Pool, WritePool};
use sqlx::SqliteConnection;
use std::time::Duration;
use uuid::Uuid;

#[tokio::test]
async fn sqlite_durable_write_rollback_drop_and_read_only_rejection() {
    let directory = std::env::temp_dir().join(format!("cirnet-database-test-{}", Uuid::new_v4()));
    std::fs::create_dir(&directory).unwrap();
    let path = directory.join("fixture.sqlite");
    let url = format!("sqlite:///{}", path.to_string_lossy().replace('\\', "/"));
    assert!(matches!(
        WritePool::open_existing(&url).await,
        Err(DbError::Unavailable)
    ));

    let pool = WritePool::open_for_migration(&url).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("CREATE TABLE fixture (id INTEGER PRIMARY KEY)")
        .execute(sqlite(&mut tx))
        .await
        .unwrap();
    tx.commit().await.unwrap();

    let mut tx = pool.begin().await.unwrap();
    sqlx::query("INSERT INTO fixture (id) VALUES (1)")
        .execute(sqlite(&mut tx))
        .await
        .unwrap();
    tx.commit().await.unwrap();

    let mut tx = pool.begin().await.unwrap();
    sqlx::query("INSERT INTO fixture (id) VALUES (2)")
        .execute(sqlite(&mut tx))
        .await
        .unwrap();
    tx.rollback().await.unwrap();

    let mut tx = pool.begin().await.unwrap();
    sqlx::query("INSERT INTO fixture (id) VALUES (3)")
        .execute(sqlite(&mut tx))
        .await
        .unwrap();
    let same_pool = pool.clone();
    let waiting = tokio::spawn(async move { same_pool.begin().await });
    tokio::time::sleep(Duration::from_millis(30)).await;
    assert!(!waiting.is_finished());
    drop(tx);
    let tx = tokio::time::timeout(Duration::from_secs(5), waiting)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    tx.rollback().await.unwrap();

    pool.close().await;
    let snapshot = Pool::open_readonly(&url).await.unwrap();
    let Pool::Sqlite(pool) = snapshot else {
        panic!("expected SQLite");
    };
    let ids: Vec<i64> = sqlx::query_scalar("SELECT id FROM fixture ORDER BY id")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(ids, [1]);
    assert!(
        sqlx::query("DELETE FROM fixture")
            .execute(&pool)
            .await
            .is_err()
    );
    pool.close().await;
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(directory).unwrap();
}

fn sqlite(tx: &mut cirnet_database::WriteTransaction) -> &mut SqliteConnection {
    let cirnet_database::TransactionRef::Sqlite(connection) = tx.connection() else {
        panic!("expected SQLite");
    };
    connection
}
