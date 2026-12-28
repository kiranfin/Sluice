//! What is typed into the server form, and the profile it becomes.

mod advanced;
mod error;
mod login;

use std::path::PathBuf;

use sluice_core::{
    AgentKey, Bookmark, CommandError, CommandId, FolderPair, IgnoreRules, Login, Protocol,
    RemotePath, ServerCommand, ServerIcon, ServerId, ServerProfile, is_web_address,
};

pub(super) use error::FormError;
pub(super) use login::LoginChoice;

/// The boxes of the form that are ticked for a server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Ticks {
    /// It is a live server.
    pub(super) production: bool,
    /// Earlier versions of replaced files are kept.
    pub(super) versions: bool,
    /// Saved files of the linked folders go up by themselves.
    pub(super) upload_on_save: bool,
}

/// What a new server starts with.
impl Default for Ticks {
    fn default() -> Self {
        Self {
            production: false,
            versions: true,
            upload_on_save: false,
        }
    }
}

/// The raw content of the form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Draft {
    pub(super) name: String,
    /// The heading in the lists, empty for none.
    pub(super) group: String,
    pub(super) ticks: Ticks,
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
    /// The one key of the SSH agent to try, if one is chosen.
    pub(super) agent_key: Option<AgentKey>,
    /// The saved server to go through, if not directly.
    pub(super) jump: Option<ServerId>,
    pub(super) local_dir: Option<PathBuf>,
    pub(super) remote_dir: String,
    /// Where `remote_dir` is reached in a browser.
    pub(super) web_address: String,
    /// The further pairs that are left, as named.
    pub(super) more_pairs: Vec<FolderPair>,
    /// The bookmarks that are left.
    pub(super) bookmarks: Vec<Bookmark>,
    /// The server commands, as typed.
    pub(super) commands: Vec<ServerCommand>,
    /// The one of them that follows an upload.
    pub(super) after_upload: Option<CommandId>,
    pub(super) ignore: String,
}

/// The empty form for a new server.
impl Default for Draft {
    fn default() -> Self {
        Self {
            name: String::new(),
            group: String::new(),
            ticks: Ticks::default(),
            icon: ServerIcon::default(),
            color: None,
            protocol: Protocol::Sftp,
            host: String::new(),
            port: String::new(),
            user: String::new(),
            login: LoginChoice::default(),
            ask: false,
            key: None,
            agent_key: None,
            jump: None,
            local_dir: None,
            remote_dir: String::new(),
            web_address: String::new(),
            more_pairs: Vec::new(),
            bookmarks: Vec::new(),
            commands: Vec::new(),
            after_upload: None,
            ignore: IgnoreRules::default().to_text(),
        }
    }
}

impl Draft {
    /// The content of the form for a saved server.
    pub(super) fn of(server: &ServerProfile) -> Self {
        let (login, key, agent_key) = login::choice(&server.login, server.protocol);
        Self {
            name: server.name.clone(),
            group: server.group.clone().unwrap_or_default(),
            ticks: Ticks {
                production: server.production,
                versions: !server.no_versions,
                upload_on_save: server.upload_on_save,
            },
            icon: server.icon,
            color: Some(server.color),
            protocol: server.protocol,
            host: server.host.clone(),
            port: server.port.to_string(),
            user: server.user.clone(),
            login,
            ask: server.login == Login::Ask,
            key,
            agent_key,
            jump: server.jump.clone(),
            local_dir: server.local_dir.clone(),
            remote_dir: server.remote_dir.clone().unwrap_or_default(),
            web_address: server.web_address.clone().unwrap_or_default(),
            more_pairs: server.more_pairs.clone(),
            bookmarks: server.bookmarks.clone(),
            commands: server.commands.clone(),
            after_upload: server.after_upload.clone(),
            ignore: server.ignore.to_text(),
        }
    }

    /// Whether a folder of this PC is tied to one of the server.
    pub(super) fn links_folders(&self) -> bool {
        let first = self.local_dir.is_some() && !self.remote_dir.trim().is_empty();
        first || !self.more_pairs.is_empty()
    }

