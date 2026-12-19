// Encrypted connections as psql makes them. The URL's (or key=value string's) sslmode, sslrootcert, sslcert and sslkey are taken out
// before tokio-postgres reads the rest, since it knows only disable, prefer and require and none of the files:
//   disable                    never encrypted
//   allow, prefer (the default) encrypted when the server offers it, the certificate not checked
//   require                    always encrypted, the certificate not checked (checked as verify-ca when sslrootcert is given)
//   verify-ca                  always encrypted, the certificate signed by a trusted CA
//   verify-full                as verify-ca, and issued for the host name in the URL
// Trusted CAs: the sslrootcert file; else ~/.postgresql/root.crt when it is there; else the system's and the public ones (sslrootcert=system: these).
// sslcert and sslkey (PEM files) are the client certificate, for servers that ask for one.

use std::sync::Arc;

use rustls::client::WebPkiServerVerifier;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::CryptoProvider;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName, UnixTime};
use rustls::{CertificateError, ClientConfig, DigitallySignedStruct, RootCertStore, SignatureScheme};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Disable,
    Allow,
    Prefer,
    Require,
    VerifyCa,
    VerifyFull,
}

impl Mode {
    fn parse(value: &str) -> Result<Mode, String> {
        Ok(match value {
            "disable" => Mode::Disable,
            "allow" => Mode::Allow,
            "prefer" => Mode::Prefer,
            "require" => Mode::Require,
            "verify-ca" => Mode::VerifyCa,
            "verify-full" => Mode::VerifyFull,
            _ => return Err(format!("sslmode={value} is not one of disable, allow, prefer, require, verify-ca, verify-full")),
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Mode::Disable => "disable",
            Mode::Allow => "allow",
            Mode::Prefer => "prefer",
            Mode::Require => "require",
            Mode::VerifyCa => "verify-ca",
            Mode::VerifyFull => "verify-full",
        }
    }

    // what tokio-postgres is told: whether to encrypt; the checking is ours
    fn driver(self) -> &'static str {
        match self {
            Mode::Disable => "disable",
            Mode::Allow | Mode::Prefer => "prefer",
            Mode::Require | Mode::VerifyCa | Mode::VerifyFull => "require",
        }
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct Settings {
    pub mode: Option<Mode>,
    pub root: Option<String>,
    pub cert: Option<String>,
    pub key: Option<String>,
}

impl Settings {
    // psql's rule: a root file given with require checks the chain
    pub fn checked(&self) -> Mode {
        match self.mode {
            Some(Mode::Require) if self.root.is_some() => Mode::VerifyCa,
            Some(mode) => mode,
            None => Mode::Prefer,
        }
    }

    fn take(&mut self, key: &str, value: &str) -> Result<bool, String> {
        match key {
            "sslmode" => self.mode = Some(Mode::parse(value)?),
            "sslrootcert" => self.root = Some(value.to_string()),
            "sslcert" => self.cert = Some(value.to_string()),
            "sslkey" => self.key = Some(value.to_string()),
            _ => return Ok(false),
        }
        Ok(true)
    }
}

// The URL without the TLS keys (sslmode kept, as tokio-postgres reads it), and those keys.
pub fn split(url: &str) -> Result<(String, Settings), String> {
    let mut settings = Settings::default();
    let mut kept: Vec<String> = Vec::new();
    if url.contains("://") {
        let Some((base, query)) = url.split_once('?') else { return Ok((url.to_string(), settings)) };
        for pair in query.split('&').filter(|pair| !pair.is_empty()) {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            if !settings.take(&decoded(key), &decoded(value))? {
                kept.push(pair.to_string());
            }
        }
        if let Some(mode) = settings.mode {
            kept.push(format!("sslmode={}", mode.driver()));
        }
        let query = if kept.is_empty() { String::new() } else { format!("?{}", kept.join("&")) };
        return Ok((format!("{base}{query}"), settings));
    }
    for word in words(url) {
        let (key, value) = word.split_once('=').unwrap_or((&word, ""));
        if !settings.take(key.trim(), &unquoted(value.trim()))? {
            kept.push(word.clone());
        }
    }
    if let Some(mode) = settings.mode {
        kept.push(format!("sslmode={}", mode.driver()));
    }
    Ok((kept.join(" "), settings))
}

// key=value words; a value in single quotes may hold spaces
fn words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut word = String::new();
    let (mut quoted, mut escaped) = (false, false);
    for ch in text.chars() {
        if escaped {
            word.push(ch);
            escaped = false;
        } else if ch == '\\' {
            word.push(ch);
            escaped = true;
        } else if ch == '\'' {
            word.push(ch);
            quoted = !quoted;
        } else if ch.is_whitespace() && !quoted {
            if !word.is_empty() {
                out.push(std::mem::take(&mut word));
            }
        } else {
            word.push(ch);
        }
    }
    if !word.is_empty() {
        out.push(word);
    }
    out
}

fn unquoted(value: &str) -> String {
    let inner = value.strip_prefix('\'').and_then(|rest| rest.strip_suffix('\'')).unwrap_or(value);
    inner.replace("\\'", "'").replace("\\\\", "\\")
}

fn decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match (bytes[index], bytes.get(index + 1..index + 3).and_then(|hex| u8::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok())) {
            (b'%', Some(byte)) => {
                out.push(byte);
                index += 3;
            }
            (byte, _) => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn client_config(settings: &Settings) -> Result<ClientConfig, String> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let mode = settings.checked();
    let inner = match mode {
        Mode::VerifyCa | Mode::VerifyFull => Some(
            WebPkiServerVerifier::builder_with_provider(Arc::new(roots(settings.root.as_deref())?), provider.clone())
                .build()
                .map_err(|error| format!("the trusted certificates cannot be used: {error}"))?,
        ),
        _ => None,
    };
    let verifier = Arc::new(Verifier { inner, check_name: mode == Mode::VerifyFull, provider: provider.clone() });
    let builder = ClientConfig::builder_with_provider(provider).with_safe_default_protocol_versions().map_err(|error| error.to_string())?.dangerous().with_custom_certificate_verifier(verifier);
    match (&settings.cert, &settings.key) {
        (None, None) => Ok(builder.with_no_client_auth()),
        (Some(cert), Some(key)) => {
            let key = PrivateKeyDer::from_pem_file(key).map_err(|error| format!("sslkey {key} cannot be read: {error} (a PEM file, not encrypted)"))?;
            builder.with_client_auth_cert(certificates(cert, "sslcert")?, key).map_err(|error| format!("sslcert and sslkey do not make a client certificate: {error}"))
        }
        _ => Err("sslcert and sslkey go together: give both".to_string()),
    }
}

fn certificates(path: &str, key: &str) -> Result<Vec<CertificateDer<'static>>, String> {
    let read = CertificateDer::pem_file_iter(path).map_err(|error| format!("{key} {path} cannot be read: {error}"))?;
    let certificates = read.collect::<Result<Vec<_>, _>>().map_err(|error| format!("{key} {path} is not a PEM certificate file: {error}"))?;
    if certificates.is_empty() {
        return Err(format!("{key} {path} holds no certificate"));
    }
    Ok(certificates)
}

