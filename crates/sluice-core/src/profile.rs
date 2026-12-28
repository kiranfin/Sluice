//! A saved server.

use std::{
    path::PathBuf,
    sync::atomic::{AtomicU32, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

use crate::{
    AgentKey, Bookmark, CommandId, FolderPair, IgnoreRules, Links, ServerCommand, ServerIcon,
};

/// How files travel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    /// Over SSH.
    #[default]
    Sftp,
    /// FTP with TLS.
    Ftps,
    /// Plain FTP, unencrypted.
    Ftp,
}

impl Protocol {
    /// The port the protocol normally uses.
    #[must_use]
    pub const fn default_port(self) -> u16 {
        match self {
            Self::Sftp => 22,
            Self::Ftps | Self::Ftp => 21,
        }
    }
}

/// How Sluice proves who the user is. The secret itself is never part of a profile.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "method")]
pub enum Login {
    /// A password kept in the Windows Credential Manager.
    #[default]
    Password,
    /// A private key file that stays where it is.
    KeyFile {
        /// Path of the key.
        path: PathBuf,
    },
    /// A key that an SSH agent holds.
    Agent {
        /// The only key to try; the agent's keys in turn without one.
        #[serde(default)]
        key: Option<AgentKey>,
    },
    /// Ask for the password every time.
    Ask,
}

/// A text that has not been handed out before, for ids and temporary file names.
#[must_use]
pub fn unique_id() -> String {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    // The clock alone does not tell two programs that start together apart.
    let program = std::process::id();
    format!("{nanos:x}-{program:x}-{count:x}")
}

/// Names a saved server, also in the Credential Manager.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ServerId(pub String);

impl ServerId {
    /// An id no other server has had.
    #[must_use]
    pub fn new() -> Self {
        Self(unique_id())
    }
}

impl Default for ServerId {
    fn default() -> Self {
        Self::new()
    }
}

/// A saved server with the folder pair it links.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerProfile {
    /// Stable identity.
    pub id: ServerId,
    /// What the user calls it.
    pub name: String,
    /// The heading it stands below in the lists.
    #[serde(default)]
    pub group: Option<String>,
    /// Whether others see what goes wrong there, so that Sluice asks before it changes
    /// something on it.
    #[serde(default)]
    pub production: bool,
    /// How files travel.
    #[serde(default)]
    pub protocol: Protocol,
    /// Host name or IP address.
    pub host: String,
    /// TCP port.
    pub port: u16,
    /// Login name.
    pub user: String,
    /// How to log in.
    #[serde(default)]
    pub login: Login,
    /// The saved server this one is reached through. It never connects directly then.
    #[serde(default)]
    pub jump: Option<ServerId>,
    /// Folder of this PC that opens with the server.
    #[serde(default)]
    pub local_dir: Option<PathBuf>,
    /// Folder of the server that opens first.
    #[serde(default)]
    pub remote_dir: Option<String>,
    /// Where `remote_dir` is reached in a browser.
    #[serde(default)]
    pub web_address: Option<String>,
    /// What one click runs on the server. SFTP only; kept when the protocol changes.
    #[serde(default)]
    pub commands: Vec<ServerCommand>,
    /// The one of the commands that follows an upload, if one is chosen.
    #[serde(default)]
    pub after_upload: Option<CommandId>,
    /// Further folders that belong together.
    #[serde(default)]
    pub more_pairs: Vec<FolderPair>,
    /// Folders to come back to.
    #[serde(default)]
    pub bookmarks: Vec<Bookmark>,
    /// Names that are neither compared nor uploaded with a folder.
    #[serde(default)]
    pub ignore: IgnoreRules,
    /// Whether a file that is saved in a linked folder of this PC goes up by itself.
    #[serde(default)]
    pub upload_on_save: bool,
    /// Whether no earlier versions of its files are kept on this PC, for servers with
    /// secrets.
    #[serde(default)]
    pub no_versions: bool,
    /// The picture in the lists.
    #[serde(default)]
    pub icon: ServerIcon,
    /// Number of the color of that picture.
    #[serde(default)]
    pub color: u8,
    /// Last successful login in seconds since 1970.
    #[serde(default)]
    pub last_connected: Option<i64>,
}

impl ServerProfile {
    /// `user@host`, with the port only where it is unusual.
    #[must_use]
    pub fn address(&self) -> String {
        let user = if self.user.is_empty() {
            String::new()
        } else {
            format!("{}@", self.user)
        };
        if self.port == self.protocol.default_port() {
            format!("{user}{}", self.host)
        } else {
            format!("{user}{}:{}", self.host, self.port)
        }
    }