    /// The further pairs, each with a name and a usable web address.
    fn named_pairs(&self) -> Result<Vec<FolderPair>, FormError> {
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

    /// The commands to save, without the cards nothing was typed into. A protocol without
    /// commands hides them, so there nothing can be asked about them.
    fn saved_commands(&self) -> Result<Vec<ServerCommand>, FormError> {
        let hidden = self.protocol != Protocol::Sftp;
        let mut saved = Vec::new();
        for typed in &self.commands {
            let command = trimmed(typed);
            match command.check() {
                Ok(()) => saved.push(command),
                Err(_) if hidden || blank(&command) => {}
                Err(CommandError::Incomplete) => return Err(FormError::Command),
                Err(CommandError::Control) => return Err(FormError::CommandControl),
            }
        }
        Ok(saved)
    }

    /// Changes the protocol and what depends on it. Returns the port to show instead, if
    /// the field held the usual one.
    pub(super) fn switch(&mut self, protocol: Protocol) -> Option<String> {
        let usual = self.port.trim() == self.protocol.default_port().to_string();
        self.protocol = protocol;
        if protocol != Protocol::Sftp {
            self.login = LoginChoice::Password;
            // Only SSH goes through a jump host.
            self.jump = None;
        }
        usual.then(|| protocol.default_port().to_string())
    }

    /// The profile to save, replacing `old` if given, or why the form is not complete.
    /// `next_color` is for a new server without a chosen one.
    pub(super) fn profile(
        &self,
        old: Option<&ServerProfile>,
        next_color: u8,
    ) -> Result<ServerProfile, FormError> {
        let protocol = self.protocol;
        let host = self.host.trim();
        if host.is_empty() {
            return Err(FormError::Host);
        }
        let port = match self.port.trim() {
            "" => protocol.default_port(),
            text => text
                .parse()
                .ok()
                .filter(|port| *port > 0)
                .ok_or(FormError::Port)?,
        };
        let user = self.user.trim();
        if user.is_empty() {
            return Err(FormError::User);
        }
        let name = match self.name.trim() {
            "" => host,
            name => name,
        };
        let remote_dir = self.remote_dir.trim();
        let group = self.group.trim();
        let commands = self.saved_commands()?;
        // A removed command follows nothing any more.
        let after_upload = self.after_upload.clone();
        let after_upload = after_upload.filter(|id| commands.iter().any(|one| one.id == *id));
        Ok(ServerProfile {
            id: old.map_or_else(ServerId::new, |server| server.id.clone()),
            name: name.to_owned(),
            group: (!group.is_empty()).then(|| group.to_owned()),
            production: self.ticks.production,
            protocol,
            host: host.to_owned(),
            port,
            user: user.to_owned(),
            login: self.login()?,
            jump: self.jump.clone().filter(|_| protocol == Protocol::Sftp),
            local_dir: self.local_dir.clone(),
            remote_dir: (!remote_dir.is_empty()).then(|| remote_dir.to_owned()),
            web_address: web_address(&self.web_address)?,
            more_pairs: self.named_pairs()?,
            bookmarks: self.bookmarks.clone(),
            commands,
            after_upload,
            ignore: IgnoreRules::parse(&self.ignore),
            upload_on_save: self.ticks.upload_on_save && self.may_upload_on_save(),
            no_versions: !self.ticks.versions,
            icon: self.icon,
            color: self.color.unwrap_or(next_color),
            last_connected: old.and_then(|server| server.last_connected),
        })
    }
}

/// A command without the blanks around what was typed.
fn trimmed(command: &ServerCommand) -> ServerCommand {
    let folder = command.folder.as_deref().map(str::trim);
    ServerCommand {
        id: command.id.clone(),
        name: command.name.trim().to_owned(),
        line: command.line.trim().to_owned(),
        folder: folder
            .filter(|folder| !folder.is_empty())
            .map(str::to_owned),
    }
}

/// Whether nothing was typed into the card of a command, which is then not saved.
fn blank(command: &ServerCommand) -> bool {
    command.name.is_empty() && command.line.is_empty() && command.folder.is_none()
}

/// What is typed as a web address: nothing, or one that can be used.
fn web_address(typed: &str) -> Result<Option<String>, FormError> {
    match typed.trim() {
        "" => Ok(None),
        address if is_web_address(address) => Ok(Some(address.to_owned())),
        _ => Err(FormError::WebAddress),
    }
}

#[cfg(test)]
mod tests;
