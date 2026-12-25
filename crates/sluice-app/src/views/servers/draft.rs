//! What is typed into the server form, and the profile it becomes.

use std::path::PathBuf;

use sluice_core::{
    Bookmark, FolderPair, IgnoreRules, Login, Protocol, RemotePath, ServerIcon, ServerId,
    ServerProfile, is_web_address,
};

use crate::strings;

/// How the form says to log in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum LoginChoice {
    #[default]
    Password,
    KeyFile,
}

/// The raw content of the form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Draft {
    pub(super) name: String,
    /// The heading in the lists, empty for none.
    pub(super) group: String,
    pub(super) icon: ServerIcon,
    /// `None` until one is chosen for a new server, which then gets the next in line.
    pub(super) color: Option<u8>,
    pub(super) protocol: Protocol,
    pub(super) host: String,
    pub(super) port: String,
    pub(super) user: String,
    pub(super) login: LoginChoice,
    pub(super) ask: bool,
    pub(super) key: Option<PathBuf>,
    pub(super) local_dir: Option<PathBuf>,
    pub(super) remote_dir: String,
    /// Where `remote_dir` is reached in a browser.
    pub(super) web_address: String,
    /// The further pairs that are left, as named.
    pub(super) more_pairs: Vec<FolderPair>,
    /// The bookmarks that are left.
    pub(super) bookmarks: Vec<Bookmark>,
    pub(super) ignore: String,
    /// Whether earlier versions of replaced files are kept.
    pub(super) versions: bool,
}

/// The empty form for a new server.
impl Default for Draft {
    fn default() -> Self {
        Self {
            name: String::new(),
            group: String::new(),
            icon: ServerIcon::default(),
            color: None,
            protocol: Protocol::Sftp,
            host: String::new(),
            port: String::new(),
            user: String::new(),
            login: LoginChoice::default(),
            ask: false,
            key: None,
            local_dir: None,
            remote_dir: String::new(),
            web_address: String::new(),
            more_pairs: Vec::new(),
            bookmarks: Vec::new(),
            ignore: IgnoreRules::default().to_text(),
            versions: true,
        }
    }
}

impl Draft {
    /// The content of the form for a saved server.
    pub(super) fn of(server: &ServerProfile) -> Self {
        let (login, key) = match &server.login {
            // Only SFTP knows key files; an imported FTP server may still name one.
            Login::KeyFile { path } if server.protocol == Protocol::Sftp => {
                (LoginChoice::KeyFile, Some(path.clone()))
            }
            Login::KeyFile { .. } | Login::Password | Login::Ask => (LoginChoice::Password, None),
        };
        Self {
            name: server.name.clone(),
            group: server.group.clone().unwrap_or_default(),
            icon: server.icon,
            color: Some(server.color),
            protocol: server.protocol,
            host: server.host.clone(),
            port: server.port.to_string(),
            user: server.user.clone(),
            login,
            ask: server.login == Login::Ask,
            key,
            local_dir: server.local_dir.clone(),
            remote_dir: server.remote_dir.clone().unwrap_or_default(),
            web_address: server.web_address.clone().unwrap_or_default(),
            more_pairs: server.more_pairs.clone(),
            bookmarks: server.bookmarks.clone(),
            ignore: server.ignore.to_text(),
            versions: !server.no_versions,
        }
    }

    fn login(&self) -> Result<Login, &'static str> {
        Ok(match (self.login, &self.key) {
            (LoginChoice::KeyFile, Some(path)) => Login::KeyFile { path: path.clone() },
            (LoginChoice::KeyFile, None) => return Err(strings::NEED_KEY),
            (LoginChoice::Password, _) if self.ask => Login::Ask,
            (LoginChoice::Password, _) => Login::Password,
        })
    }

    /// The further pairs, each with a name and a usable web address.
    fn named_pairs(&self) -> Result<Vec<FolderPair>, &'static str> {
        let named = |pair: &FolderPair| {
            let folder = RemotePath::parse(&pair.remote);
            let name = match pair.name.trim() {
                "" => folder.name(),
                name => name,
            };
            Ok(FolderPair {
                name: name.to_owned(),
                web_address: web_address(pair.web_address.as_deref().unwrap_or_default())?,
                ..pair.clone()
            })
        };
        self.more_pairs.iter().map(named).collect()
    }

    /// Changes the protocol and what depends on it. Returns the port to show instead, if
    /// the field held the usual one.
    pub(super) fn switch(&mut self, protocol: Protocol) -> Option<String> {
        let usual = self.port.trim() == self.protocol.default_port().to_string();
        self.protocol = protocol;
        if protocol != Protocol::Sftp {
            self.login = LoginChoice::Password;
        }
        usual.then(|| protocol.default_port().to_string())
    }

    /// The profile to save, replacing `old` if given, or why the form is not complete.
    /// `next_color` is for a new server without a chosen one.
    pub(super) fn profile(
        &self,
        old: Option<&ServerProfile>,
        next_color: u8,
    ) -> Result<ServerProfile, &'static str> {
        let protocol = self.protocol;
        let host = self.host.trim();
        if host.is_empty() {
            return Err(strings::NEED_HOST);
        }
        let port = match self.port.trim() {
            "" => protocol.default_port(),
            text => text
                .parse()
                .ok()
                .filter(|port| *port > 0)
                .ok_or(strings::NEED_PORT)?,
        };
        let user = self.user.trim();
        if user.is_empty() {
            return Err(strings::NEED_USER);
        }
        let name = match self.name.trim() {
            "" => host,
            name => name,
        };
        let remote_dir = self.remote_dir.trim();
        let group = self.group.trim();
        Ok(ServerProfile {
            id: old.map_or_else(ServerId::new, |server| server.id.clone()),
            name: name.to_owned(),
            group: (!group.is_empty()).then(|| group.to_owned()),
            protocol,
            host: host.to_owned(),
            port,
            user: user.to_owned(),
            login: self.login()?,
            local_dir: self.local_dir.clone(),
            remote_dir: (!remote_dir.is_empty()).then(|| remote_dir.to_owned()),
            web_address: web_address(&self.web_address)?,
            more_pairs: self.named_pairs()?,
            bookmarks: self.bookmarks.clone(),
            ignore: IgnoreRules::parse(&self.ignore),
            no_versions: !self.versions,
            icon: self.icon,
            color: self.color.unwrap_or(next_color),
            last_connected: old.and_then(|server| server.last_connected),
        })
    }
}

