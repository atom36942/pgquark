# Changelog

## 0.3.0 (2026-12-19)
- SQL is back as a sidebar tab after Matviews, with your history beside the editor; the header's SQL button is gone.
- One search: the sidebar's. It filters the open schema's list and, under it, lists matches from every other schema; ⌘K focuses it, ↑/↓ and Enter open a result. The separate Jump to table window and button are gone, and so is `/`.
- Read-only is switched only from its badge in the header (no longer also in the ☰ menu).
- Leaving SQL for Tables, Views or Matviews reopens what you had open there.

## 0.2.0 (2026-12-19)
- Any Postgres server's encryption, as psql reads the URL: `sslmode` disable, allow, prefer, require, verify-ca or verify-full; `sslrootcert` for a server's own CA (a file, or `system`); `sslcert` and `sslkey` for a client certificate. As in psql, prefer (the default) and require encrypt without checking the certificate, so cloud and self-signed servers connect; verify-ca and verify-full check it. A refused certificate says what to do.
- `--bind <address>` listens on another address than 127.0.0.1, for a container.
- Install with one line (`install.sh`, checked against the release's checksums), Homebrew (`Formula/pgquark.rb`, updated at each release) or the container image `ghcr.io/atom36942/pgquark`.
- One teal accent in both themes, for the main buttons, selected rows, the open table, active filters and the keyboard focus ring; red only for delete and errors.
- The dark theme follows the system until you choose one in the More menu.
- Darker secondary text, so labels and counts are readable; a teal row hover in place of yellow; disabled buttons show plain grey.
- The row panel is closed by default, so the grid has the full width. Double-click a row, press Enter on the selected row, press ⌘I or use the new Row details button to open it; Esc, its × or ⌘I close it. pgquark remembers whether you left it open. A click or ↑/↓ selects a row either way.
- Double-clicking a cell opens the row panel; a single value opens in its own dialog from the panel, as before.
- ⌘K (Ctrl+K) jumps to any table, view or materialized view in any schema: type part of a name, ↑/↓, Enter.
- SQL completions while you type: tables and views (`schema.` lists that schema's), columns of the tables in the query, by name or alias (`c.` after `FROM crm.company c`), and keywords. ↑/↓ choose, Enter or Tab take one, Esc closes, Ctrl+Space opens the list.
- Relationships (More menu): a diagram of the schema's tables, with a line for each foreign key to the column it points at; hover a table to follow its links, click a name to open it, zoom with the buttons or ⌘ scroll. Large schemas start with only the tables that have relationships.
- Downloads in Excel (`.xlsx`, one sheet, numbers as numbers, up to Excel's 1,048,575 rows) and JSON (one array of objects), streamed like the others.
- A quieter layout: one light header (dark in the dark theme) with the open table's tabs and, on the right, Jump to table (⌘K), SQL, the read-only or writes-on badge, and a ☰ menu (theme, database info, health, server, relationships, refresh, keyboard shortcuts, disconnect, version). The sidebar starts with the database and its host (a click shows its URL), then the schema, Tables · Views · Matviews, the filter and the list.
- The SQL bar starts with Run (⌘↵); each button has an icon; Reset is now a quiet Clear. The editor has line numbers.
- `?` lists the keyboard shortcuts, `/` filters the sidebar, ⌘B (Ctrl+B) shows or hides the sidebar.
- The schema picker shows its dropdown arrow again.
- README: screenshots, a comparison with pgAdmin, DBeaver and TablePlus, every way to install, how the command and `PATH` work, and the `sslmode` rules.

## 0.1.0 (2026-12-18)
First release.
- One binary: `pgquark [postgres-url]` serves the page on 127.0.0.1 under a random per-run token and opens your browser.
- Every user schema, with a schema picker; tables, views and materialized views.
- Table grid: keyset paging (no OFFSET, fast on any size), sort on any column, filters, exact count, large values cut to a preview.
- Edits: change a cell, add or delete a row; each checks the row was not changed by someone else since you read it.
- Table details: columns, overview, indexes, constraints, triggers, policies, privileges, statistics, partitions, dependencies, DDL.
- SQL console: run, explain, cancel, read-only mode, confirmation before writes, history.
- Downloads streamed straight from Postgres: CSV, SQL (COPY or INSERT), JSON Lines.
- Database health and server pages: connections, cache hit rate, temp spills, WAL, long and idle-in-transaction queries.
- Saved connections and history in `~/.config/pgquark/pgquark.json`, readable only by you; light and dark themes.
- TLS with the public CA roots (`sslmode=require`), keepalives and timeouts for far or flaky databases.
