//! Risk test: upload and download over explicit FTPS to servers that insist on TLS session
//! reuse for data connections (vsftpd with `require_ssl_reuse=YES`, `ProFTPD` by default).
//!
//! `cargo run -p sluice-remote --example spike_ftps`
//! Needs the Docker test servers.
//!
//! Finding: only TLS 1.2 works everywhere. With TLS 1.3 rustls uses each ticket once and
//! uploads bring no new one, so `ProFTPD` rejects a later data connection. Sluice therefore
//! has to limit FTPS to TLS 1.2 (milestone 5).

#![allow(clippy::print_stdout)]

#[path = "../../../tests/servers/test_server.rs"]
mod test_server;

use std::error::Error;
use std::path::Path;
use std::sync::Arc;

use rustls::client::Resumption;
use rustls::pki_types::CertificateDer;
use rustls::pki_types::pem::PemObject;
use rustls::version::{TLS12, TLS13};
use rustls::{ClientConfig, RootCertStore, SupportedProtocolVersion};
use suppaftp::tokio::{AsyncRustlsConnector, AsyncRustlsFtpStream};
use suppaftp::types::FileType;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_rustls::TlsConnector;

const CERTIFICATE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/servers/generated/server.pem"
);
const SERVERS: [(&str, u16); 2] = [("vsftpd", 2121), ("ProFTPD", 2122)];
/// One way of configuring TLS, and whether it has to work against every server.
struct Case {
    label: &'static str,
    versions: &'static [&'static SupportedProtocolVersion],
    resume: bool,
    expected: Option<bool>,
}

const CASES: [Case; 4] = [
    Case {
        label: "TLS 1.2",
        versions: &[&TLS12],
        resume: true,
        expected: Some(true),
    },
    Case {
        label: "TLS 1.3",
        versions: &[&TLS13],
        resume: true,
        expected: None,
    },
    Case {
        label: "1.3 or 1.2",
        versions: &[&TLS13, &TLS12],
        resume: true,
        expected: None,
    },
    // Control: proves that the servers really insist on reuse.
    Case {
        label: "no reuse",
        versions: &[&TLS12],
        resume: false,
        expected: Some(false),
    },
];

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let mut roots = RootCertStore::empty();
    roots.add(CertificateDer::from_pem_file(Path::new(CERTIFICATE))?)?;

    let mut surprises = 0;
    for (server, port) in SERVERS {
        for case in CASES {
            let mut config = ClientConfig::builder_with_provider(Arc::clone(&provider))
                .with_protocol_versions(case.versions)?
                .with_root_certificates(roots.clone())
                .with_no_client_auth();
            if !case.resume {
                config.resumption = Resumption::disabled();
            }
            let result = round_trip(port, Arc::new(config)).await;
            if case
                .expected
                .is_some_and(|expected| expected != result.is_ok())
            {
                surprises += 1;
            }
            match result {
                Ok(()) => println!("{server}, {}: works", case.label),
                Err(error) => println!("{server}, {}: fails ({error})", case.label),
            }
        }
    }
    if surprises == 0 {
        Ok(())
    } else {
        Err(format!("{surprises} results differ from the expectation").into())
    }
}

/// Adds the name of the failed step to an error.
trait Step<T> {
    fn step(self, name: &str) -> Result<T, String>;
}

impl<T, E: std::fmt::Display> Step<T> for Result<T, E> {
    fn step(self, name: &str) -> Result<T, String> {
        self.map_err(|error| format!("{name}: {error}"))
    }
}

/// Several transfers in a row, because every data connection has to resume again.
async fn round_trip(port: u16, config: Arc<ClientConfig>) -> Result<(), String> {
    let connector = AsyncRustlsConnector::from(TlsConnector::from(config));
    let mut ftp = AsyncRustlsFtpStream::connect((test_server::HOST, port))
        .await
        .step("connect")?
        .into_secure(connector, test_server::HOST)
        .await
        .step("AUTH TLS")?;
    ftp.login(test_server::USER, test_server::PASSWORD)
        .await
        .step("login")?;
    ftp.transfer_type(FileType::Binary).await.step("TYPE I")?;

    let payload: Vec<u8> = (0..=u8::MAX).cycle().take(3 * 1024 * 1024).collect();
    for number in 0..3 {
        let name = format!("spike-{number}.bin");
        let mut upload = ftp.put_with_stream(&name).await.step("STOR")?;
        upload.write_all(&payload).await.step("upload data")?;
        upload.finish().await.step("upload end")?;

        let mut download = ftp.retr_as_stream(&name).await.step("RETR")?;
        let mut received = Vec::new();
        download
            .read_to_end(&mut received)
            .await
            .step("download data")?;
        download.finish().await.step("download end")?;
        if received != payload {
            return Err(format!(
                "{name}: {} bytes came back, content differs",
                received.len()
            ));
        }
        ftp.rm(&name).await.step("DELE")?;
    }
    match ftp.mlsd(None).await {
        Ok(listing) => println!("  MLSD works, {} entries", listing.len()),
        Err(error) => {
            let lines = ftp.list(None).await.step("LIST")?.len();
            println!("  MLSD not available ({error}), LIST works, {lines} lines");
        }
    }
    ftp.quit().await.step("QUIT")?;
    Ok(())
}
