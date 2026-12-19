// pgquark: a Postgres client in the browser, from one small binary. `pgquark [postgres-url] [--port N] [--no-open]`.

mod app;
mod constant;
mod encode;
mod postgres;
mod tls;

use constant::ENV_KEYS;

const HELP: &str = "pgquark: browse, edit and query a Postgres database in your browser

Usage: pgquark [postgres-url] [options]

  postgres-url   the database to open, e.g. postgresql://user@localhost:5432/shop
                 (else $PGQUARK_URL, else $DATABASE_URL, else connect in the page)

Options:
  --port <n>     listen on this port (default 5480, else any free one)
  --no-open      do not open the browser
  --bind <addr>  listen on this address instead of 127.0.0.1 (0.0.0.0 in a container)
  -V, --version  print the version
  -h, --help     print this help

pgquark listens on 127.0.0.1 only, under a random address printed at start.
Encryption follows the URL's sslmode as psql's does (disable, allow, prefer, require,
verify-ca, verify-full), with sslrootcert, sslcert and sslkey for your own certificates.
Saved connections and history: ~/.config/pgquark/pgquark.json (private to you).";

#[tokio::main]
async fn main() {
    let options = options(std::env::args().skip(1).collect()).unwrap_or_else(|problem| stop(&[problem, "pgquark --help shows the usage".to_string()]));
    app::run(options).await;
}

fn options(words: Vec<String>) -> Result<app::Options, String> {
    let mut options = app::Options { port: None, url: None, is_open: true, bind: constant::BIND_ADDRESS.to_string() };
    let mut words = words.into_iter();
    while let Some(word) = words.next() {
        match word.as_str() {
            "-h" | "--help" => {
                println!("{HELP}");
                std::process::exit(0);
            }
            "-V" | "--version" => {
                println!("pgquark {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            "--no-open" => options.is_open = false,
            "--bind" => options.bind = words.next().ok_or("--bind needs an address, e.g. 0.0.0.0 in a container")?,
            "--port" => {
                let value = words.next().ok_or("--port needs a number")?;
                options.port = Some(value.parse().map_err(|_| format!("--port needs a number from 1 to 65535, got '{value}'"))?);
            }
            word if word.starts_with('-') => return Err(format!("unknown option: {word}")),
            url if options.url.is_none() => options.url = Some(url.to_string()),
            extra => return Err(format!("one database URL only; also given: {extra}")),
        }
    }
    if options.url.is_none() {
        options.url = ENV_KEYS.iter().find_map(|key| std::env::var(key).ok().filter(|value| !value.trim().is_empty()));
    }
    Ok(options)
}

pub fn say(line: &str) {
    println!("pgquark: {line}");
}

pub fn stop(messages: &[String]) -> ! {
    for message in messages {
        eprintln!("pgquark: {message}");
    }
    std::process::exit(1)
}

// The system's own opener; a failure only means the user opens the printed address themselves.
pub fn browser_open(address: &str) {
    let opener = if cfg!(target_os = "macos") {
        ("open", vec![address])
    } else if cfg!(windows) {
        ("cmd", vec!["/C", "start", "", address])
    } else {
        ("xdg-open", vec![address])
    };
    let _ = std::process::Command::new(opener.0).args(opener.1).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
}

// percent-encoded for a URL part
pub fn encoded(text: &str) -> String {
    text.bytes().map(|byte| if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) { (byte as char).to_string() } else { format!("%{byte:02X}") }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_string).collect()
    }

    #[test]
    fn reads_the_command_line() {
        let read = options(words("postgresql://localhost/shop --port 6000 --no-open")).unwrap();
        assert_eq!(read.url.as_deref(), Some("postgresql://localhost/shop"));
        assert_eq!(read.port, Some(6000));
        assert!(!read.is_open);
        assert_eq!(read.bind, "127.0.0.1");
        assert_eq!(options(words("--bind 0.0.0.0")).unwrap().bind, "0.0.0.0");
        assert!(options(words("--bind")).is_err());
        assert!(options(words("--port")).is_err());
        assert!(options(words("--port x")).is_err());
        assert!(options(words("--nope")).is_err());
        assert!(options(words("a b")).is_err());
    }
}
