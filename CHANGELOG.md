# Changelog

## Unreleased
- One teal accent in both themes, for the main buttons, selected rows, the open table, active filters and the keyboard focus ring; red only for delete and errors.
- The dark theme follows the system until you choose one in the More menu.
- Darker secondary text, so labels and counts are readable; a teal row hover in place of yellow; disabled buttons show plain grey.
- The row panel is closed by default, so the grid has the full width. Double-click a row, press Enter on the selected row, press ⌘I or use the new Row details button to open it; Esc, its × or ⌘I close it. pgquark remembers whether you left it open. A click or ↑/↓ selects a row either way.
- Double-clicking a cell opens the row panel; a single value opens in its own dialog from the panel, as before.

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
