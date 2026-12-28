//! Logging in with a key that an SSH agent holds: Windows `OpenSSH` and Pageant, which
//! `KeePassXC` and 1Password also speak. The agent signs, the key never comes here.

use std::time::Duration;

use russh::client::{AuthResult, Handle};
use russh::keys::{
    Algorithm, HashAlg, PublicKey,
    agent::{
        AgentIdentity,
        client::{AgentClient, AgentStream},
    },
};
use russh::{AgentAuthError, MethodKind};
use sluice_core::{AgentKey, server_prompt};
use tokio::time::timeout;

use super::{Step, lost};
use crate::{RemoteError, ssh::host_key::HostKeyCheck};

/// Every refused key counts against the server's limit, which is 6 by default.
const MOST_KEYS: usize = 5;
/// An agent that shows a window of its own waits for the user before it answers.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(60);

/// A connection to an agent, however it is reached.
pub(super) type Client = AgentClient<Box<dyn AgentStream + Send + Unpin + 'static>>;

/// A key of an agent, as the form offers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldKey {
    /// What a profile remembers of it.
    pub key: AgentKey,
    /// The name SSH gives its kind, such as `ssh-ed25519`.
    pub algorithm: String,
}

/// One key and the agent that signs with it.
struct Entry {
    agent: usize,
    public: PublicKey,
    held: HeldKey,
}

/// The keys of all agents that run, as one list.
pub(super) struct Keyring {
    agents: Vec<Client>,
    keys: Vec<Entry>,
    /// Only the key the server's profile names is left.
    chosen: bool,
}

impl Keyring {
    /// Reads the keys of those of `agents` that answer. A key that two agents hold is
    /// listed once. Certificates are left out.
    ///
    /// # Errors
    ///
    /// [`RemoteError::NoAgent`] if none answers.
    pub(super) async fn read(agents: Vec<Client>) -> Result<Self, RemoteError> {
        let mut ring = Self {
            agents: Vec::new(),
            keys: Vec::new(),
            chosen: false,
        };
        for mut agent in agents {
            // Pageant only tells here that it is not running.
            let Ok(Ok(identities)) = timeout(ANSWER_TIMEOUT, agent.request_identities()).await
            else {
                continue;
            };
            let number = ring.agents.len();
            for identity in identities {
                ring.add(number, identity);
            }
            ring.agents.push(agent);
        }
        if ring.agents.is_empty() {
            return Err(RemoteError::NoAgent);
        }
        Ok(ring)
    }

    fn add(&mut self, agent: usize, identity: AgentIdentity) {
        let AgentIdentity::PublicKey { key, comment } = identity else {
            return;
        };
        let fingerprint = key.fingerprint(HashAlg::Sha256).to_string();
        if self
            .keys
            .iter()
            .any(|entry| entry.held.key.fingerprint == fingerprint)
        {
            return;
        }
        let held = HeldKey {
            algorithm: key.algorithm().to_string(),
            key: AgentKey {
                fingerprint,
                comment: server_prompt(&comment),
            },
        };
        self.keys.push(Entry {
            agent,
            public: key,
            held,
        });
    }

    /// What there is to choose from.
    pub(super) fn listed(&self) -> Vec<HeldKey> {
        self.keys.iter().map(|entry| entry.held.clone()).collect()
    }

    /// Leaves only the `chosen` key, if one is.
    ///
    /// # Errors
    ///
    /// Fails if the agents hold no key at all, or not the chosen one.
    pub(super) fn only(mut self, chosen: Option<&AgentKey>) -> Result<Self, RemoteError> {
        if let Some(chosen) = chosen {
            self.keys
                .retain(|entry| entry.held.key.fingerprint == chosen.fingerprint);
            if self.keys.is_empty() {
                return Err(RemoteError::AgentKeyMissing(chosen.comment.clone()));
            }
            self.chosen = true;
        }
        if self.keys.is_empty() {
            return Err(RemoteError::AgentEmpty);
        }
        Ok(self)
    }

    /// Offers the keys one after the other until the server takes one. The agent only signs
    /// for a key the server has said it takes, so a hardware key only wants a touch then.
    pub(super) async fn offer(
        mut self,
        handle: &mut Handle<HostKeyCheck>,
        user: &str,
    ) -> Result<Step, RemoteError> {
        let rsa = handle
            .best_supported_rsa_hash()
            .await
            .map_err(lost)?
            .flatten();
        let held = self.keys.len();
        let mut tried = 0;
        for entry in self.keys.iter().take(MOST_KEYS) {
            let is_rsa = matches!(entry.public.algorithm(), Algorithm::Rsa { .. });
            let hash = if is_rsa { rsa } else { None };
            let agent = &mut self.agents[entry.agent];
            let result = handle
                .authenticate_publickey_with(user, entry.public.clone(), hash, agent)
                .await
                .map_err(failed)?;
            tried += 1;
            match result {
                AuthResult::Success => return Ok(Step::Done),
                AuthResult::Failure {
                    remaining_methods,
                    partial_success: true,
                } => return Ok(Step::More(remaining_methods)),
                // A server that has had enough takes no further key.
                AuthResult::Failure {
                    remaining_methods, ..
                } if !remaining_methods.contains(&MethodKind::PublicKey) => break,
                AuthResult::Failure { .. } => {}
            }
        }
        Err(RemoteError::AgentKeysRejected {
            chosen: self.chosen,
            tried,
            held,
        })
    }
}

/// Why the agent did not sign.
fn failed(error: AgentAuthError) -> RemoteError {
    match error {
        AgentAuthError::Key(russh::keys::Error::AgentFailure) => RemoteError::AgentDeclined,
        other => lost(other),
    }
}

/// Reaches the agents this PC may run. Which of them really do only shows once they are
/// asked.
#[cfg(windows)]
pub(super) async fn running() -> Vec<Client> {
    /// Where the Windows service and most other programs listen.
    const PIPE: &str = r"\\.\pipe\openssh-ssh-agent";
    // russh waits without end for a pipe that is busy.
    const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

    let pipe = timeout(CONNECT_TIMEOUT, AgentClient::connect_named_pipe(PIPE));
    let pageant = timeout(CONNECT_TIMEOUT, AgentClient::connect_pageant());
    let (pipe, pageant) = tokio::join!(pipe, pageant);
    let pipe = pipe.ok().and_then(Result::ok).map(AgentClient::dynamic);
    let pageant = pageant.ok().and_then(Result::ok).map(AgentClient::dynamic);
    [pipe, pageant].into_iter().flatten().collect()
}

/// Sluice only runs on Windows; elsewhere the crate is built to test it against servers.
#[cfg(not(windows))]
pub(super) async fn running() -> Vec<Client> {
    Vec::new()
}

/// The keys of the agents that run.
pub(crate) async fn held_keys() -> Result<Vec<HeldKey>, RemoteError> {
    Ok(Keyring::read(running().await).await?.listed())
}

#[cfg(test)]
mod tests;
