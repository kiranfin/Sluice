//! SFTP behind the [`Wire`](crate::wire::Wire) interface.

mod wire;

pub(crate) use wire::SftpDialer;
