//! Logging in with the keys of an agent, against an agent and a server that live in the test.

use std::{io, sync::Arc};

use futures::channel::mpsc;
use russh::keys::{
    PrivateKey,
    agent::{Constraint, client::AgentClient, server as agent_server},
    ssh_key::private::Ed25519Keypair,
};
use secrecy::SecretString;
use sluice_core::Protocol;
use tokio::io::DuplexStream;

use super::super::{Login, Proof};
use super::*;
use crate::{
    Questions, Target,
    ssh::{
        handshake,
        host_key::Seen,
        stub::{Server, serve},
    },
};

/// A key that is the same in every run.
fn key(number: u8) -> PrivateKey {
    let pair = Ed25519Keypair::from_seed(&[number; 32]);
    let mut key = PrivateKey::from(pair);
    key.set_comment(format!("key {number}"));
    key
}

fn fingerprint(number: u8) -> String {
    let public = key(number).public_key().clone();
    public.fingerprint(HashAlg::Sha256).to_string()
}

/// As a profile names it. russh's agent keeps no comments.
fn named(number: u8) -> AgentKey {
    AgentKey {
        fingerprint: fingerprint(number),
        comment: format!("key {number}"),
    }
}

/// russh's own agent, reached through memory.
struct TestAgent(mpsc::UnboundedSender<io::Result<DuplexStream>>);

impl TestAgent {
    async fn holding<A>(behaviour: A, numbers: &[u8], constraints: &[Constraint]) -> Self
    where
        A: agent_server::Agent + Send + Sync + 'static,
    {
        let (connections, listener) = mpsc::unbounded();
        tokio::spawn(agent_server::serve(listener, behaviour));
        let agent = Self(connections);
        let mut filling = agent.client();
        for &number in numbers {
            filling
                .add_identity(&key(number), constraints)
                .await
                .expect("the agent takes a key");
        }
        agent
    }

    fn client(&self) -> Client {
        let (ours, theirs) = tokio::io::duplex(64 * 1024);
        self.0
            .unbounded_send(Ok(theirs))
            .expect("the agent listens");
        AgentClient::connect(ours).dynamic()
    }

    async fn ring(&self) -> Keyring {
        Keyring::read(vec![self.client()]).await.expect("an agent")
    }
}

/// An agent whose user answers its question with no.
#[derive(Clone)]
struct SaysNo;

impl agent_server::Agent for SaysNo {
    fn confirm(self, _: Arc<PrivateKey>) -> Box<dyn Future<Output = (Self, bool)> + Unpin + Send> {
        Box::new(std::future::ready((self, false)))
    }
}

/// Logs in to `server` with `ring`; returns whether the user was asked.
async fn log_in(
    server: &Server,
    ring: Keyring,
    questions: &Questions,
) -> Result<bool, RemoteError> {
    let port = serve(server.clone(), key(200)).await;
    let seen = Seen::default();
    let target = Target {
        protocol: Protocol::Sftp,
        host: "127.0.0.1".into(),
        port,
        user: "deploy".into(),
        via: None,
    };
    let (mut handle, watch) = handshake(&target, None, None, &seen).await?;
    let mut login = Login {
        handle: &mut handle,
        watch: &watch,
        user: "deploy",
        questions,
        password: None,
        filled: false,
        answered: false,
    };
    login.run(Some(Proof::Agent(ring))).await?;
    Ok(login.answered)
}

fn offered(server: &Server) -> Vec<String> {
    server.offered.lock().expect("no panic").clone()
}

#[tokio::test]
async fn a_key_that_two_agents_hold_is_listed_once() {
    let agent = TestAgent::holding((), &[1, 2], &[]).await;

    let ring = Keyring::read(vec![agent.client(), agent.client()]).await;

    let listed = ring.expect("an agent").listed();
    let mut found: Vec<_> = listed.iter().map(|held| &held.key.fingerprint).collect();
    found.sort();
    let mut expected = [fingerprint(1), fingerprint(2)];
    expected.sort();
    assert_eq!(found, expected.iter().collect::<Vec<_>>());
    assert_eq!(listed[0].algorithm, "ssh-ed25519");
}