/// What is typed as a web address: nothing, or one that can be used.
fn web_address(typed: &str) -> Result<Option<String>, &'static str> {
    match typed.trim() {
        "" => Ok(None),
        address if is_web_address(address) => Ok(Some(address.to_owned())),
        _ => Err(strings::BAD_WEB_ADDRESS),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled() -> Draft {
        Draft {
            host: " web.example.net ".into(),
            user: "deploy".into(),
            ..Draft::default()
        }
    }

    #[test]
    fn a_missing_name_and_port_get_defaults() {
        let profile = filled().profile(None, 2).unwrap();
        assert_eq!(profile.name, "web.example.net");
        assert_eq!(profile.port, 22);
        assert_eq!(profile.color, 2);
        assert_eq!(profile.login, Login::Password);
        assert_eq!(profile.remote_dir, None);
    }

    #[test]
    fn says_what_is_missing() {
        let without = |change: fn(&mut Draft)| {
            let mut draft = filled();
            change(&mut draft);
            draft.profile(None, 0).err()
        };
        assert_eq!(without(|d| d.host.clear()), Some(strings::NEED_HOST));
        assert_eq!(without(|d| d.user.clear()), Some(strings::NEED_USER));
        assert_eq!(without(|d| d.port = "0".into()), Some(strings::NEED_PORT));
        assert_eq!(
            without(|d| d.port = "70000".into()),
            Some(strings::NEED_PORT)
        );
        let key = without(|d| d.login = LoginChoice::KeyFile);
        assert_eq!(key, Some(strings::NEED_KEY));
    }

    #[test]
    fn another_protocol_brings_its_port_and_drops_the_key_file() {
        let mut draft = filled();
        draft.login = LoginChoice::KeyFile;
        draft.port = "22".into();

        assert_eq!(draft.switch(Protocol::Ftps), Some("21".into()));
        assert_eq!(draft.login, LoginChoice::Password);

        draft.port = "2121".into();
        assert_eq!(draft.switch(Protocol::Ftp), None, "an unusual port stays");
        draft.port.clear();
        assert_eq!(draft.profile(None, 0).unwrap().port, 21);
    }

    #[test]
    fn editing_keeps_identity_look_and_history() {
        let mut saved = filled().profile(None, 3).unwrap();
        saved.last_connected = Some(5);
        let mut draft = Draft::of(&saved);
        draft.ask = true;

        let changed = draft.profile(Some(&saved), 0).unwrap();

        assert_eq!(changed.id, saved.id);
        assert_eq!((changed.color, changed.last_connected), (3, Some(5)));
        assert_eq!(changed.login, Login::Ask);
    }

    #[test]
    fn web_addresses_are_checked_and_pairs_stay_named() {
        let mut draft = filled();
        draft.web_address = " https://a.test ".into();
        draft.more_pairs = vec![FolderPair {
            name: " ".into(),
            local: r"C:\blog".into(),
            remote: "/srv/blog".into(),
            web_address: Some(String::new()),
        }];

        let profile = draft.profile(None, 0).unwrap();

        assert_eq!(profile.web_address.as_deref(), Some("https://a.test"));
        assert_eq!(profile.more_pairs[0].name, "blog");
        assert_eq!(profile.more_pairs[0].web_address, None);
        draft.more_pairs[0].web_address = Some("javascript:alert(1)".into());
        assert_eq!(draft.profile(None, 0).err(), Some(strings::BAD_WEB_ADDRESS));
    }

    #[test]
    fn a_chosen_look_replaces_the_old_one() {
        let saved = filled().profile(None, 3).unwrap();
        let mut draft = Draft::of(&saved);
        draft.icon = ServerIcon::Cloud;
        draft.color = Some(5);

        let changed = draft.profile(Some(&saved), 0).unwrap();

        assert_eq!((changed.icon, changed.color), (ServerIcon::Cloud, 5));
    }
}
