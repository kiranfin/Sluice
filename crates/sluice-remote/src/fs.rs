//! The one interface for all protocols.

use std::{any::Any, future::Future, pin::Pin, sync::Arc};

use secrecy::SecretString;
use sluice_core::{Entry, HostKey, RemotePath, SearchQuestion, TerminalSize};

use crate::{
    Archiving, Control, Execution, Gate, Job, Listed, ModeJob, ModeReport, ModeRun, PackJob,
    Questions, Receipt, RemoteError, Searching, Shell, Target, UnpackJob,
    ssh::{Credential, HeldKey},
};

/// A network operation under way. It runs on its own and may be awaited anywhere.
pub type Pending<T> = Pin<Box<dyn Future<Output = Result<T, RemoteError>> + Send>>;

/// The files of a server.
pub trait RemoteFs: Any + Send + Sync {
    /// The folder the account starts in.
    fn home(&self) -> Pending<RemotePath>;

    /// Everything directly inside `folder`, in no particular order.
    fn list(&self, folder: RemotePath) -> Pending<Vec<Entry>>;

    /// Whether what is shown as `folder` is in truth a link to somewhere else, on a server
    /// whose listings do not say so.
    fn is_linked_folder(&self, _folder: RemotePath) -> Pending<bool> {
        Box::pin(std::future::ready(Ok(false)))
    }

    /// Creates `folder` and whatever is missing above it. An existing folder is fine.
    fn make_folder(&self, folder: RemotePath) -> Pending<()>;

    /// Gives a file or folder another name. Never replaces anything.
    fn rename(&self, from: RemotePath, to: RemotePath) -> Pending<()>;

    /// Changes rights. Links are left out.
    fn set_permissions(&self, job: ModeJob, run: Arc<ModeRun>) -> Pending<ModeReport>;

    /// Removes a file, or a folder with everything in it. Links are removed, not followed.
    fn delete(&self, path: RemotePath) -> Pending<()>;

    /// Copies one file over a session of its own. `control` shows the progress and stops
    /// it.
    fn transfer(&self, job: Job, control: Arc<Control>) -> Pending<Receipt>;

    /// Whether it waits for the user to log in again, because the connection that the login
    /// opened is gone.
    fn login_is_lost(&self) -> bool {
        false
    }

    /// Takes over the login of `newer`, a later connection for the same saved server, so
    /// that transfers which wait for one go on. If it leads to another account or another
    /// key, they fail instead.
    fn adopt(&self, _newer: &dyn RemoteFs) {}

    /// Starts the login shell of the account in a session of its own, in `folder` if one
    /// is given.
    fn shell(&self, size: TerminalSize, folder: Option<RemotePath>) -> Pending<Shell>;

    /// Runs one line in the login shell in a session of its own, in `folder` if one is given.
    /// Without a terminal and without input. FTP and FTPS cannot.
    fn execute(&self, line: String, folder: Option<RemotePath>) -> Pending<Execution>;

    /// Reads the last lines of a file and then what is added to it, until the input of the
    /// execution is closed. Says on the error output what happens to the file, in the words
    /// that `sluice_core::tail_note` reads. FTP and FTPS cannot.
    fn follow(&self, path: RemotePath) -> Pending<Execution>;

    /// Like [`RemoteFs::follow`], with `sudo`, for a file the account may not read.
    fn follow_as_root(&self, path: RemotePath) -> Pending<Execution>;

    /// Looks through `folder` and everything below it for what `question` asks. Without
    /// commands on the server, only names are looked at. Letting go of the result stops it.
    fn search(&self, folder: RemotePath, question: SearchQuestion) -> Searching;

    /// Lists what the archive `name` of `folder` holds and judges whether it may be
    /// unpacked. FTP and FTPS cannot.
    fn list_archive(&self, folder: RemotePath, name: String) -> Pending<Listed>;

    /// Unpacks an archive into a new folder beside it. Nothing is ever replaced.
    fn unpack(&self, job: UnpackJob) -> Archiving;

    /// Packs files and folders into a new archive beside them. Nothing is ever replaced.
    fn pack(&self, job: PackJob) -> Archiving;

    /// Keeps the password for `sudo` as long as this connection, or forgets it. `false` for
    /// one that `sudo` could not take.
    fn root_password(&self, password: Option<SecretString>) -> bool;

    /// Whether a password for `sudo` is kept.
    fn knows_root_password(&self) -> bool;
}

/// How a server proves that it is the one that is meant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Identity {
    /// Plain FTP proves nothing and protects nothing.
    Unprotected,
    /// A certificate that Windows trusts for this name.
    Certified,
    /// A key or certificate that only the user can judge.
    Key(HostKey),
}

/// Opens connections.
pub trait Connector: Send + Sync {
    /// What the server identifies itself with, read without logging in. `known` is the
    /// trusted key, so that a server with several keys shows the same one again.
    fn identify(&self, target: Target, known: Option<HostKey>) -> Pending<Identity>;

    /// Logs in to a jump host, only one that proves to have the key `trusted`, and returns
    /// the way through it. SFTP only.
    fn enter(
        &self,
        target: Target,
        trusted: HostKey,
        credential: Credential,
        questions: Questions,
    ) -> Pending<Gate>;

    /// The keys of the SSH agents that run on this PC.
    fn agent_keys(&self) -> Pending<Vec<HeldKey>>;

    /// Connects and logs in, but only to a server that proves to be `trusted`. What the
    /// server asks beyond `credential` goes to `questions`.
    fn connect(
        &self,
        target: Target,
        trusted: Identity,
        credential: Credential,
        questions: Questions,
    ) -> Pending<Arc<dyn RemoteFs>>;
}
