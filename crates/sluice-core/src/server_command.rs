//! Commands saved for a server, and the rules they follow.

use serde::{Deserialize, Serialize};

use crate::{Protocol, RemotePath, ServerProfile, unique_id};

/// Names a saved command, so that a renamed one stays the same.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CommandId(pub String);

impl CommandId {
    /// An id no other command has had.
    #[must_use]
    pub fn new() -> Self {
        Self(unique_id())
    }
}

impl Default for CommandId {
    fn default() -> Self {
        Self::new()
    }
}

/// A command that one click runs on the server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerCommand {
    /// Stable identity.
    pub id: CommandId,
    /// What the user calls it.
    pub name: String,
    /// One line for the login shell. It is saved readable, so it is no place for secrets.
    pub line: String,
    /// Where it runs, if not in the server folder of the profile.
    #[serde(default)]
    pub folder: Option<String>,
}

/// Why a command cannot be saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandError {
    /// The name or the line is empty.
    Incomplete,
    /// It has a line break or another control character, which a shell would act on.
    Control,
}

impl ServerCommand {
    /// Whether it can be saved and run.
    ///
    /// # Errors
    ///
    /// Says what is wrong with it.
    pub fn check(&self) -> Result<(), CommandError> {
        if self.name.trim().is_empty() || self.line.trim().is_empty() {
            return Err(CommandError::Incomplete);
        }
        let folder = self.folder.as_deref().unwrap_or_default();
        let parts = [self.name.as_str(), &self.line, folder];
        if parts.iter().any(|part| part.contains(char::is_control)) {
            return Err(CommandError::Control);
        }
        Ok(())
    }
}

impl ServerProfile {
    /// The command that follows an upload to this server. Only SFTP can run one, and a
    /// chosen command that is gone counts as none.
    #[must_use]
    pub fn command_after_upload(&self) -> Option<&ServerCommand> {
        let chosen = self.after_upload.as_ref()?;
        let sftp = self.protocol == Protocol::Sftp;
        self.commands
            .iter()
            .find(|command| sftp && command.id == *chosen)
    }

    /// Where a command of this server runs: in the folder of the command, else in the server
    /// folder of the profile, else (`None`) in the home folder. Never in the folder that
    /// happens to be open, which could be the wrong one for what the command does.
    #[must_use]
    pub fn command_folder(&self, command: &ServerCommand) -> Option<RemotePath> {
        let named = |folder: &&str| !folder.trim().is_empty();
        let own = command.folder.as_deref().filter(named);
        let folder = own.or_else(|| self.remote_dir.as_deref().filter(named))?;
        Some(RemotePath::parse(folder))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::tests::profile;

    fn command(name: &str, line: &str, folder: Option<&str>) -> ServerCommand {
        ServerCommand {
            id: CommandId::new(),
            name: name.into(),
            line: line.into(),
            folder: folder.map(str::to_owned),
        }
    }

    #[test]
    fn a_command_is_one_named_line() {
        assert_eq!(command("Bauen", "npm run build", None).check(), Ok(()));
        let incomplete = Err(CommandError::Incomplete);
        assert_eq!(command(" ", "ls", None).check(), incomplete);
        assert_eq!(command("Liste", "  ", None).check(), incomplete);
        let control = Err(CommandError::Control);
        assert_eq!(command("Liste", "ls\nrm -r x", None).check(), control);
        assert_eq!(command("Liste", "ls\tx", None).check(), control);
        assert_eq!(command("Liste", "ls", Some("/srv\r")).check(), control);
    }

    #[test]
    fn it_runs_in_its_folder_then_in_that_of_the_server_then_at_home() {
        let mut server = profile("example.net");
        let folder = |server: &ServerProfile, own: Option<&str>| {
            let folder = server.command_folder(&command("a", "ls", own));
            folder.map(|folder| folder.as_str().to_owned())
        };
        assert_eq!(folder(&server, None), None);
        server.remote_dir = Some("/srv/www".into());
        assert_eq!(folder(&server, None).as_deref(), Some("/srv/www"));
        assert_eq!(folder(&server, Some("  ")).as_deref(), Some("/srv/www"));
        assert_eq!(
            folder(&server, Some("/opt/app")).as_deref(),
            Some("/opt/app")
        );
    }

    #[test]
    fn only_a_saved_command_of_an_sftp_server_follows_an_upload() {
        let mut server = profile("example.net");
        server.commands = vec![command("Bauen", "make", None)];
        assert_eq!(server.command_after_upload(), None, "none chosen");

        server.after_upload = Some(server.commands[0].id.clone());
        assert_eq!(server.command_after_upload(), server.commands.first());

        server.protocol = Protocol::Ftps;
        assert_eq!(server.command_after_upload(), None, "FTPS runs nothing");

        server.protocol = Protocol::Sftp;
        server.commands.clear();
        assert_eq!(server.command_after_upload(), None, "removed");
    }
}