fn roots(root: Option<&str>) -> Result<RootCertStore, String> {
    let mut store = RootCertStore::empty();
    let default_file = std::env::var_os("HOME").map(|home| std::path::Path::new(&home).join(".postgresql/root.crt")).filter(|path| path.is_file());
    let file = match root {
        Some("system") => None,
        Some(path) => Some(path.to_string()),
        None => default_file.map(|path| path.to_string_lossy().into_owned()),
    };
    match file {
        Some(path) => {
            for certificate in certificates(&path, "sslrootcert")? {
                store.add(certificate).map_err(|error| format!("sslrootcert {path}: {error}"))?;
            }
        }
        None => {
            store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
            store.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
        }
    }
    Ok(store)
}

// Checks as the mode says: nothing (the handshake's signatures still are), the chain, or the chain and the name.
#[derive(Debug)]
struct Verifier {
    inner: Option<Arc<WebPkiServerVerifier>>,
    check_name: bool,
    provider: Arc<CryptoProvider>,
}

impl ServerCertVerifier for Verifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let Some(inner) = &self.inner else { return Ok(ServerCertVerified::assertion()) };
        match inner.verify_server_cert(end_entity, intermediates, server_name, ocsp, now) {
            Err(rustls::Error::InvalidCertificate(CertificateError::NotValidForName | CertificateError::NotValidForNameContext { .. })) if !self.check_name => Ok(ServerCertVerified::assertion()),
            other => other,
        }
    }

    fn verify_tls12_signature(&self, message: &[u8], cert: &CertificateDer<'_>, signature: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(message, cert, signature, &self.provider.signature_verification_algorithms)
    }

    fn verify_tls13_signature(&self, message: &[u8], cert: &CertificateDer<'_>, signature: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(message, cert, signature, &self.provider.signature_verification_algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider.signature_verification_algorithms.supported_schemes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_keys_taken_out() {
        let (url, settings) = split("postgresql://u@db.example.com/shop?sslmode=verify-full&sslrootcert=%2Ftmp%2Fca.pem&application_name=x").unwrap();
        assert_eq!(url, "postgresql://u@db.example.com/shop?application_name=x&sslmode=require");
        assert_eq!(settings.mode, Some(Mode::VerifyFull));
        assert_eq!(settings.root.as_deref(), Some("/tmp/ca.pem"));
        let (url, settings) = split("postgres://h/db").unwrap();
        assert_eq!((url.as_str(), settings), ("postgres://h/db", Settings::default()));
        let (url, settings) = split("postgres://h/db?sslmode=allow").unwrap();
        assert_eq!((url.as_str(), settings.checked()), ("postgres://h/db?sslmode=prefer", Mode::Allow));
        assert!(split("postgres://h/db?sslmode=strict").is_err());
    }

    #[test]
    fn key_value_keys_taken_out() {
        let (dsn, settings) = split("host=h dbname='my db' sslmode=verify-ca sslrootcert='/a b/ca.pem'").unwrap();
        assert_eq!(dsn, "host=h dbname='my db' sslmode=require");
        assert_eq!(settings.root.as_deref(), Some("/a b/ca.pem"));
        assert_eq!(settings.checked(), Mode::VerifyCa);
    }

    #[test]
    fn require_with_a_root_checks_the_chain() {
        let settings = Settings { mode: Some(Mode::Require), root: Some("ca.pem".into()), ..Settings::default() };
        assert_eq!(settings.checked(), Mode::VerifyCa);
        assert_eq!(Settings::default().checked(), Mode::Prefer);
    }

    #[test]
    fn client_configs() {
        assert!(client_config(&Settings::default()).is_ok());
        assert!(client_config(&Settings { mode: Some(Mode::VerifyFull), root: Some("system".into()), ..Settings::default() }).is_ok());
        let missing = client_config(&Settings { mode: Some(Mode::VerifyCa), root: Some("/no/such/ca.pem".into()), ..Settings::default() }).unwrap_err();
        assert!(missing.contains("sslrootcert /no/such/ca.pem"), "{missing}");
        assert!(client_config(&Settings { cert: Some("c.pem".into()), ..Settings::default() }).unwrap_err().contains("go together"));
    }
}