#[tokio::test]
async fn the_name_of_a_key_is_cleaned() {
    let empty = TestAgent::holding((), &[], &[]).await;
    let mut ring = empty.ring().await;

    ring.add(
        0,
        AgentIdentity::PublicKey {
            key: key(1).public_key().clone(),
            comment: "lap\u{1b}top\n".into(),
        },
    );

    assert_eq!(ring.listed()[0].key.comment, "laptop");
}

#[tokio::test]
async fn an_agent_that_does_not_answer_is_none() {
    let none = Keyring::read(Vec::new()).await;
    assert!(matches!(none, Err(RemoteError::NoAgent)));

    let (ours, theirs) = tokio::io::duplex(64);
    drop(theirs);
    let gone = Keyring::read(vec![AgentClient::connect(ours).dynamic()]).await;
    assert!(matches!(gone, Err(RemoteError::NoAgent)));
}

#[tokio::test]
async fn an_empty_agent_and_a_missing_key_are_told_apart() {
    let empty = TestAgent::holding((), &[], &[]).await;
    let result = empty.ring().await.only(None);
    assert!(matches!(result, Err(RemoteError::AgentEmpty)));

    let other = TestAgent::holding((), &[1], &[]).await;
    let result = other.ring().await.only(Some(&named(2)));
    let Err(RemoteError::AgentKeyMissing(name)) = result else {
        panic!("the key is not there");
    };
    assert_eq!(name, "key 2");
}

#[tokio::test]
async fn keys_are_offered_until_one_fits() {
    let agent = TestAgent::holding((), &[1, 2, 3, 4], &[]).await;
    let server = Server {
        takes: vec![fingerprint(3)],
        ..Server::default()
    };
    let ring = agent.ring().await.only(None).expect("keys");

    let asked = log_in(&server, ring, &Questions::nobody()).await;

    assert!(matches!(asked, Ok(false)));
    assert_eq!(offered(&server).last(), Some(&fingerprint(3)));
}

#[tokio::test]
async fn no_more_than_five_keys_are_offered() {
    let agent = TestAgent::holding((), &[1, 2, 3, 4, 5, 6, 7], &[]).await;
    let server = Server::default();
    let ring = agent.ring().await.only(None).expect("keys");

    let result = log_in(&server, ring, &Questions::nobody()).await;

    let Err(RemoteError::AgentKeysRejected {
        chosen,
        tried,
        held,
    }) = result
    else {
        panic!("no key fits");
    };
    assert_eq!((chosen, tried, held), (false, 5, 7));
    assert_eq!(offered(&server).len(), 5);
}

#[tokio::test]
async fn a_chosen_key_is_the_only_one_offered() {
    let agent = TestAgent::holding((), &[1, 2, 3], &[]).await;
    let server = Server::default();
    let ring = agent.ring().await.only(Some(&named(2))).expect("the key");

    let result = log_in(&server, ring, &Questions::nobody()).await;

    assert!(matches!(
        result,
        Err(RemoteError::AgentKeysRejected { chosen: true, .. })
    ));
    assert_eq!(offered(&server), [fingerprint(2)]);
}

#[tokio::test]
async fn an_agent_that_is_told_no_does_not_sign() {
    let agent = TestAgent::holding(SaysNo, &[1], &[Constraint::Confirm]).await;
    let server = Server {
        takes: vec![fingerprint(1)],
        ..Server::default()
    };
    let ring = agent.ring().await.only(None).expect("a key");

    let result = log_in(&server, ring, &Questions::nobody()).await;

    assert!(matches!(result, Err(RemoteError::AgentDeclined)));
}

#[tokio::test]
async fn a_code_can_follow_the_key() {
    let agent = TestAgent::holding((), &[1], &[]).await;
    let server = Server {
        takes: vec![fingerprint(1)],
        then_code: true,
        ..Server::default()
    };
    let ring = agent.ring().await.only(None).expect("a key");
    let (questions, mut asked) = Questions::channel();
    let typing = tokio::spawn(async move {
        let (_, reply) = asked.next().await.expect("a question");
        reply.answer(vec![SecretString::from("made up")]);
    });

    let asked = log_in(&server, ring, &questions).await;

    assert!(matches!(asked, Ok(true)), "so the connection is kept");
    typing.await.expect("the question was answered");
}
