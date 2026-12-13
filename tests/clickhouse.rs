//! Integration tests that run against a real ClickHouse server.
//!
//! They are `#[ignore]`d so a plain `cargo test` does not need a server.
//! To run them locally:
//!
//! ```sh
//! docker run -d --rm --name clickhouse -p 8123:8123 \
//!     -e CLICKHOUSE_SKIP_USER_SETUP=1 clickhouse/clickhouse-server
//! cargo test -- --include-ignored
//! ```
//!
//! The connection can be configured with `CLICKHOUSE_URL`, `CLICKHOUSE_USER`
//! and `CLICKHOUSE_PASSWORD`.

use std::time::{SystemTime, UNIX_EPOCH};

use clickhouse::Client;

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_owned())
}

fn client() -> Client {
    Client::default()
        .with_url(env_or("CLICKHOUSE_URL", "http://localhost:8123"))
        .with_user(env_or("CLICKHOUSE_USER", "default"))
        .with_password(env_or("CLICKHOUSE_PASSWORD", ""))
}

/// A database name unique to this test run, so tests never collide.
fn unique_database(prefix: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    format!("{prefix}_{}_{nanos}", std::process::id())
}

#[tokio::test]
#[ignore = "requires a running ClickHouse server, see the module docs"]
async fn server_is_reachable() {
    let one: u8 = client()
        .query("SELECT 1")
        .fetch_one()
        .await
        .expect("SELECT 1 failed");
    assert_eq!(one, 1, "SELECT 1 should return 1");
}

#[tokio::test]
#[ignore = "requires a running ClickHouse server, see the module docs"]
async fn can_create_and_drop_a_table() {
    let client = client();
    let database = unique_database("it_create_drop");

    client
        .query(&format!("CREATE DATABASE {database}"))
        .execute()
        .await
        .expect("CREATE DATABASE failed");
    client
        .query(&format!(
            "CREATE TABLE {database}.events (id UInt64) ENGINE = MergeTree ORDER BY id"
        ))
        .execute()
        .await
        .expect("CREATE TABLE failed");

    let tables: u64 = client
        .query("SELECT count() FROM system.tables WHERE database = ? AND name = 'events'")
        .bind(&database)
        .fetch_one()
        .await
        .expect("querying system.tables failed");

    client
        .query(&format!("DROP DATABASE {database}"))
        .execute()
        .await
        .expect("DROP DATABASE failed");

    assert_eq!(
        tables, 1,
        "the created table should be listed in system.tables"
    );
}
