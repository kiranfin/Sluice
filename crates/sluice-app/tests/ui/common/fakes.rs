//! Stand-ins for the parts that would reach outside the test: the connection and the
//! password store.

use std::{
    collections::HashMap,
    future::poll_fn,
    pin::pin,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    task::Poll,
};

use secrecy::{ExposeSecret as _, SecretString};
use sluice_app::secrets::{SecretError, SecretStore};
use sluice_core::{AgentKey, HostKey, Protocol, ServerId};
use sluice_remote::{
    Connector, Gate, Identity, Passage, Pending, Prompt, Question, Questions, RemoteError,
    RemoteFs, Stream, Target,
    ssh::{Credential, HeldKey},
};

use super::sudo::Word;
use super::{
    FINGERPRINT, PASSWORD,
    login::FakeLogin,
    server::{FakeFiles, FakeServer},
};

#[derive(Default)]
pub struct MemorySecrets(pub Mutex<HashMap<String, String>>);

impl MemorySecrets {
    pub fn values(&self) -> Vec<String> {
        self.0.lock().unwrap().values().cloned().collect()
    }
}

impl SecretStore for MemorySecrets {
    fn get(&self, id: &ServerId) -> Result<Option<SecretString>, SecretError> {
        let saved = self.0.lock().unwrap().get(&id.0).cloned();
        Ok(saved.map(SecretString::from))
    }

    fn set(&self, id: &ServerId, secret: &SecretString) -> Result<(), SecretError> {
        let value = secret.expose_secret().to_owned();
        self.0.lock().unwrap().insert(id.0.clone(), value);
        Ok(())
    }

    fn delete(&self, id: &ServerId) -> Result<(), SecretError> {
        self.0.lock().unwrap().remove(&id.0);
        Ok(())
    }
}

/// The one key of the SSH agent that the server takes.
pub const ACCEPTED_KEY: &str = "SHA256:made-up-laptop";

/// Accepts [`PASSWORD`] or [`ACCEPTED_KEY`] and presents [`FINGERPRINT`], as a key over SFTP and as a
/// certificate over FTPS. Only the certificate of `certified.test` is signed.
#[derive(Default)]
pub struct FakeConnector {
    pub logins: Mutex<usize>,
    pub server: Arc<FakeServer>,
    /// The jump hosts that were logged in to, as `user@host`.
    pub entered: Mutex<Vec<String>>,
    /// The one-time code a jump host asks for, if it asks.
    pub jump_code: Mutex<Option<&'static str>>,
    /// Jump hosts open no connections.
    pub no_forwarding: AtomicBool,
    /// The files behind the host `db.test`.
    pub db: Arc<FakeServer>,
    /// The one-time code the server asks for after the password, if it asks.
    pub code: Mutex<Option<&'static str>>,
    /// How often it has asked.
    pub asked: Arc<Mutex<usize>>,
    /// The server gives up on a question once [`FakeServer::release`] is called.
    pub hangs_up: Arc<AtomicBool>,
    /// The keys the SSH agent holds; `None` while none runs.
    pub agent: Mutex<Option<Vec<AgentKey>>>,
}

/// A jump host that has been logged in to. The fake never opens anything through it.
struct FakeGate {
    account: Target,
    key: HostKey,
}

impl Passage for FakeGate {
    fn account(&self) -> (&Target, &HostKey) {
        (&self.account, &self.key)
    }

    fn is_lost(&self) -> bool {
        false
    }

    fn open(&self, _: String, _: u16) -> Pending<Box<dyn Stream>> {
        Box::pin(async { Err(RemoteError::Disconnected) })
    }
}

/// Why the keys of the agent do not get us in, if they do not.
fn offer(agent: Option<Vec<AgentKey>>, chosen: Option<&AgentKey>) -> Result<(), RemoteError> {
    let mut keys = agent.ok_or(RemoteError::NoAgent)?;
    if let Some(chosen) = chosen {
        keys.retain(|key| key.fingerprint == chosen.fingerprint);
        if keys.is_empty() {
            return Err(RemoteError::AgentKeyMissing(chosen.comment.clone()));
        }
    }
    if keys.is_empty() {
        return Err(RemoteError::AgentEmpty);
    }
    if keys.iter().any(|key| key.fingerprint == ACCEPTED_KEY) {
        return Ok(());
    }
    Err(RemoteError::AgentKeysRejected {
        chosen: chosen.is_some(),
        tried: keys.len(),
        held: keys.len(),
    })
}

