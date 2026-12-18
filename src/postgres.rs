// Connecting to Postgres: TLS by rustls (public CAs), the connection settings, the pool.

use std::future::Future;
use std::time::Duration;

use deadpool_postgres::{Manager, ManagerConfig, Pool, RecyclingMethod, Runtime};
use tokio_postgres::Socket;
use tokio_postgres::tls::{MakeTlsConnect, TlsConnect};
use tokio_postgres_rustls::MakeRustlsConnect;

use crate::constant::{
    POSTGRES_CONNECT_TIMEOUT_SEC, POSTGRES_KEEPALIVE_IDLE_SEC, POSTGRES_KEEPALIVE_INTERVAL_SEC, POSTGRES_KEEPALIVE_RETRIES, POSTGRES_POOL_WAIT_TIMEOUT_SEC, POSTGRES_UNANSWERED_TIMEOUT_SEC,
};

// URL `sslmode`: require (must), disable (never), unset (if offered). Encrypted always verifies cert and name against public CAs.
pub fn tls() -> Tls {
    let roots = rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let config = rustls::ClientConfig::builder_with_provider(std::sync::Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
        .expect("the built-in TLS versions are valid")
        .with_root_certificates(roots)
        .with_no_client_auth();
    Tls(MakeRustlsConnect::new(config))
}

// Per-host TLS, built before connecting. Unix socket (`postgres://%2Ftmp/shop`): no connector, never TLS
// (rustls refuses an empty name, which once broke every socket connection).
#[derive(Clone)]
pub struct Tls(MakeRustlsConnect);

pub enum Connector<C> {
    Named(C),
    Unnamed,
}

impl MakeTlsConnect<Socket> for Tls {
    type Stream = <MakeRustlsConnect as MakeTlsConnect<Socket>>::Stream;
    type TlsConnect = Connector<<MakeRustlsConnect as MakeTlsConnect<Socket>>::TlsConnect>;
    type Error = <MakeRustlsConnect as MakeTlsConnect<Socket>>::Error;

    fn make_tls_connect(&mut self, host: &str) -> Result<Self::TlsConnect, Self::Error> {
        if host.is_empty() {
            return Ok(Connector::Unnamed);
        }
        MakeTlsConnect::<Socket>::make_tls_connect(&mut self.0, host).map(Connector::Named)
    }
}

impl<C> TlsConnect<Socket> for Connector<C>
where
    C: TlsConnect<Socket>,
    C::Stream: Send + 'static,
    C::Future: Send + 'static,
{
    type Stream = C::Stream;
    type Error = Box<dyn std::error::Error + Send + Sync>;
    type Future = std::pin::Pin<Box<dyn Future<Output = Result<C::Stream, Self::Error>> + Send>>;

    fn connect(self, stream: Socket) -> Self::Future {
        match self {
            Connector::Named(connector) => {
                let connecting = connector.connect(stream);
                Box::pin(async move { connecting.await.map_err(Into::into) })
            }
            // only if server offers TLS with no host: never over a socket
            Connector::Unnamed => Box::pin(std::future::ready(Err("no host name to check the server's certificate against: name the host, or write sslmode=disable".into()))),
        }
    }
}

pub fn pool_create(postgres_url: &str, size_max: usize) -> Result<Pool, String> {
    let manager = Manager::from_config(config(postgres_url)?, tls(), ManagerConfig { recycling_method: RecyclingMethod::Fast });
    Pool::builder(manager)
        .max_size(size_max)
        // LIFO: the last-used connection stays warm (kept statements, server cache)
        .queue_mode(deadpool_postgres::QueueMode::Lifo)
        .wait_timeout(Some(Duration::from_secs(POSTGRES_POOL_WAIT_TIMEOUT_SEC)))
        .create_timeout(Some(Duration::from_secs(POSTGRES_CONNECT_TIMEOUT_SEC)))
        .runtime(Runtime::Tokio1)
        .build()
        .map_err(|error| format!("postgres pool cannot be created: {error}"))
}

// the pool's connections and the console's own: `config(...)?.connect(tls())`
pub fn config(postgres_url: &str) -> Result<tokio_postgres::Config, String> {
    let mut config: tokio_postgres::Config = postgres_url.parse().map_err(|error| format!("not a valid Postgres URL: {error}"))?;
    if config.get_ssl_mode() == tokio_postgres::config::SslMode::Require && config.get_hosts().iter().any(|host| !matches!(host, tokio_postgres::config::Host::Tcp(_))) {
        return Err("a unix socket with sslmode=require, which Postgres never encrypts: write sslmode=disable, or leave it out".to_string());
    }
    if config.get_application_name().is_none() {
        config.application_name("pgquark");
    }
    config.connect_timeout(Duration::from_secs(POSTGRES_CONNECT_TIMEOUT_SEC));
    // detect connections the network dropped
    config.keepalives(true);
    config.keepalives_idle(Duration::from_secs(POSTGRES_KEEPALIVE_IDLE_SEC));
    config.keepalives_interval(Duration::from_secs(POSTGRES_KEEPALIVE_INTERVAL_SEC));
    config.keepalives_retries(POSTGRES_KEEPALIVE_RETRIES);
    config.tcp_user_timeout(Duration::from_secs(POSTGRES_UNANSWERED_TIMEOUT_SEC));
    Ok(config)
}

// A transaction's client: ROLLBACK when dropped, so a cancelled request never leaves a connection inside a transaction.
// The ROLLBACK's answer is not awaited: no trip of its own (tokio-postgres sends a statement when first polled).
pub struct RollbackOnDrop<'a>(pub &'a tokio_postgres::Client);

impl Drop for RollbackOnDrop<'_> {
    fn drop(&mut self) {
        use futures_util::FutureExt;
        let _ = self.0.batch_execute("ROLLBACK").now_or_never();
    }
}
