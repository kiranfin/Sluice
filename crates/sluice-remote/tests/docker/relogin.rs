//! A shared connection that is lost in the middle of an upload, against the `codes` server.

use std::{sync::Arc, time::Duration};

use secrecy::SecretString;
use sluice_core::Protocol;
use sluice_remote::{
    Connector, Control, NetworkConnector, Phase, Questions, RemoteFs, Target, ssh::Credential,
};
use tokio::time::timeout;

use crate::{
    codes::code,
    support::{Proxy, Sandbox, TempFolder, pattern},
    test_server,
};

const MEGABYTE: usize = 1024 * 1024;

/// Logs in with password and code, through the proxy.
async fn log_in(connector: &NetworkConnector, port: u16) -> Arc<dyn RemoteFs> {
    let target = Target {
        protocol: Protocol::Sftp,
        host: test_server::HOST.into(),
        port,
        user: test_server::USER.into(),
        via: None,
    };
    let key = connector.identify(target.clone(), None).await;
    let key = key.expect("test server is running");
    let password = SecretString::from(test_server::PASSWORD.to_owned());
    let (questions, mut asked) = Questions::channel();
    let credential = Credential::Password(password);
    let login = tokio::spawn(connector.connect(target, key, credential, questions));
    let (_, reply) = asked.next().await.expect("a question");
    reply.answer(vec![SecretString::from(code())]);
    login.await.expect("task").expect("login")
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn an_upload_waits_for_a_new_login_and_resumes() {
    // Well beyond the 8 MiB that a resumed upload writes again, so that resuming shows.
    let proxy = Proxy::before(test_server::CODES_PORT, 32 * MEGABYTE).await;
    let connector = NetworkConnector::new().expect("network threads");
    let old = log_in(&connector, proxy.port).await;
    let home = old.home().await.expect("home");
    let folder = home
        .join(&format!("sluice-it-{}", sluice_core::unique_id()))
        .expect("name");
    old.make_folder(folder.clone()).await.expect("folder");
    let local = TempFolder::new();
    let content = pattern(48 * MEGABYTE);
    let source = local.file("big.bin", &content);
    let to = folder.join("big.bin").expect("name");
    let control = Arc::new(Control::patient());
    let job = Sandbox::upload(&source, &to);
    let upload = tokio::spawn(old.transfer(job, Arc::clone(&control)));

    let waiting = async {
        while control.phase() != Phase::AwaitingLogin {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    timeout(Duration::from_secs(60), waiting)
        .await
        .expect("it waits for a login");
    assert!(proxy.has_cut() && old.login_is_lost());

    let before = control.moved();
    let new = log_in(&connector, proxy.port).await;
    old.adopt(new.as_ref());
    upload.await.expect("task").expect("upload");

    let listed = new.list(folder.clone()).await.expect("list");
    let names: Vec<_> = listed.iter().map(|entry| entry.name.as_str()).collect();
    assert_eq!(names, ["big.bin"], "no temporary file");
    assert_eq!(listed[0].size, content.len() as u64);
    let again = control.moved() - before;
    assert!(again < 40 * MEGABYTE as u64, "resumed, sent {again} bytes");
    new.delete(folder).await.expect("tidied up");
}
