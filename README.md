# pgquark

[![ci](https://github.com/atom36942/pgquark/actions/workflows/ci.yml/badge.svg)](https://github.com/atom36942/pgquark/actions/workflows/ci.yml)
[![release](https://img.shields.io/github/v/release/atom36942/pgquark)](https://github.com/atom36942/pgquark/releases/latest)
[![license](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

A fast, safe Postgres client in your browser. One small binary (about 3.5 MB, no runtime, no install):
browse tables, edit rows, run SQL, download results and check the database's health.

```bash
pgquark postgresql://user@localhost:5432/shop
```

pgquark prints an address and opens it in your browser. That's it.

## Why

- **Fast on big tables.** Pages are read by key (keyset paging, never `OFFSET`), so page 1,000 opens as fast as page 1.
  Rows go from Postgres's binary format straight to JSON, without building objects in between. Most actions answer in a few
  milliseconds.
- **Safe.** It listens on `127.0.0.1` only, under a random address made for each run, so no other website and no other user of
  your machine can reach it. Edits check that the row has not changed since you read it. A read-only mode refuses every write.
  Saved connections live in a file only you can read, never in the browser.
- **Small and plain.** One binary, one HTML page inside it, no accounts, no telemetry, nothing sent anywhere but your database.

## Features

| Area | What you get |
|---|---|
| Browse | Every schema; tables, views, materialized views; search |
| Grid | Sort on any column, filters (`=`, `<>`, `<`, `>`, `LIKE`, `ILIKE`, `IS NULL` and more, joined by and/or), exact count, row panel |
| Edit | Change a cell, add or delete a row, with a check against changes made meanwhile |
| Table details | Columns, overview, indexes, constraints, triggers, policies, privileges, statistics, partitions, dependencies, DDL |
| SQL | Run scripts or one statement, `EXPLAIN`, cancel, read-only mode, confirmation before writes, history |
| Download | CSV, SQL (`COPY` or `INSERT`), JSON Lines; streamed, so any size works |
| Health | Connections, cache hit rate, temp files, WAL, long and idle-in-transaction queries, with a verdict |
| Server | Settings, databases, roles, running queries, your login's permissions |
| Comfort | Saved connections, light and dark themes, resizable columns, keyboard shortcuts (`Ctrl/Cmd+Enter` runs SQL) |

## Install

Download the binary for your system from the [latest release](https://github.com/atom36942/pgquark/releases/latest)
(macOS Apple silicon and Intel, Linux x86_64 and arm64, Windows), unpack it and put `pgquark` on your `PATH`.

On macOS, a downloaded binary is quarantined the first time; allow it once with:

```bash
xattr -d com.apple.quarantine pgquark
```

Or build it with a current stable Rust:

```bash
cargo install --git https://github.com/atom36942/pgquark
```

## Use

```text
pgquark [postgres-url] [options]

  postgres-url   the database to open (else $PGQUARK_URL, else $DATABASE_URL, else connect in the page)

  --port <n>     listen on this port (default 5480, else any free one)
  --no-open      do not open the browser
  -V, --version  print the version
  -h, --help     print this help
```

The URL takes the usual Postgres options, for example `?sslmode=require` for a hosted database (verified against the public
certificate authorities). Without a URL, pgquark starts anyway: connect from the page, and save connections there for next time.

Stop it with `Ctrl+C`.

## Where things are kept

| What | Where |
|---|---|
| Saved connections and SQL history | `~/.config/pgquark/pgquark.json` (or `$XDG_CONFIG_HOME/pgquark/`; Windows: `%APPDATA%\pgquark\`), readable by you only |
| Theme, column widths, the SQL draft | your browser's local storage for the page |

Saved connections include passwords as you typed them, so the file is readable by you only. Nothing else is written.

## Build and test

```bash
cargo build --release          # target/release/pgquark
cargo test --release           # unit tests
PGQUARK_TEST_URL=postgresql://localhost/postgres cargo test --release   # and the end-to-end test against a real database
```

The end-to-end test starts the binary, creates a `quark_test` schema in that database, and drops it again at the end.

Layout: `src/main.rs` the command line, `src/app.rs` the server and its actions, `src/app/` the grid, edits, console,
downloads, health and catalog SQL, `src/encode.rs` Postgres binary values to JSON, `static/index.html` the whole page.

## License

[MIT](LICENSE)
