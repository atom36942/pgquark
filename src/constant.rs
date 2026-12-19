// Every fixed number and name in one place.

pub const BIND_ADDRESS: &str = "127.0.0.1";
pub const PORT: u16 = 5480; // tried first without --port; taken: any free one
pub const TOKEN_BYTES: usize = 16;
pub const API_PATH: &str = "api"; // `/<token>/api`; the page is `/<token>/`
pub const VERSION_MARK: &str = "{{pgquark_version}}"; // in the page, replaced once at start
pub const HTML_KIND: &str = "text/html; charset=utf-8";
pub const JSON_KIND: &str = "application/json";
pub const PAGE_CONTENT_POLICY: &str = "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; object-src 'none'; form-action 'none'";
pub const ENV_KEYS: [&str; 2] = ["PGQUARK_URL", "DATABASE_URL"]; // read in order when no URL is given

pub const STORED_FILE: &str = "pgquark/pgquark.json"; // under $XDG_CONFIG_HOME, else ~/.config; mode 0600
pub const STORED_KEYS: [&str; 2] = ["connections", "sql_history"];
pub const STORED_BYTES_MAX: usize = 8 * 1024 * 1024;

pub const POOL_SIZE_MAX: usize = 4; // grid, lists, health; the console has its own connection
pub const POOL_WARM: usize = 2; // opened at connect: a table's columns and rows are read at once
pub const SCHEMA: &str = "public";
pub const QUERY_TIMEOUT_SEC: u64 = 30;
pub const STREAM_TIMEOUT_SEC: u64 = 300;
pub const HEALTH_TIMEOUT_SEC: u64 = 20;
pub const LONG_QUERY_SEC: u64 = 5;
pub const HEALTH_IDLE_TRANSACTION_SEC: u64 = 60;
pub const QUERY_SHOWN_CHARS: usize = 500; // a running query's text in health and server
pub const CONNECTIONS_PERCENT: (f64, f64) = (60.0, 80.0); // of max_connections
pub const MEMORY_HIT_PERCENT: (f64, f64) = (99.0, 95.0); // below: reads served from RAM
pub const MEMORY_HIT_READS_MIN: f64 = 10000.0; // fewer: not judged
pub const SPILL_BYTES_A_DAY: (f64, f64) = (512.0 * 1024.0 * 1024.0, 5.0 * 1024.0 * 1024.0 * 1024.0); // work_mem spilled to temp files
pub const WAL_PERCENT: (f64, f64) = (50.0, 100.0); // of max_wal_size per checkpoint interval
pub const DAY_SEC: f64 = 86400.0;
pub const POSTGRES_VERSION_STAT_CHECKPOINTER: i64 = 170000; // server_version_num from which pg_stat_checkpointer dates the counters
pub const POSTGRES_VERSION_STAT_WAL: i64 = 140000; // server_version_num from which pg_stat_wal is there
pub const MS_PER_SEC: u64 = 1000;
pub const TOP_ROWS: i64 = 50;
pub const PAGE_ROWS: i64 = 1000;
pub const PAGE_ROWS_MAX: i64 = 5000;
pub const FILTER_MAX: usize = 10;
pub const FILTER_OPERATOR: [&str; 10] = ["=", "<>", ">", "<", ">=", "<=", "LIKE", "ILIKE", "IS NULL", "IS NOT NULL"];
pub const MAP_COLUMNS_MAX: usize = 50000; // the map's columns: past this the editor completes the first ones only
pub const CUT_BYTES: usize = 16384; // a larger cell comes as a preview
pub const CUT_PREVIEW_CHARS: usize = 1000;
pub const RESULT_ROWS_MAX: usize = 10000; // shown by the console; a download sends all
pub const RESULT_BYTES_MAX: usize = 16 * 1024 * 1024;
pub const INSERT_ROWS: usize = 500;
pub const CHUNK_BYTES: usize = 65536;
pub const STREAM_QUEUE_CHUNKS: usize = 16; // a slow browser never fills memory

pub const POSTGRES_KEEPALIVE_IDLE_SEC: u64 = 60;
pub const POSTGRES_KEEPALIVE_INTERVAL_SEC: u64 = 10;
pub const POSTGRES_KEEPALIVE_RETRIES: u32 = 3;
pub const POSTGRES_UNANSWERED_TIMEOUT_SEC: u64 = 30;
pub const POSTGRES_CONNECT_TIMEOUT_SEC: u64 = 5;
pub const POSTGRES_POOL_WAIT_TIMEOUT_SEC: u64 = 5;
