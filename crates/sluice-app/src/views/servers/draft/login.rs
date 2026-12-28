//! The part of the form that says how to log in.

use std::path::PathBuf;

use sluice_core::{AgentKey, Login, Protocol};

use super::Draft;
use crate::strings;

/// How the form says to log in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(in crate::views::servers) enum LoginChoice {
    #[default]
    Password,
    KeyFile,
    Agent,
}

/// What the form shows for a saved login.
pub(super) fn choice(
    login: &Login,
    protocol: Protocol,
) -> (LoginChoice, Option<PathBuf>, Option<AgentKey>) {
    // Only SFTP knows keys; an imported FTP server may still name one.
    let ssh = protocol == Protocol::Sftp;
    match login {
        Login::KeyFile { path } if ssh => (LoginChoice::KeyFile, Some(path.clone()), None),
        Login::Agent { key } if ssh => (LoginChoice::Agent, None, key.clone()),
        _ => (LoginChoice::Password, None, None),
    }
}

impl Draft {
    /// The login to save, or why the form is not complete.
    pub(super) fn login(&self) -> Result<Login, &'static str> {
        Ok(match (self.login, &self.key) {
            (LoginChoice::KeyFile, Some(path)) => Login::KeyFile { path: path.clone() },
            (LoginChoice::KeyFile, None) => return Err(strings::NEED_KEY),
            (LoginChoice::Agent, _) => Login::Agent {
                key: self.agent_key.clone(),
            },
            (LoginChoice::Password, _) if self.ask => Login::Ask,
            (LoginChoice::Password, _) => Login::Password,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled() -> Draft {
        Draft {
            host: "web.example.net".into(),
            user: "deploy".into(),
            login: LoginChoice::Agent,
            ..Draft::default()
        }
    }

    #[test]
    fn an_agent_login_keeps_the_chosen_key() {
        let mut draft = filled();
        let saved = draft.profile(None, 0).unwrap();
        assert_eq!(saved.login, Login::Agent { key: None });

        draft.agent_key = Some(AgentKey {
            fingerprint: "SHA256:made-up".into(),
            comment: "laptop".into(),
        });
        let saved = draft.profile(None, 0).unwrap();

        let shown = Draft::of(&saved);
        assert_eq!(
            (shown.login, shown.agent_key),
            (draft.login, draft.agent_key)
        );
    }

    #[test]
    fn other_protocols_know_no_agent() {
        let mut draft = filled();
        draft.switch(Protocol::Ftps);
        assert_eq!(draft.profile(None, 0).unwrap().login, Login::Password);

        let login = Login::Agent { key: None };
        assert_eq!(choice(&login, Protocol::Ftp).0, LoginChoice::Password);
    }
}