/// What an `OpenSSH` server with a one-time code asks.
fn code_question() -> Question {
    Question::Server {
        message: "Open your authenticator app.".into(),
        prompts: vec![Prompt {
            label: "Verification code:".into(),
            hidden: true,
        }],
    }
}

/// Asks for the code, while the server may give up first.
async fn ask_code(
    questions: Questions,
    server: &FakeServer,
    hangs_up: &AtomicBool,
    code: &str,
) -> Result<(), RemoteError> {
    let mut answers = pin!(questions.ask(code_question()));
    let mut gives_up = pin!(server.wait_if(hangs_up));
    let answers = poll_fn(|context| {
        if let Poll::Ready(answers) = answers.as_mut().poll(context) {
            return Poll::Ready(answers);
        }
        let held = hangs_up.load(Ordering::Relaxed);
        if held && gives_up.as_mut().poll(context).is_ready() {
            return Poll::Ready(Err(RemoteError::HungUp));
        }
        Poll::Pending
    })
    .await?;
    let typed = answers.first().map(secrecy::ExposeSecret::expose_secret);
    if typed == Some(code) {
        Ok(())
    } else {
        Err(RemoteError::AnswerRejected)
    }
}

impl FakeConnector {
    fn prove(&self, credential: &Credential) -> Result<(), RemoteError> {
        match credential {
            Credential::Password(password) if password.expose_secret() == PASSWORD => Ok(()),
            Credential::Agent { key } => offer(self.agent.lock().unwrap().clone(), key.as_ref()),
            _ => Err(RemoteError::AuthRejected),
        }
    }
}

impl Connector for FakeConnector {
    fn identify(&self, target: Target, _: Option<HostKey>) -> Pending<Identity> {
        if target.via.is_some() && self.no_forwarding.load(Ordering::Relaxed) {
            return Box::pin(async { Err(RemoteError::NoForwarding) });
        }
        let key = |algorithm: &str| {
            Identity::Key(HostKey {
                algorithm: algorithm.into(),
                fingerprint: FINGERPRINT.into(),
            })
        };
        let identity = match target.protocol {
            Protocol::Sftp => key("ssh-ed25519"),
            Protocol::Ftps if target.host == "certified.test" => Identity::Certified,
            Protocol::Ftps => key(HostKey::CERTIFICATE),
            Protocol::Ftp => Identity::Unprotected,
        };
        Box::pin(async { Ok(identity) })
    }

    fn enter(
        &self,
        to: Target,
        key: HostKey,
        credential: Credential,
        questions: Questions,
    ) -> Pending<Gate> {
        let account = format!("{}@{}", to.user, to.host);
        self.entered.lock().unwrap().push(account);
        let code = *self.jump_code.lock().unwrap();
        let (server, hangs_up) = (self.server.clone(), self.hangs_up.clone());
        let proven = self.prove(&credential);
        Box::pin(async move {
            if let Some(code) = code {
                ask_code(questions, &server, &hangs_up, code).await?;
            }
            proven.map(|()| Gate::new(FakeGate { account: to, key }))
        })
    }

    fn agent_keys(&self) -> Pending<Vec<HeldKey>> {
        let keys = self.agent.lock().unwrap().clone();
        let held = keys.ok_or(RemoteError::NoAgent).map(|keys| {
            let held = keys.into_iter().map(|key| HeldKey {
                key,
                algorithm: "ssh-ed25519".into(),
            });
            held.collect()
        });
        Box::pin(async { held })
    }

    fn connect(
        &self,
        to: Target,
        _: Identity,
        credential: Credential,
        questions: Questions,
    ) -> Pending<Arc<dyn RemoteFs>> {
        *self.logins.lock().unwrap() += 1;
        let code = *self.code.lock().unwrap();
        let (asked, hangs_up) = (self.asked.clone(), self.hangs_up.clone());
        let proven = self.prove(&credential);
        let server = if to.host == "db.test" {
            self.db.clone()
        } else {
            self.server.clone()
        };
        // With the way, so that another one is another account.
        let account = format!("{to:?}");
        Box::pin(async move {
            server.wait_if(&server.slow_login).await;
            if let Some(code) = code {
                *asked.lock().unwrap() += 1;
                ask_code(questions, &server, &hangs_up, code).await?;
            }
            let login = Arc::new(FakeLogin::new(account, &server));
            let files = FakeFiles {
                server,
                login,
                root: Word::default(),
            };
            proven.map(|()| Arc::new(files) as Arc<dyn RemoteFs>)
        })
    }
}
