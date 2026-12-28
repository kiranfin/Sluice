//! Logging in and continuing uploads, against a made-up server and the Docker ones.

use std::sync::{Arc, Mutex};

use tokio::{
    io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader},
    net::TcpListener,
};

use super::*;
use crate::{test_server, wire::Wire as _};

/// A server that greets, refuses encryption and notes what it was sent.
async fn refusing_tls(heard: Arc<Mutex<Vec<String>>>) -> Target {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let (from, mut to) = stream.into_split();
            let mut lines = BufReader::new(from).lines();
            to.write_all(b"220 ready\r\n").await.unwrap();
            while let Ok(Some(line)) = lines.next_line().await {
                heard.lock().unwrap().push(line);
                to.write_all(b"502 no\r\n").await.unwrap();
            }
        }
    });
    Target {
        protocol: Protocol::Ftps,
        host: "127.0.0.1".into(),
        port,
        user: "somebody".into(),
        via: None,
    }
}

#[tokio::test]
async fn ftps_never_falls_back_to_ftp() {
    let heard = Arc::default();
    let target = refusing_tls(Arc::clone(&heard)).await;

    let identified = identify(&target, &Roots::default()).await;
    let security = Security::of(Protocol::Ftps, Identity::Certified).unwrap();
    let password = SecretString::from("made-up");
    let dialed = FtpDialer::new(target, security, password, Roots::default())
        .dial()
        .await;

    assert!(matches!(identified, Err(RemoteError::NoTls)));
    assert!(matches!(dialed, Err(RemoteError::NoTls)));
    assert_eq!(*heard.lock().unwrap(), ["AUTH TLS", "AUTH TLS"]);
    assert!(Security::of(Protocol::Ftps, Identity::Unprotected).is_err());
}

/// The test account on one of the Docker FTP servers, encrypted.
async fn docker(port: u16) -> FtpWire {
    let target = Target {
        protocol: Protocol::Ftps,
        host: test_server::HOST.into(),
        port,
        user: test_server::USER.into(),
        via: None,
    };
    let roots = Roots::default();
    let trusted = identify(&target, &roots).await.unwrap();
    let security = Security::of(Protocol::Ftps, trusted).unwrap();
    let password = SecretString::from(test_server::PASSWORD);
    let dialer = FtpDialer::new(target, security, password, roots);
    dialer.dial().await.unwrap()
}

/// Writes `part` at `offset` of the file.
async fn put(wire: &FtpWire, path: &RemotePath, offset: u64, part: &str) {
    let mut writer = wire.writer(path, offset).await.unwrap();
    writer.write_all(part.as_bytes()).await.unwrap();
    writer.shutdown().await.unwrap();
}

async fn content(wire: &FtpWire, path: &RemotePath, offset: u64) -> String {
    let mut text = String::new();
    let mut reader = wire.reader(path, offset).await.unwrap();
    reader.read_to_string(&mut text).await.unwrap();
    text
}

/// A new file of the test account that holds `hello `.
async fn begun(wire: &FtpWire) -> RemotePath {
    let name = format!("sluice-it-{}", sluice_core::unique_id());
    let path = wire.home().await.unwrap().join(&name).unwrap();
    put(wire, &path, 0, "hello ").await;
    path
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_partial_upload_is_continued_at_its_end() {
    let wire = docker(test_server::VSFTPD_PORT).await;
    let path = begun(&wire).await;

    put(&wire, &path, 6, "world").await;

    assert_eq!(content(&wire, &path, 0).await, "hello world");
    assert_eq!(content(&wire, &path, 6).await, "world");
    wire.remove_file(&path).await.unwrap();
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_refused_continuation_leaves_the_connection_usable() {
    // ProFTPD continues no upload unless told to; the upload then starts over.
    let wire = docker(test_server::PROFTPD_PORT).await;
    let path = begun(&wire).await;

    let refused = wire.writer(&path, 6).await;

    assert!(matches!(refused, Err(RemoteError::Protocol(_))));
    assert_eq!(content(&wire, &path, 0).await, "hello ");
    wire.remove_file(&path).await.unwrap();
}
