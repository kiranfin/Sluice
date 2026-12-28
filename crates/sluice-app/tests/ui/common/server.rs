//! An invented server that lives in memory.

use std::{
    any::Any,
    collections::{BTreeMap, HashSet},
    fs,
    future::poll_fn,
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    task::{Poll, Waker},
    time::{Duration, UNIX_EPOCH},
};

use secrecy::{ExposeSecret as _, SecretString};
use sluice_core::{Entry, RemotePath, Replaced, SearchQuestion, Stamp, TerminalSize};
use sluice_remote::{
    Archiving, Control, DirectWrite, Execution, Job, Keep, Listed, ModeJob, ModeReport, ModeRun,
    PackJob, Pending, Phase, Receipt, RemoteError, RemoteFs, Replace, Searching, Shell, Unkept,
    UnpackJob, Writing,
};

use super::sudo::{Sudo, Word};
use super::{
    archives::Archives, follows::Follows, login::FakeLogin, runs::Runs, searches::Searches,
    shells::Shells,
};

/// When the seeded files were last changed.
pub const SEEDED: i64 = 1_790_000_000;

#[derive(Clone, Copy)]
pub struct Node {
    pub folder: bool,
    pub size: u64,
    pub modified: i64,
    pub mode: u32,
    pub link: bool,
}

impl Node {
    pub fn folder() -> Self {
        Self {
            folder: true,
            size: 0,
            modified: SEEDED,
            mode: 0o755,
            link: false,
        }
    }

    fn file(size: u64, modified: i64) -> Self {
        Self {
            folder: false,
            size,
            modified,
            mode: 0o644,
            link: false,
        }
    }
}

/// Lets a test decide when held transfers end.
#[derive(Default)]
struct Gate {
    open: bool,
    waiting: Vec<Waker>,
}

/// `/srv` holds a folder, a file and a hidden file; the folder holds one file.
pub struct FakeServer {
    nodes: Mutex<BTreeMap<String, Node>>,
    /// What files hold that were written or uploaded; the others are filled with `x`.
    contents: Mutex<BTreeMap<String, Vec<u8>>>,
    /// The server knows no command to change rights.
    pub no_chmod: AtomicBool,
    /// Names whose transfers and changes of rights are refused.
    pub refused: Mutex<HashSet<String>>,
    /// Uploaded files get the server's time instead of the source's.
    pub forgets_times: AtomicBool,
    /// Transfers fail as if the connection were gone.
    pub lost: AtomicBool,
    /// How often the logins that were open have been taken away.
    pub drops: AtomicUsize,
    /// Uploads only work when they write into the file itself.
    pub direct_only: AtomicBool,
    /// Transfers do not end before [`FakeServer::release`].
    pub held: AtomicBool,
    /// Keeps transfers waiting for their turn, before they read anything.
    pub queued: AtomicBool,
    /// Listings do not end before [`FakeServer::release`].
    pub slow_lists: AtomicBool,
    /// Listings fail as if the connection were gone.
    pub lists_fail: AtomicBool,
    /// How many renames still work before the connection is gone.
    pub renames_left: AtomicUsize,
    /// How many transfers have copied a file.
    pub copies: AtomicUsize,
    /// Logins do not end before [`FakeServer::release`].
    pub slow_login: AtomicBool,
    pub shells: Shells,
    pub runs: Runs,
    pub follows: Follows,
    pub searches: Searches,
    pub archives: Archives,
    pub sudo: Sudo,
    /// Of every transfer that started, so that a test can let bytes move.
    controls: Mutex<Vec<Arc<Control>>>,
    gate: Mutex<Gate>,
}

impl Default for FakeServer {
    fn default() -> Self {
        let server = Self {
            nodes: Mutex::default(),
            contents: Mutex::default(),
            no_chmod: AtomicBool::new(false),
            refused: Mutex::default(),
            forgets_times: AtomicBool::new(false),
            lost: AtomicBool::new(false),
            drops: AtomicUsize::new(0),
            direct_only: AtomicBool::new(false),
            held: AtomicBool::new(false),
            queued: AtomicBool::new(false),
            slow_lists: AtomicBool::new(false),
            lists_fail: AtomicBool::new(false),
            renames_left: AtomicUsize::new(usize::MAX),
            copies: AtomicUsize::new(0),
            slow_login: AtomicBool::new(false),
            shells: Shells::default(),
            runs: Runs::default(),
            follows: Follows::default(),
            searches: Searches::default(),
            archives: Archives::default(),
            sudo: Sudo::default(),
            controls: Mutex::default(),
            gate: Mutex::default(),
        };
        server.put("/srv", Node::folder());
        server.put("/srv/assets", Node::folder());
        server.put("/srv/assets/logo.svg", Node::file(100, SEEDED));
        server.put("/srv/index.html", Node::file(100, SEEDED));
        server.put("/srv/.env", Node::file(100, SEEDED));
        server
    }
}

