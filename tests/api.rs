// End to end: the built binary, its token, and its API against a real database. Runs when PGQUARK_TEST_URL names a database
// it may create and drop schemas in (CI: a throwaway Postgres); without it, the test says so and passes.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};

struct Server {
    child: Child,
    port: u16,
    token: String,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn start(url: &str) -> Server {
    let mut child = Command::new(env!("CARGO_BIN_EXE_pgquark")).args([url, "--port", "0", "--no-open"]).stdout(Stdio::piped()).spawn().expect("pgquark starts");
    let mut lines = BufReader::new(child.stdout.take().expect("stdout"));
    let mut line = String::new();
    lines.read_line(&mut line).expect("the address line");
    // pgquark: open http://127.0.0.1:<port>/<token>/ (...)
    let address = line.split_whitespace().find(|word| word.starts_with("http://")).expect("an address").to_string();
    let rest = address.trim_start_matches("http://127.0.0.1:");
    let (port, token) = rest.split_once('/').expect("port and token");
    let server = Server { child, port: port.parse().expect("a port"), token: token.trim_end_matches('/').to_string() };
    std::thread::spawn(move || for _ in lines.lines() {});
    server
}

fn http(server: &Server, method: &str, path: &str, body: &str) -> (u16, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", server.port)).expect("connects");
    write!(stream, "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).expect("sent");
    let mut answer = String::new();
    stream.read_to_string(&mut answer).expect("read");
    let status = answer[9..12].parse().expect("a status");
    let body = answer.split_once("\r\n\r\n").map(|(_, body)| body.to_string()).unwrap_or_default();
    (status, body)
}

// a binary answer (an .xlsx): its raw bytes
fn http_bytes(server: &Server, body: &str) -> Vec<u8> {
    let mut stream = TcpStream::connect(("127.0.0.1", server.port)).expect("connects");
    write!(stream, "POST /{}/api HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", server.token, body.len()).expect("sent");
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).expect("read");
    answer
}

fn api(server: &Server, body: serde_json::Value) -> serde_json::Value {
    let (status, text) = http(server, "POST", &format!("/{}/api", server.token), &body.to_string());
    let answer: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|_| panic!("JSON from {body}: {text}"));
    assert_eq!((status, &answer["status"]), (200, &serde_json::json!(1)), "{body} answered {text}");
    answer["message"].clone()
}

