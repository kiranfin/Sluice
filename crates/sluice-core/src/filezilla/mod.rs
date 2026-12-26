//! Reads the server list of `FileZilla` (`sitemanager.xml`). The file is never changed.

mod remote_dir;
mod xml;

use std::path::PathBuf;

use base64::Engine as _;
use secrecy::SecretString;

use crate::{IgnoreRules, Login, Protocol, ServerIcon, ServerId, ServerProfile};

/// A server found in `FileZilla`.
#[derive(Debug)]
pub struct ImportedServer {
    /// What Sluice would save.
    pub profile: ServerProfile,
    /// The saved password, for the Credential Manager.
    pub password: Option<SecretString>,
    /// The password is protected by a `FileZilla` master password and stays behind.
    pub locked: bool,
}

/// Everything found in one file.
#[derive(Debug, Default)]
pub struct Import {
    /// Servers Sluice can take over.
    pub servers: Vec<ImportedServer>,
    /// Entries with a protocol Sluice does not speak, or without a host.
    pub skipped: usize,
}

/// Why the file could not be read.
#[derive(Debug, thiserror::Error)]
#[error("not a FileZilla server list: {0}")]
pub struct ImportError(String);

/// Finds all servers, also those inside folders.
///
/// # Errors
///
/// Fails if the text is not well formed XML.
pub fn parse_sitemanager(text: &str) -> Result<Import, ImportError> {
    let mut import = Import::default();
    for fields in xml::servers(text)? {
        match server(&fields) {
            Some(server) => import.servers.push(server),
            None => import.skipped += 1,
        }
    }
    Ok(import)
}

fn server(fields: &xml::Fields) -> Option<ImportedServer> {
    let protocol = match fields.get("Protocol") {
        "1" => Protocol::Sftp,
        // 0 means "TLS if the server offers it"; Sluice then insists on TLS.
        "" | "0" | "4" => Protocol::Ftps,
        "6" => Protocol::Ftp,
        // Among them 3, FTPS that is encrypted from the first byte, which Sluice cannot do.
        _ => return None,
    };
    let host = fields.get("Host").trim().to_owned();
    if host.is_empty() {
        return None;
    }
    let (password, locked) = password(fields);
    let name = [fields.get("Name"), &fields.text, &host]
        .into_iter()
        .map(str::trim)
        .find(|name| !name.is_empty())?
        .to_owned();
    let profile = ServerProfile {
        id: ServerId::new(),
        name,
        protocol,
        port: fields
            .get("Port")
            .parse()
            .unwrap_or(protocol.default_port()),
        user: fields.get("User").to_owned(),
        login: login(fields),
        local_dir: Some(fields.get("LocalDir"))
            .filter(|dir| !dir.is_empty())
            .map(PathBuf::from),
        remote_dir: remote_dir::decode(fields.get("RemoteDir")),
        ignore: IgnoreRules::default(),
        no_versions: false,
        jump: None,
        web_address: None,
        more_pairs: Vec::new(),
        bookmarks: Vec::new(),
        icon: ServerIcon::default(),
        color: 0,
        last_connected: None,
        group: None,
        host,
    };
    Some(ImportedServer {
        profile,
        password,
        locked,
    })
}

fn login(fields: &xml::Fields) -> Login {
    // FileZilla's logon types: 1 saved password, 5 key file, the others ask.
    match (fields.get("Logontype"), fields.get("Keyfile")) {
        ("" | "1", _) => Login::Password,
        ("5", path) if !path.is_empty() => Login::KeyFile {
            path: PathBuf::from(path),
        },
        _ => Login::Ask,
    }
}

/// The saved password and whether it is locked behind a master password.
fn password(fields: &xml::Fields) -> (Option<SecretString>, bool) {
    let stored = fields.get("Pass");
    if stored.is_empty() {
        return (None, false);
    }
    match fields.pass_encoding.as_str() {
        "base64" => {
            let decoded = base64::engine::general_purpose::STANDARD
                .decode(stored)
                .ok()
                .and_then(|bytes| String::from_utf8(bytes).ok());
            (decoded.map(SecretString::from), false)
        }
        "crypt" => (None, true),
        _ => (Some(SecretString::from(stored.to_owned())), false),
    }
}

#[cfg(test)]
mod tests;