impl FakeServer {
    /// How many transfers have started, downloads too.
    pub fn transfers(&self) -> usize {
        self.controls.lock().unwrap().len()
    }

    /// Counts bytes as copied by every transfer that started.
    pub fn advance(&self, bytes: usize) {
        for control in self.controls.lock().unwrap().iter() {
            control.advance(bytes);
        }
    }

    pub fn put(&self, path: &str, node: Node) {
        self.nodes.lock().unwrap().insert(path.to_owned(), node);
    }

    pub fn all_nodes(&self) -> Vec<(String, Node)> {
        let nodes = self.nodes.lock().unwrap();
        nodes
            .iter()
            .map(|(path, node)| (path.clone(), *node))
            .collect()
    }

    pub fn node(&self, path: &str) -> Option<Node> {
        self.nodes.lock().unwrap().get(path).copied()
    }

    pub fn size(&self, path: &str) -> Option<u64> {
        self.node(path).map(|node| node.size)
    }

    /// A file with this content.
    pub fn write(&self, path: &str, content: &[u8]) {
        let size = content.len() as u64;
        self.put(path, Node::file(size, SEEDED));
        let mut contents = self.contents.lock().unwrap();
        contents.insert(path.to_owned(), content.to_vec());
    }

    /// What the file holds.
    pub fn content(&self, path: &str) -> Vec<u8> {
        let known = self.contents.lock().unwrap().get(path).cloned();
        known.unwrap_or_else(|| {
            let size = self.size(path).unwrap();
            vec![b'x'; usize::try_from(size).unwrap()]
        })
    }

    /// Takes away every login there is, as a server does that was restarted.
    pub fn drop_logins(&self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }

    /// A file that only this server has.
    pub fn add_file(&self, path: &str) {
        self.put(path, Node::file(100, SEEDED));
    }

    /// Pretends someone else changed a file long after everything on this PC.
    pub fn touch_later(&self, path: &str) {
        self.put(path, Node::file(100, 4_000_000_000));
    }

    pub fn release(&self) {
        let mut gate = self.gate.lock().unwrap();
        gate.open = true;
        gate.waiting.drain(..).for_each(Waker::wake);
    }

    /// Stops here while `held` is set, until [`FakeServer::release`].
    pub async fn wait_if(&self, held: &AtomicBool) {
        if !held.load(Ordering::Relaxed) {
            return;
        }
        poll_fn(|context| {
            let mut gate = self.gate.lock().unwrap();
            if gate.open {
                return Poll::Ready(());
            }
            gate.waiting.push(context.waker().clone());
            Poll::Pending
        })
        .await;
    }

    fn list(&self, folder: &str) -> Result<Vec<Entry>, RemoteError> {
        let nodes = self.nodes.lock().unwrap();
        if !nodes.get(folder).is_some_and(|node| node.folder) {
            return Err(RemoteError::NotFound);
        }
        let prefix = format!("{folder}/");
        let below = nodes.iter().filter_map(|(path, node)| {
            let name = path.strip_prefix(&prefix)?;
            (!name.contains('/')).then(|| {
                let mut entry = if node.folder {
                    Entry::folder(name)
                } else {
                    Entry::file(name, node.size, Some(node.modified))
                };
                entry.hidden = name.starts_with('.');
                entry.link = node.link;
                entry.permissions = Some(node.mode);
                entry
            })
        });
        Ok(below.collect())
    }

    fn remove(&self, path: &str) {
        let inside = format!("{path}/");
        self.nodes
            .lock()
            .unwrap()
            .retain(|known, _| known != path && !known.starts_with(&inside));
    }

    fn rename(&self, from: &str, to: &str) -> Result<(), RemoteError> {
        if self.node(to).is_some() {
            return Err(RemoteError::AlreadyExists);
        }
        let node = self.node(from).ok_or(RemoteError::NotFound)?;
        let content = self.contents.lock().unwrap().remove(from);
        self.remove(from);
        self.put(to, node);
        if let Some(content) = content {
            self.contents.lock().unwrap().insert(to.to_owned(), content);
        }
        Ok(())
    }