#[test]
fn browses_edits_and_queries_a_database() {
    let Ok(url) = std::env::var("PGQUARK_TEST_URL") else {
        eprintln!("PGQUARK_TEST_URL is not set: the end-to-end test is skipped");
        return;
    };
    let server = start(&url);
    // waits for the first connection at start
    let mut tries = 0;
    let setup = loop {
        let (status, text) = http(&server, "POST", &format!("/{}/api", server.token), &serde_json::json!({"action": "query", "sql": "DROP SCHEMA IF EXISTS quark_test CASCADE; CREATE SCHEMA quark_test; CREATE TABLE quark_test.item (id bigserial PRIMARY KEY, name text NOT NULL, price numeric(10,2), tags jsonb); INSERT INTO quark_test.item (name, price, tags) SELECT 'item ' || g, g * 1.5, jsonb_build_array(g) FROM generate_series(1, 2500) g", "is_confirmed": true}).to_string());
        if status == 200 || tries > 50 {
            break text;
        }
        tries += 1;
        std::thread::sleep(std::time::Duration::from_millis(100));
    };
    assert!(setup.contains("\"status\":1"), "setup: {setup}");

    // the token guards everything; the page carries the version
    assert_eq!(http(&server, "GET", "/", "").0, 403);
    assert_eq!(http(&server, "GET", "/0123456789abcdef0123456789abcdef/", "").0, 403);
    let (status, page) = http(&server, "GET", &format!("/{}/", server.token), "");
    assert_eq!(status, 200);
    assert!(page.contains(env!("CARGO_PKG_VERSION")) && !page.contains("{{pgquark_version}}"));

    // the tree has every user schema
    let tree = api(&server, serde_json::json!({"action": "schema"}));
    assert_eq!(tree["tree"]["quark_test"]["table"][0]["name"], "item");

    // keyset pages: newest first, the next page after the last key, an exact count
    let first = api(&server, serde_json::json!({"action": "rows", "schema": "quark_test", "table": "item", "limit": 1000, "is_meta": 1}));
    assert_eq!(first["rows"].as_array().unwrap().len(), 1000);
    assert_eq!(first["rows"][0][0], 2500);
    let next = api(&server, serde_json::json!({"action": "rows", "schema": "quark_test", "table": "item", "pk": "id", "is_desc": true, "limit": 1000, "after": first["after"]}));
    assert_eq!(next["rows"][0][0], 1500);
    let filtered = api(&server, serde_json::json!({"action": "count", "schema": "quark_test", "table": "item", "filters": [{"col": "price", "op": ">", "value": "3000"}]}));
    assert_eq!(filtered["count"], 500, "{filtered}");

    // a row: inserted, changed when unchanged since read, refused when changed meanwhile, deleted
    let inserted = api(&server, serde_json::json!({"action": "insert_row", "schema": "quark_test", "table": "item", "values": {"name": "new", "price": "9.99"}}));
    let id = inserted["rows"][0][0].as_i64().unwrap();
    let changed = api(&server, serde_json::json!({"action": "update_cell", "schema": "quark_test", "table": "item", "column": "name", "pk_value": id, "original": "new", "value": "renamed"}));
    assert_eq!(changed["rows"][0][1], "renamed");
    let (_, stale) = http(
        &server,
        "POST",
        &format!("/{}/api", server.token),
        &serde_json::json!({"action": "update_cell", "schema": "quark_test", "table": "item", "column": "name", "pk_value": id, "original": "new", "value": "again"}).to_string(),
    );
    assert!(stale.contains("\"status\":0"), "a stale edit is refused: {stale}");
    let deleted =
        api(&server, serde_json::json!({"action": "delete_row", "schema": "quark_test", "table": "item", "pk_value": id, "original": {"id": id, "name": "renamed", "price": "9.99", "tags": null}}));
    assert_eq!(deleted["deleted"], 1);

    // the console: rows, read-only mode refuses writes
    let result = api(&server, serde_json::json!({"action": "query", "sql": "SELECT count(*) AS n FROM quark_test.item"}));
    assert_eq!(result["rows"][0][0], 2500, "{result}");
    let (_, refused) =
        http(&server, "POST", &format!("/{}/api", server.token), &serde_json::json!({"action": "query", "sql": "DELETE FROM quark_test.item", "is_read_only": true, "is_confirmed": true}).to_string());
    assert!(refused.contains("\"status\":0"), "read-only: {refused}");

    // a download streams every row
    let (status, csv) =
        http(&server, "POST", &format!("/{}/api", server.token), &serde_json::json!({"action": "stream", "sql": "SELECT id, name FROM quark_test.item ORDER BY id", "file_format": "csv"}).to_string());
    assert_eq!(status, 200, "{csv}");
    assert!(csv.contains("2500"), "the last row is there");
    let (status, json) =
        http(&server, "POST", &format!("/{}/api", server.token), &serde_json::json!({"action": "stream", "sql": "SELECT id FROM quark_test.item ORDER BY id", "file_format": "json"}).to_string());
    assert_eq!(status, 200, "{json}");
    assert!(json.contains("[\n{\"id\":1},\n") && json.contains("{\"id\":2500}\n]"), "a JSON array of every row");
    let xlsx = http_bytes(&server, &serde_json::json!({"action": "stream", "sql": "SELECT id, 'a & b' AS label FROM quark_test.item ORDER BY id", "file_format": "xlsx"}).to_string());
    let has = |needle: &[u8]| xlsx.windows(needle.len()).any(|window| window == needle);
    assert!(has(b"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"), "served as Excel");
    assert!(has(b"PK\x03\x04") && has(b"PK\x05\x06"), "a whole ZIP");
    assert!(has(b"<c><v>2500</v></c>") && has(b"a &amp; b"), "every row, numbers as numbers, text escaped");

    // the map: every column and foreign key, for completions and the diagram
    let map = api(&server, serde_json::json!({"action": "map"}));
    assert!(map["columns"].as_array().expect("columns").iter().any(|column| column[0] == "quark_test" && column[1] == "item" && column[2] == "id"), "{map}");

    api(&server, serde_json::json!({"action": "query", "sql": "DROP SCHEMA quark_test CASCADE", "is_confirmed": true}));
}
