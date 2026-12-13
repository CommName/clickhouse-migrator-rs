# clickhouse-migrator

[![CI](https://github.com/CommName/clickhouse-migrator-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/CommName/clickhouse-migrator-rs/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/clickhouse-migrator.svg)](https://crates.io/crates/clickhouse-migrator)
[![docs.rs](https://img.shields.io/docsrs/clickhouse-migrator)](https://docs.rs/clickhouse-migrator)
[![MSRV](https://img.shields.io/badge/MSRV-1.89-blue.svg)](Cargo.toml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Rust crate for managing ClickHouse migrations easily.

## Development

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo deny check   # cargo install cargo-deny
cargo audit        # cargo install cargo-audit
```

Integration tests run against a real ClickHouse server and are ignored by default:

```sh
docker run -d --rm --name clickhouse -p 8123:8123 \
    -e CLICKHOUSE_SKIP_USER_SETUP=1 clickhouse/clickhouse-server
cargo test -- --include-ignored
```

The connection can be configured with `CLICKHOUSE_URL`, `CLICKHOUSE_USER` and `CLICKHOUSE_PASSWORD`.

## License

Licensed under the [MIT license](LICENSE).
