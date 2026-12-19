# pgquark

[![ci](https://github.com/atom36942/pgquark/actions/workflows/ci.yml/badge.svg)](https://github.com/atom36942/pgquark/actions/workflows/ci.yml)
[![release](https://img.shields.io/github/v/release/atom36942/pgquark)](https://github.com/atom36942/pgquark/releases/latest)
[![license](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

A fast, safe Postgres client in your browser. One small binary (about 3.5 MB, no runtime): browse tables, edit rows,
run SQL with completions, see how tables relate, download results and check the database's health.

```bash
pgquark postgresql://user@localhost:5432/shop
```

pgquark prints an address and opens it in your browser. That's it.

![The grid with the row panel](docs/grid.png)

## Why

- **Fast on big tables.** Pages are read by key (keyset paging, never `OFFSET`), so page 1,000 opens as fast as page 1.
  Rows go from Postgres's binary format straight to JSON, without building objects in between. Most actions answer in a few
  milliseconds.
- **Safe.** It listens on `127.0.0.1` only, under a random address made for each run, so no other website and no other user of
  your machine can reach it. Edits check that the row has not changed since you read it. A read-only mode refuses every write.
  Saved connections live in a file only you can read, never in the browser.
- **Any Postgres.** Local, in a container or hosted (RDS, Azure, Cloud SQL, Supabase, Neon and the like): the same URL psql
  takes, with the same `sslmode` rules.
- **Small and plain.** One binary, one HTML page inside it, no accounts, no telemetry, nothing sent anywhere but your database.

## Features

| Area | What you get |
|---|---|
| Browse | Every schema; tables, views, materialized views; search; `⌘K` / `Ctrl+K` jumps to any table in any schema |
| Grid | Sort on any column, filters (`=`, `<>`, `<`, `>`, `LIKE`, `ILIKE`, `IS NULL` and more, joined by and/or), exact count, row panel |
| Edit | Change a cell, add or delete a row, with a check against changes made meanwhile |
| Table details | Columns, overview, indexes, constraints, triggers, policies, privileges, statistics, partitions, dependencies, DDL |
| SQL | Completions for tables, columns (by alias too) and keywords; run scripts or one statement, `EXPLAIN`, cancel, read-only mode, confirmation before writes, history |
| Relationships | A diagram of a schema's tables and the foreign keys between them; hover a table to follow its links |
| Download | CSV, Excel (`.xlsx`), JSON, JSON Lines, SQL (`COPY` or `INSERT`); streamed, so any size works |
| Health | Connections, cache hit rate, temp files, WAL, long and idle-in-transaction queries, with a verdict |
| Server | Settings, databases, roles, running queries, your login's permissions |
| Comfort | Saved connections, light and dark themes, resizable columns, keyboard shortcuts (`Ctrl/Cmd+Enter` runs SQL) |

| | |
|---|---|
| ![SQL with completions](docs/sql.png) | ![Relationships](docs/relationships.png) |
| ![Jump to any table](docs/jump.png) | ![Dark theme](docs/grid-dark.png) |

## Compared with

| | pgquark | pgAdmin | DBeaver | TablePlus |
|---|---|---|---|---|
| What it is | One binary, page in your browser | Python web app or desktop app | Java desktop app | Native desktop app |
| Download | ~3.5 MB | hundreds of MB | hundreds of MB | tens of MB |
| Databases | Postgres only | Postgres only | Many | Many |
| Starts from a URL on the command line | Yes | No | No | No |
| Runs in a container or on a server you reach over SSH | Yes (`--bind`) | Yes | No | No |
| Open source | Yes (MIT) | Yes (PostgreSQL licence) | Community edition (Apache 2.0) | No (free tier, paid licence) |

pgquark is for opening a Postgres database quickly and safely, looking around, fixing a row, running a query and taking the
result away. For modelling, many database kinds, or a full admin console, those tools do more.

## Install

Pick one. Each puts a `pgquark` command on your `PATH` (see [How the command works](#how-the-command-works)).

**macOS and Linux, one line** (downloads the latest release, checks its SHA-256, installs to `~/.local/bin`):

```bash
curl -fsSL https://raw.githubusercontent.com/atom36942/pgquark/main/install.sh | sh
```

Set `PGQUARK_INSTALL_DIR=/usr/local/bin` for another folder, or `PGQUARK_VERSION=0.1.0` for another version.

**Homebrew** (macOS and Linux):

```bash
brew tap atom36942/pgquark https://github.com/atom36942/pgquark
brew install pgquark
```

**Docker** (amd64 and arm64):

```bash
docker run --rm -p 127.0.0.1:5480:5480 ghcr.io/atom36942/pgquark postgresql://user:password@host.docker.internal:5432/shop
```

Then open the address it prints. Inside a container, `localhost` is the container itself: use `host.docker.internal` for a
database on your machine, or the service name in Docker Compose.

**Windows**: download `pgquark-<version>-x86_64-pc-windows-msvc.zip` from the [latest release](https://github.com/atom36942/pgquark/releases/latest),
unpack `pgquark.exe` into a folder on your `PATH` (or run it from where it is).

**By hand**: every release has binaries for macOS (Apple silicon and Intel), Linux (x86_64 and arm64) and Windows, with
`SHA256SUMS`. A binary downloaded with a browser on macOS is quarantined the first time; allow it once with
`xattr -d com.apple.quarantine pgquark` (the installer and Homebrew don't need this; signed builds need a paid Apple
developer account, which this project does not have yet).

**From source** (a current stable Rust):

```bash
cargo install --git https://github.com/atom36942/pgquark
```

## How the command works

Installing puts one file, `pgquark`, into a folder your shell searches when you type a command: your `PATH`. After that you
run it from **any folder**; you never go back to where it was downloaded, and there is nothing else to keep next to it.

```bash
which pgquark                 # where it is, e.g. ~/.local/bin/pgquark
pgquark --version
```

If the shell says `command not found` after the one-line install, `~/.local/bin` is not on your `PATH` yet. Add it once:

```bash
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.zshrc    # bash: ~/.bashrc
```

and open a new terminal. Each run of `pgquark`:

1. connects to the database in the URL (or starts without one, and you connect from the page),
2. starts a small web server on `127.0.0.1`, port 5480 (or the next free one), under a random path made for this run,
3. opens that address in your browser and prints it, so you can open it again,
4. stops when you press `Ctrl+C` or close the terminal.

To update, run the same install command again (`brew upgrade pgquark` for Homebrew). To remove it, delete the file (`brew
uninstall pgquark`), and `~/.config/pgquark/` if you want your saved connections gone too.

## Use

```text
pgquark [postgres-url] [options]

  postgres-url   the database to open (else $PGQUARK_URL, else $DATABASE_URL, else connect in the page)

  --port <n>     listen on this port (default 5480, else any free one)
  --no-open      do not open the browser
  --bind <addr>  listen on this address instead of 127.0.0.1 (0.0.0.0 in a container)
  -V, --version  print the version
  -h, --help     print this help
```

Without a URL, pgquark starts anyway: connect from the page, and save connections there for next time. Stop it with `Ctrl+C`.

Examples:

```bash
pgquark postgresql://postgres@localhost/postgres
pgquark "postgresql://app:secret@db.example.com:5432/app?sslmode=verify-full"
pgquark "host=localhost dbname=shop user=me"         # the key=value form psql takes works too
DATABASE_URL=postgresql://localhost/shop pgquark      # read from the environment
```

On a server you reach over SSH, keep pgquark on `127.0.0.1` and forward the port: `ssh -L 5480:127.0.0.1:5480 server`, then
open the printed address on your machine. Use `--bind` only where something else (a container, a private network) keeps
others out: the random path is the only lock then.

### Encryption (sslmode)

pgquark reads the URL's `sslmode` and certificate options the way psql does:

| `sslmode` | Encrypted | Server certificate checked |
|---|---|---|
| `disable` | No | — |
| `allow`, `prefer` (default) | If the server offers it | No |
| `require` | Yes | No (as `verify-ca` when `sslrootcert` is given) |
| `verify-ca` | Yes | Signed by a trusted authority |
| `verify-full` | Yes | Signed by a trusted authority and made for this host name |

Trusted authorities: the file in `sslrootcert` (or `sslrootcert=system` for your system's), else `~/.postgresql/root.crt`
when it exists, else the public web authorities and your system's. `sslcert` and `sslkey` log in with a client certificate.
When a certificate is refused, the message says why and which option to change.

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
