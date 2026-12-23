//! Risk test: list a folder and move a large file over SFTP, then verify it byte for byte.
//!
//! `cargo run --release -p sluice-remote --example spike_sftp -- <file> [<download>]`
//! Needs the Docker test servers.

#![allow(clippy::print_stdout)]

#[path = "../../../tests/servers/test_server.rs"]
mod test_server;

use std::error::Error;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use secrecy::SecretString;
use sha2::{Digest, Sha256};
use sluice_core::Protocol;
use sluice_remote::Target;
use sluice_remote::russh_sftp::client::SftpSession;
use sluice_remote::ssh::{Connection, Credential, probe_host_key};
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufReader, BufWriter};

const CHUNK: usize = 1024 * 1024;
const REMOTE: &str = "spike.bin";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let source = PathBuf::from(args.next().ok_or("usage: spike_sftp <file> [<download>]")?);
    let download = args
        .next()
        .map_or_else(|| source.with_extension("downloaded"), PathBuf::from);

    let host_key = probe_host_key(test_server::HOST, test_server::SSH_PORT, None).await?;
    let target = Target {
        protocol: Protocol::Sftp,
        host: test_server::HOST.into(),
        port: test_server::SSH_PORT,
        user: test_server::USER.into(),
    };
    let credential = Credential::Password(SecretString::from(test_server::PASSWORD.to_owned()));
    let connection = Connection::open(&target, &host_key, &credential).await?;
    let sftp = connection.sftp().await?;

    let started = Instant::now();
    let entries: Vec<_> = sftp.read_dir(".").await?.map(|e| e.file_name()).collect();
    println!(
        "listed {} entries in {:?}",
        entries.len(),
        started.elapsed()
    );

    let bytes = source.metadata()?.len();
    report("upload", bytes, upload(&sftp, &source).await?);
    report("download", bytes, download_to(&sftp, &download).await?);

    let same = digest(&source).await? == digest(&download).await?;
    println!("content identical: {same}");
    sftp.remove_file(REMOTE).await?;
    tokio::fs::remove_file(&download).await?;
    if same {
        Ok(())
    } else {
        Err("content differs".into())
    }
}

async fn upload(sftp: &SftpSession, source: &Path) -> Result<Duration, Box<dyn Error>> {
    let mut local = BufReader::with_capacity(CHUNK, File::open(source).await?);
    let started = Instant::now();
    let mut remote = sftp.create(REMOTE).await?;
    tokio::io::copy_buf(&mut local, &mut remote).await?;
    remote.shutdown().await?;
    Ok(started.elapsed())
}

async fn download_to(sftp: &SftpSession, target: &Path) -> Result<Duration, Box<dyn Error>> {
    let started = Instant::now();
    let mut remote = BufReader::with_capacity(CHUNK, sftp.open(REMOTE).await?);
    let mut local = BufWriter::with_capacity(CHUNK, File::create(target).await?);
    tokio::io::copy_buf(&mut remote, &mut local).await?;
    local.flush().await?;
    Ok(started.elapsed())
}

async fn digest(path: &Path) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut file = File::open(path).await?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; CHUNK];
    loop {
        let read = file.read(&mut buffer).await?;
        if read == 0 {
            return Ok(hasher.finalize().to_vec());
        }
        hasher.update(&buffer[..read]);
    }
}

fn report(what: &str, bytes: u64, took: Duration) {
    #[allow(clippy::cast_precision_loss)]
    let mib = bytes as f64 / 1_048_576.0;
    println!(
        "{what}: {mib:.0} MiB in {:.2} s = {:.0} MiB/s",
        took.as_secs_f64(),
        mib / took.as_secs_f64()
    );
}
