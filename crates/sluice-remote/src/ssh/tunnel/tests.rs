use std::{sync::Arc, time::Duration};

use russh::Disconnect;
use russh::keys::{HashAlg, PrivateKey, ssh_key::private::Ed25519Keypair};
use secrecy::SecretString;
use sluice_core::{HostKey, Protocol};

use super::*;
use crate::ssh::Credential;
use crate::ssh::stub::{PASSWORD, Server, serve};
use crate::{Question, Questions};

/// A server inside the test, its key and a target that names it.
async fn server(seed: u8, server: Server) -> (Target, HostKey) {
    let key = PrivateKey::from(Ed25519Keypair::from_seed(&[seed; 32]));
    let fingerprint = key.public_key().fingerprint(HashAlg::Sha256).to_string();
    let target = Target {
        protocol: Protocol::Sftp,
        host: "127.0.0.1".into(),
        port: serve(server, key).await,
        user: "deploy".into(),
        via: None,
    };
    let trusted = HostKey {
        algorithm: "ssh-ed25519".into(),
        fingerprint,
    };
    (target, trusted)
}

fn password_only() -> Server {
    Server {
        password_only: true,
        ..Server::default()
    }
}

fn password() -> Credential {
    Credential::Password(SecretString::from(PASSWORD))
}

/// Logs in to a jump host, answering whatever it asks.
async fn jump_host(handler: Server) -> (Gate, Arc<Connection>) {
    let (target, trusted) = server(1, handler).await;
    let (questions, mut asked) = Questions::channel();
    let answering = tokio::spawn(async move {
        while let Some((question, reply)) = asked.next().await {
            assert!(matches!(question, Question::Server { .. }));
            reply.answer(vec![SecretString::from("000000")]);
        }
    });
    let opened = Line::open(target, trusted, password(), &questions).await;
    let (line, first) = opened.expect("the jump host lets us in");
    drop(questions);
    answering.await.expect("task");
    (line.into_gate(Arc::clone(&first)), first)
}

fn forwarding() -> Server {
    Server {
        forwards: true,
        ..password_only()
    }
}

async fn cut(connection: &Connection) {
    let goodbye = connection
        .handle
        .disconnect(Disconnect::ByApplication, "", "en");
    goodbye.await.expect("goodbye");
    while !connection.is_closed() {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

#[tokio::test]
async fn a_server_is_reached_through_the_jump_host() {
    let (gate, _) = jump_host(forwarding()).await;
    let (mut target, trusted) = server(2, password_only()).await;
    target.via = Some(gate);

    let connection = Connection::open(&target, &trusted, &password()).await;

    assert!(connection.is_ok_and(|connection| !connection.is_closed()));
}

#[tokio::test]
async fn a_jump_host_without_forwarding_is_named_as_such() {
    let (gate, _) = jump_host(password_only()).await;
    let (mut target, trusted) = server(2, password_only()).await;
    target.via = Some(gate);

    let outcome = Connection::open(&target, &trusted, &password()).await;

    assert!(matches!(outcome, Err(RemoteError::NoForwarding)));
}

#[tokio::test]
async fn a_server_the_jump_host_cannot_reach_is_told_apart() {
    let (gate, _) = jump_host(forwarding()).await;
    let (mut target, trusted) = server(2, password_only()).await;
    target.via = Some(gate);
    // Nothing listens there.
    target.port = 1;

    let outcome = Connection::open(&target, &trusted, &password()).await;

    assert!(matches!(outcome, Err(RemoteError::JumpUnreachable)));
}

#[tokio::test]
async fn another_key_behind_the_jump_host_blocks_the_login() {
    let (gate, _) = jump_host(forwarding()).await;
    let (mut target, _) = server(2, password_only()).await;
    let (_, another) = server(3, password_only()).await;
    target.via = Some(gate);

    let outcome = Connection::open(&target, &another, &password()).await;

    assert!(matches!(outcome, Err(RemoteError::HostKeyChanged { .. })));
}

#[tokio::test]
async fn a_lost_jump_host_is_opened_again_where_nothing_was_asked() {
    let (gate, first) = jump_host(forwarding()).await;
    let (mut target, trusted) = server(2, password_only()).await;
    target.via = Some(gate.clone());

    cut(&first).await;

    assert!(!gate.is_lost());
    let again = Connection::open(&target, &trusted, &password()).await;
    assert!(again.is_ok());
}

#[tokio::test]
async fn a_lost_jump_host_that_asked_takes_the_line_behind_it_with_it() {
    // A server that is not limited to the password asks for a code.
    let asks = Server {
        forwards: true,
        ..Server::default()
    };
    let (gate, first) = jump_host(asks).await;
    let (mut target, trusted) = server(2, password_only()).await;
    target.via = Some(gate.clone());
    let opened = Line::open(target, trusted, password(), &Questions::nobody()).await;
    let (line, _) = opened.expect("login");
    assert!(!line.is_lost());

    cut(&first).await;

    assert!(gate.is_lost() && line.is_lost());
    let next = line.connection().await;
    assert!(matches!(next, Err(RemoteError::Disconnected)));
}

#[tokio::test]
async fn a_way_is_the_same_while_accounts_and_keys_are() {
    let (gate, first) = jump_host(forwarding()).await;
    let same = gate.clone();
    let (other, _) = jump_host(forwarding()).await;

    assert_eq!(gate, same);
    // Another port is another account.
    assert_ne!(gate, other);
    drop(first);
}

/// Waiting transfers only move to a new login that goes the same way.
#[tokio::test]
async fn another_way_to_the_same_server_takes_nothing_over() {
    let (gate, _) = jump_host(forwarding()).await;
    let (mut target, trusted) = server(2, password_only()).await;
    let nobody = Questions::nobody();
    let direct = Line::open(target.clone(), trusted.clone(), password(), &nobody).await;
    target.via = Some(gate);
    let behind = Line::open(target, trusted, password(), &nobody).await;

    let (direct, behind) = (direct.expect("login").0, behind.expect("login").0);

    assert!(behind.same_account(&behind));
    assert!(!behind.same_account(&direct));
}
