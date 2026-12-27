//! An SSH server inside the test, for logins that need no Docker.

use std::{
    borrow::Cow,
    sync::{Arc, Mutex},
    time::Duration,
};

use russh::keys::{HashAlg, PrivateKey};
use russh::server::{self, Auth, Msg, PublicKeyOffer, Response, Session, VerifiedPublicKey};
use russh::{Channel, ChannelId, ChannelOpenFailure, MethodKind, MethodSet};
use tokio::io::copy_bidirectional;
use tokio::net::{TcpListener, TcpStream};

/// The password of the account.
pub(super) const PASSWORD: &str = "made up";

/// A server that takes some keys and may ask for a code afterwards.
#[derive(Clone, Default)]
pub(super) struct Server {
    /// It offers the password alone, and takes [`PASSWORD`].
    pub(super) password_only: bool,
    pub(super) takes: Vec<String>,
    pub(super) then_code: bool,
    /// Lets connections go through it, as a jump host does.
    pub(super) forwards: bool,
    pub(super) offered: Arc<Mutex<Vec<String>>>,
    /// The channel of the program that runs, set by the request for it.
    pub(super) program: Option<ChannelId>,
}

#[expect(clippy::unused_async_trait_impl, reason = "the trait asks for futures")]
impl server::Handler for Server {
    type Error = russh::Error;

    async fn auth_password(&mut self, _: &str, password: &str) -> Result<Auth, Self::Error> {
        Ok(if password == PASSWORD {
            Auth::Accept
        } else {
            Auth::reject()
        })
    }

    async fn auth_publickey_offered(
        &mut self,
        _: &str,
        offer: PublicKeyOffer<'_>,
    ) -> Result<Auth, Self::Error> {
        let offered = offer.public_key.fingerprint(HashAlg::Sha256).to_string();
        let takes = self.takes.contains(&offered);
        self.offered.lock().expect("no panic").push(offered);
        Ok(if takes { Auth::Accept } else { Auth::reject() })
    }

    async fn auth_publickey(
        &mut self,
        _: &str,
        _: VerifiedPublicKey<'_>,
    ) -> Result<Auth, Self::Error> {
        if !self.then_code {
            return Ok(Auth::Accept);
        }
        let next = MethodSet::from(&[MethodKind::KeyboardInteractive][..]);
        Ok(Auth::Reject {
            proceed_with_methods: Some(next),
            partial_success: true,
        })
    }

    async fn channel_open_session(
        &mut self,
        _: Channel<Msg>,
        reply: server::ChannelOpenHandle,
        _: &mut Session,
    ) -> Result<(), Self::Error> {
        reply.accept().await;
        Ok(())
    }

    /// Every program writes the marker `M` to both outputs and then what it reads.
    async fn exec_request(
        &mut self,
        channel: ChannelId,
        _: &[u8],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        self.program = Some(channel);
        session.channel_success(channel)?;
        session.data(channel, "M\n")?;
        session.extended_data(channel, 1, "M\n")
    }

    async fn data(
        &mut self,
        channel: ChannelId,
        data: &[u8],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        // What goes through a jump host comes this way too.
        if self.program != Some(channel) {
            return Ok(());
        }
        session.data(channel, data.to_vec())
    }

    async fn channel_eof(
        &mut self,
        channel: ChannelId,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        if self.program != Some(channel) {
            return Ok(());
        }
        session.exit_status_request(channel, 0)?;
        session.eof(channel)?;
        session.close(channel)
    }

    async fn channel_open_direct_tcpip(
        &mut self,
        channel: Channel<Msg>,
        host: &str,
        port: u32,
        _: &str,
        _: u32,
        reply: server::ChannelOpenHandle,
        _: &mut Session,
    ) -> Result<(), Self::Error> {
        if !self.forwards {
            reply
                .reject(ChannelOpenFailure::AdministrativelyProhibited)
                .await;
            return Ok(());
        }
        let port = u16::try_from(port).unwrap_or_default();
        let Ok(mut onward) = TcpStream::connect((host, port)).await else {
            reply.reject(ChannelOpenFailure::ConnectFailed).await;
            return Ok(());
        };
        reply.accept().await;
        tokio::spawn(async move {
            // How the connection ends does not matter here.
            copy_bidirectional(&mut channel.into_stream(), &mut onward)
                .await
                .ok();
        });
        Ok(())
    }

    async fn auth_keyboard_interactive<'a>(
        &'a mut self,
        _: &str,
        _: &str,
        response: Option<Response<'a>>,
    ) -> Result<Auth, Self::Error> {
        if response.is_some() {
            return Ok(Auth::Accept);
        }
        Ok(Auth::Partial {
            name: Cow::Borrowed(""),
            instructions: Cow::Borrowed(""),
            prompts: Cow::Owned(vec![(Cow::Borrowed("Verification code:"), false)]),
        })
    }
}

/// Serves connections, proving itself with `host_key`, and returns the port for them.
pub(super) async fn serve(handler: Server, host_key: PrivateKey) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let port = listener.local_addr().expect("its address").port();
    let methods: &[MethodKind] = if handler.password_only {
        &[MethodKind::Password]
    } else {
        &[MethodKind::PublicKey, MethodKind::KeyboardInteractive]
    };
    let config = Arc::new(server::Config {
        keys: vec![host_key],
        methods: MethodSet::from(methods),
        auth_rejection_time: Duration::ZERO,
        auth_rejection_time_initial: Some(Duration::ZERO),
        ..server::Config::default()
    });
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let (config, handler) = (Arc::clone(&config), handler.clone());
            tokio::spawn(async move {
                if let Ok(session) = server::run_stream(config, stream, handler).await {
                    // How the connection ends does not matter here.
                    session.await.ok();
                }
            });
        }
    });
    port
}