    /// Saves the file that is about to be replaced, as the real transfer does.
    fn keep(&self, keep: &Keep, to: &RemotePath) -> Result<Option<Unkept>, RemoteError> {
        let Some(old) = self.node(to.as_str()) else {
            return Ok(None);
        };
        if old.size > keep.rules.largest() {
            return Ok(Some(Unkept::TooLarge(keep.rules.largest_mb)));
        }
        let no_room = |error: std::io::Error| RemoteError::NoVersion(error.to_string());
        let draft = keep.vault.draft().map_err(no_room)?;
        fs::write(draft.path(), self.content(to.as_str())).map_err(no_room)?;
        let replaced = Replaced {
            server: &keep.server,
            path: to.as_str(),
            modified: Some(old.modified),
        };
        keep.vault
            .keep(&draft, replaced, keep.rules)
            .map_err(no_room)?;
        Ok(None)
    }

    /// Takes over the source of an upload that nothing stands against.
    fn store(&self, from: &Path, to: &str, read: u64) -> Receipt {
        // Like the real transfer, the server keeps the time of the source.
        let metadata = fs::metadata(from).unwrap();
        let since = metadata.modified().unwrap().duration_since(UNIX_EPOCH);
        let modified = i64::try_from(since.unwrap().as_secs()).unwrap();
        let kept = if self.forgets_times.load(Ordering::Relaxed) {
            SEEDED
        } else {
            modified
        };
        self.put(to, Node::file(read, kept));
        let content = fs::read(from).unwrap();
        let mut contents = self.contents.lock().unwrap();
        contents.insert(to.to_owned(), content);
        self.copies.fetch_add(1, Ordering::Relaxed);
        receipt(read, modified, kept)
    }

    /// `read` is the size the source had when the copy began.
    fn copy(&self, job: &Job, read: u64, control: &Control) -> Result<Receipt, RemoteError> {
        let path = match job {
            Job::Upload { to, .. } => to,
            Job::Download { from, .. } => from,
        };
        if control.is_cancelled() {
            return Err(RemoteError::Cancelled);
        }
        if self.lost.load(Ordering::Relaxed) {
            return Err(RemoteError::Disconnected);
        }
        let name = path.name();
        if self.refused.lock().unwrap().contains(name) {
            return Err(RemoteError::PermissionDenied);
        }
        match job {
            Job::Upload {
                from,
                to,
                writing,
                replace,
                keep,
            } => {
                let found = self.node(to.as_str()).map(|node| Stamp {
                    size: node.size,
                    modified: Some(node.modified),
                });
                let allowed = match replace {
                    Replace::Any => true,
                    Replace::Only(expected) => found == Some(*expected),
                    Replace::Nothing => found.is_none(),
                };
                if !allowed {
                    return Err(RemoteError::Changed(found));
                }
                if self.direct_only.load(Ordering::Relaxed) && *writing == Writing::Beside {
                    return Err(RemoteError::NeedsDirectWrite(DirectWrite::ClosedFolder));
                }
                let unkept = keep.as_ref().map(|keep| self.keep(keep, to));
                let unkept = unkept.transpose()?.flatten();
                Ok(Receipt {
                    unkept,
                    ..self.store(from, to.as_str(), read)
                })
            }
            Job::Download { from, to, .. } => {
                let node = self.node(from.as_str()).ok_or(RemoteError::NotFound)?;
                fs::write(to, self.content(from.as_str())).unwrap();
                // Like the real transfer, the copy keeps the time of the server.
                let seconds = u64::try_from(node.modified).unwrap();
                let file = fs::File::options().write(true).open(to).unwrap();
                file.set_modified(UNIX_EPOCH + Duration::from_secs(seconds))
                    .unwrap();
                Ok(receipt(node.size, node.modified, node.modified))
            }
        }
    }
}

fn receipt(size: u64, here: i64, there: i64) -> Receipt {
    let stamp = |modified| Stamp {
        size,
        modified: Some(modified),
    };
    Receipt {
        local: stamp(here),
        server: stamp(there),
        unkept: None,
    }
}

/// A connection to a [`FakeServer`].
pub struct FakeFiles {
    pub server: Arc<FakeServer>,
    pub login: Arc<FakeLogin>,
    /// The password for `sudo` this connection keeps.
    pub root: Word,
}

