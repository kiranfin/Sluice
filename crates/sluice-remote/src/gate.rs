//! A jump host that has been logged in to, and the way through it.

use std::{fmt, sync::Arc};

use sluice_core::HostKey;
use tokio::io::{AsyncRead, AsyncWrite};

use crate::{Pending, Target};

/// A byte stream to a server.
pub trait Stream: AsyncRead + AsyncWrite + Send + Unpin {}

impl<T: AsyncRead + AsyncWrite + Send + Unpin> Stream for T {}

/// What a [`Gate`] leads through. The connector of the app implements it, and tests can.
pub trait Passage: Send + Sync {
    /// The account on the jump host, and the key it proved itself with.
    fn account(&self) -> (&Target, &HostKey);

    /// Whether only a new login of the user gets through again.
    fn is_lost(&self) -> bool;

    /// A stream from the jump host to `host` and `port`.
    fn open(&self, host: String, port: u16) -> Pending<Box<dyn Stream>>;
}

/// The way through a jump host. Everything behind it shares the one login.
#[derive(Clone)]
pub struct Gate(Arc<dyn Passage>);

impl Gate {
    /// A way through `passage`.
    #[must_use]
    pub fn new(passage: impl Passage + 'static) -> Self {
        Self(Arc::new(passage))
    }

    /// Whether only a new login of the user gets through again.
    #[must_use]
    pub fn is_lost(&self) -> bool {
        self.0.is_lost()
    }

    pub(crate) fn open(&self, host: &str, port: u16) -> Pending<Box<dyn Stream>> {
        self.0.open(host.to_owned(), port)
    }
}

/// Two ways are the same if they lead through the same accounts with the same keys.
impl PartialEq for Gate {
    fn eq(&self, other: &Self) -> bool {
        self.0.account() == other.0.account()
    }
}

impl Eq for Gate {}

impl fmt::Debug for Gate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("Gate")
            .field(self.0.account().0)
            .finish()
    }
}