    /// Whether saved files go up by themselves right now: the user wants it, there are
    /// folders that belong together and it is no live server.
    #[must_use]
    pub fn uploads_on_save(&self) -> bool {
        self.upload_on_save && !self.production && !Links::of(self).is_empty()
    }

    /// Whether both lead to the same account, whatever they are called.
    #[must_use]
    pub fn same_account(&self, other: &Self) -> bool {
        self.protocol == other.protocol
            && self.host.eq_ignore_ascii_case(&other.host)
            && self.port == other.port
            && self.user == other.user
            // The same address by another way may be another machine.
            && self.jump == other.jump
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn ids_of_two_running_programs_differ_even_at_the_same_moment() {
        let program = format!("-{:x}-", std::process::id());
        assert!(unique_id().contains(&program));
    }

    pub(crate) fn profile(host: &str) -> ServerProfile {
        ServerProfile {
            id: ServerId::new(),
            name: "web".into(),
            group: None,
            production: false,
            protocol: Protocol::Sftp,
            host: host.into(),
            port: 22,
            user: "deploy".into(),
            login: Login::Password,
            jump: None,
            local_dir: None,
            remote_dir: None,
            web_address: None,
            commands: Vec::new(),
            after_upload: None,
            more_pairs: Vec::new(),
            bookmarks: Vec::new(),
            ignore: IgnoreRules::default(),
            upload_on_save: false,
            no_versions: false,
            icon: ServerIcon::default(),
            color: 0,
            last_connected: None,
        }
    }

    #[test]
    fn ids_never_repeat() {
        assert_ne!(ServerId::new(), ServerId::new());
    }

    #[test]
    fn the_address_names_only_unusual_ports() {
        let mut server = profile("example.net");
        assert_eq!(server.address(), "deploy@example.net");
        server.port = 2222;
        assert_eq!(server.address(), "deploy@example.net:2222");
        server.user.clear();
        assert_eq!(server.address(), "example.net:2222");
    }

    #[test]
    fn a_server_saved_before_live_servers_loads_unchanged() {
        let server = profile("example.net");
        let mut saved = serde_json::to_value(&server).unwrap();
        let fields = saved.as_object_mut().unwrap();
        fields.remove("production");
        fields.remove("commands");
        fields.remove("after_upload");
        fields.remove("upload_on_save");
        let loaded: ServerProfile = serde_json::from_value(saved).unwrap();
        assert_eq!(loaded, server);
    }

    #[test]
    fn a_server_saved_without_an_icon_gets_the_usual_one() {
        let mut saved = serde_json::to_value(profile("example.net")).unwrap();
        saved.as_object_mut().unwrap().remove("icon");
        let loaded: ServerProfile = serde_json::from_value(saved).unwrap();
        assert_eq!(loaded.icon, ServerIcon::Server);
    }

    #[test]
    fn logins_are_saved_by_their_method() {
        let saved = |json: &str| serde_json::from_str::<Login>(json).unwrap();
        assert_eq!(saved(r#"{"method":"password"}"#), Login::Password);
        assert_eq!(saved(r#"{"method":"agent"}"#), Login::Agent { key: None });
        let key = AgentKey {
            fingerprint: "SHA256:made-up".into(),
            comment: "laptop".into(),
        };
        let fixed = Login::Agent { key: Some(key) };
        let text = serde_json::to_string(&fixed).unwrap();
        assert_eq!(saved(&text), fixed);
    }

    #[test]
    fn the_same_account_ignores_name_and_host_case() {
        let a = profile("Example.net");
        let mut b = profile("example.net");
        b.name = "other".into();
        assert!(a.same_account(&b));
        b.user = "root".into();
        assert!(!a.same_account(&b));
    }

    #[test]
    fn saved_files_go_up_only_with_linked_folders_and_never_to_a_live_server() {
        let mut server = profile("example.net");
        server.upload_on_save = true;
        assert!(!server.uploads_on_save(), "nothing is linked");
        server.local_dir = Some(r"C:\site".into());
        server.remote_dir = Some("/var/www".into());
        assert!(server.uploads_on_save());
        server.production = true;
        assert!(!server.uploads_on_save());
        server.production = false;
        server.upload_on_save = false;
        assert!(!server.uploads_on_save());
    }

    #[test]
    fn another_way_is_another_account() {
        let direct = profile("localhost");
        let mut behind = direct.clone();
        behind.jump = Some(ServerId::new());
        assert!(!direct.same_account(&behind));
    }

    #[test]
    fn a_server_saved_without_a_jump_host_connects_directly() {
        let mut saved = serde_json::to_value(profile("example.net")).unwrap();
        saved.as_object_mut().unwrap().remove("jump");
        let loaded: ServerProfile = serde_json::from_value(saved).unwrap();
        assert_eq!(loaded.jump, None);
    }
}