impl RemoteFs for FakeFiles {
    fn home(&self) -> Pending<RemotePath> {
        Box::pin(async { Ok(RemotePath::parse("/srv")) })
    }

    fn list(&self, folder: RemotePath) -> Pending<Vec<Entry>> {
        let server = self.server.clone();
        Box::pin(async move {
            server.wait_if(&server.slow_lists).await;
            if server.lists_fail.load(Ordering::Relaxed) {
                return Err(RemoteError::Disconnected);
            }
            server.list(folder.as_str())
        })
    }

    fn make_folder(&self, folder: RemotePath) -> Pending<()> {
        let server = self.server.clone();
        // Like the real connections, this creates the folders above it, too.
        Box::pin(async move {
            let mut current = Some(folder);
            while let Some(folder) = current {
                if server.node(folder.as_str()).is_none() {
                    server.put(folder.as_str(), Node::folder());
                }
                current = folder.parent().filter(|parent| parent.parent().is_some());
            }
            Ok(())
        })
    }

    fn rename(&self, from: RemotePath, to: RemotePath) -> Pending<()> {
        let server = self.server.clone();
        Box::pin(async move {
            let left = &server.renames_left;
            left.try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                left.checked_sub(1)
            })
            .map_err(|_| RemoteError::Disconnected)?;
            server.rename(from.as_str(), to.as_str())
        })
    }

    fn delete(&self, path: RemotePath) -> Pending<()> {
        let server = self.server.clone();
        Box::pin(async move {
            server.remove(path.as_str());
            Ok(())
        })
    }

    fn set_permissions(&self, job: ModeJob, run: Arc<ModeRun>) -> Pending<ModeReport> {
        let server = self.server.clone();
        Box::pin(async move { server.change_modes(&job, &run) })
    }

    fn login_is_lost(&self) -> bool {
        self.login.is_lost(&self.server)
    }

    fn adopt(&self, newer: &dyn RemoteFs) {
        let newer: &dyn Any = newer;
        if let Some(newer) = newer.downcast_ref::<Self>() {
            self.login.take_over(&newer.login, &self.server);
        }
    }

    fn transfer(&self, job: Job, control: Arc<Control>) -> Pending<Receipt> {
        let server = self.server.clone();
        let login = self.login.clone();
        let root = self.root.clone();
        Box::pin(async move {
            server.wait_if(&server.queued).await;
            control.enter(Phase::Running);
            server.controls.lock().unwrap().push(Arc::clone(&control));
            let read = match &job {
                Job::Upload { from, .. } => fs::metadata(from).map_or(0, |file| file.len()),
                Job::Download { .. } => 0,
            };
            server.wait_if(&server.held).await;
            login.wait(&server, &control).await?;
            server.sudo.check(&job, &root)?;
            server.copy(&job, read, &control)
        })
    }

    fn shell(&self, size: TerminalSize, folder: Option<RemotePath>) -> Pending<Shell> {
        let server = self.server.clone();
        Box::pin(async move { server.shells.open(size, folder) })
    }

    fn execute(&self, line: String, folder: Option<RemotePath>) -> Pending<Execution> {
        let server = self.server.clone();
        Box::pin(async move { server.runs.execute(line, folder) })
    }

    fn search(&self, folder: RemotePath, question: SearchQuestion) -> Searching {
        self.server.searches.search(&folder, question)
    }

    fn list_archive(&self, _: RemotePath, name: String) -> Pending<Listed> {
        let server = self.server.clone();
        Box::pin(async move { Ok(server.archives.list(&name)) })
    }

    fn unpack(&self, job: UnpackJob) -> Archiving {
        self.server.archives.unpack(job)
    }

    fn pack(&self, job: PackJob) -> Archiving {
        self.server.archives.pack(job)
    }

    fn follow(&self, path: RemotePath) -> Pending<Execution> {
        let server = self.server.clone();
        Box::pin(async move { Ok(server.follows.follow(&path)) })
    }

    fn follow_as_root(&self, path: RemotePath) -> Pending<Execution> {
        let server = self.server.clone();
        let root = self.root.clone();
        Box::pin(async move {
            server.sudo.enter(&root)?;
            Ok(server.follows.follow(&path))
        })
    }

    fn root_password(&self, password: Option<SecretString>) -> bool {
        let typed = password.map(|password| password.expose_secret().to_owned());
        *self.root.lock().unwrap() = typed;
        true
    }

    fn knows_root_password(&self) -> bool {
        self.root.lock().unwrap().is_some()
    }
}
