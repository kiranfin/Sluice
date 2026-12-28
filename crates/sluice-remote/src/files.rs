//! [`RemoteFs`] for every protocol that offers [`Wire`]s.

use std::{any::Any, sync::Arc, time::Duration};

use secrecy::SecretString;
use sluice_core::{Entry, RemotePath, SearchQuestion, TerminalSize};
use tokio::runtime::Handle;

use crate::{
    Archiving, Control, Execution, Job, Listed, ModeJob, ModeReport, ModeRun, PackJob, Pending,
    Receipt, RemoteError, RemoteFs, Searching, Shell, UnpackJob, archive,
    browse::Browse,
    chmod, ops, search,
    ssh::root::{self, RootWord},
    transfer::{self, Pool},
    wire::{Dialer, Wire},
};

/// Starts `work` on the runtime; the result can be awaited from any executor.
pub(crate) fn run<T: Send + 'static>(
    runtime: &Handle,
    work: impl Future<Output = Result<T, RemoteError>> + Send + 'static,
) -> Pending<T> {
    let task = runtime.spawn(work);
    Box::pin(async move {
        task.await
            .unwrap_or_else(|error| Err(RemoteError::Protocol(error.to_string())))
    })
}

/// How often a session that found no room is tried again, and how long apart: closing
/// another one takes a moment on the server.
const ROOM_TRIES: u32 = 10;
const ROOM_PAUSE: Duration = Duration::from_millis(100);

/// A connected account: one session for browsing, more for transfers.
pub(crate) struct Files<D: Dialer> {
    runtime: Handle,
    browse: Arc<Browse<D::Wire>>,
    pool: Arc<Pool<D>>,
    /// The password for sudo, once the user has typed it.
    root: Arc<RootWord>,
}

impl<D: Dialer> Files<D> {
    pub(crate) fn new(runtime: Handle, browse: D::Wire, dialer: D) -> Self {
        Self {
            runtime,
            browse: Arc::new(Browse::new(browse)),
            pool: Arc::new(Pool::new(dialer)),
            root: Arc::default(),
        }
    }

    /// Runs `work` with the browsing connection.
    fn browsing<T: Send + 'static, F>(
        &self,
        work: impl FnOnce(Arc<D::Wire>) -> F + Send + 'static,
    ) -> Pending<T>
    where
        F: Future<Output = Result<T, RemoteError>> + Send + 'static,
    {
        let (browse, pool) = (Arc::clone(&self.browse), Arc::clone(&self.pool));
        let root = Arc::clone(&self.root);
        run(&self.runtime, async move {
            let done = async {
                let wire = browse.wire(pool.dialer().as_ref()).await?;
                let done = work(Arc::clone(&wire)).await;
                if matches!(done, Err(RemoteError::Disconnected)) {
                    browse.lost(&wire);
                }
                done
            };
            root.forget_if_broken(done.await)
        })
    }
}

impl<D: Dialer> RemoteFs for Files<D> {
    fn home(&self) -> Pending<RemotePath> {
        self.browsing(|wire| async move { wire.home().await })
    }

    fn list(&self, folder: RemotePath) -> Pending<Vec<Entry>> {
        self.browsing(|wire| async move { wire.list(&folder).await })
    }

    fn is_linked_folder(&self, folder: RemotePath) -> Pending<bool> {
        self.browsing(|wire| async move { wire.is_linked_folder(&folder).await })
    }

    fn make_folder(&self, folder: RemotePath) -> Pending<()> {
        self.browsing(|wire| async move { ops::make_folders(wire.as_ref(), &folder).await })
    }

    fn rename(&self, from: RemotePath, to: RemotePath) -> Pending<()> {
        self.browsing(|wire| async move { ops::rename_new(wire.as_ref(), &from, &to).await })
    }

    fn delete(&self, path: RemotePath) -> Pending<()> {
        self.browsing(|wire| async move { ops::remove(wire.as_ref(), &path).await })
    }

    fn set_permissions(&self, job: ModeJob, run: Arc<ModeRun>) -> Pending<ModeReport> {
        self.browsing(|wire| async move { chmod::change_modes(wire.as_ref(), &job, &run).await })
    }

    fn transfer(&self, job: Job, control: Arc<Control>) -> Pending<Receipt> {
        let pool = Arc::clone(&self.pool);
        let word = Arc::clone(&self.root);
        if !job.needs_root() {
            return run(&self.runtime, async move {
                word.forget_if_broken(transfer::transfer(&pool, job, &control).await)
            });
        }
        run(&self.runtime, async move {
            let open = || {
                let dialer = pool.dialer();
                let (job, word, control) = (job.clone(), word.clone(), control.clone());
                async move { root::transfer(dialer.ssh().await?, job, word, &control).await }
            };
            word.forget_if_broken(with_room(&pool, open).await)
        })
    }

    fn search(&self, folder: RemotePath, question: SearchQuestion) -> Searching {
        let (searching, events) = Searching::pair();
        let (pool, browse) = (Arc::clone(&self.pool), Arc::clone(&self.browse));
        self.runtime.spawn(async move {
            search::search(&pool, &browse, folder, question, events).await;
        });
        searching
    }

    fn list_archive(&self, folder: RemotePath, name: String) -> Pending<Listed> {
        let pool = Arc::clone(&self.pool);
        run(&self.runtime, async move {
            archive::list(&pool, folder, name).await
        })
    }

    fn unpack(&self, job: UnpackJob) -> Archiving {
        let (archiving, peer) = Archiving::pair();
        let pool = Arc::clone(&self.pool);
        self.runtime
            .spawn(async move { archive::unpack(&pool, job, peer).await });
        archiving
    }

    fn pack(&self, job: PackJob) -> Archiving {
        let (archiving, peer) = Archiving::pair();
        let pool = Arc::clone(&self.pool);
        self.runtime
            .spawn(async move { archive::pack(&pool, job, peer).await });
        archiving
    }

    fn root_password(&self, password: Option<SecretString>) -> bool {
        self.root.keep(password)
    }

    fn knows_root_password(&self) -> bool {
        self.root.holds()
    }

    fn follow_as_root(&self, path: RemotePath) -> Pending<Execution> {
        let pool = Arc::clone(&self.pool);
        let word = Arc::clone(&self.root);
        run(&self.runtime, async move {
            let open = || {
                let dialer = pool.dialer();
                let (path, word) = (path.clone(), word.clone());
                async move { dialer.ssh().await?.follow_as_root(&path, word).await }
            };
            with_room(&pool, open).await
        })
    }

    fn login_is_lost(&self) -> bool {
        self.pool.is_lost()
    }

    fn adopt(&self, newer: &dyn RemoteFs) {
        let newer: &dyn Any = newer;
        match newer.downcast_ref::<Self>() {
            Some(newer) => self.pool.take_over(&newer.pool),
            None => self.pool.leave(),
        }
    }

    fn shell(&self, size: TerminalSize, folder: Option<RemotePath>) -> Pending<Shell> {
        let pool = Arc::clone(&self.pool);
        run(&self.runtime, async move {
            let open = || {
                // Asked for again each time: a new login brings another dialer.
                let (dialer, folder) = (pool.dialer(), folder.clone());
                async move { dialer.shell(size, folder).await }
            };
            with_room(&pool, open).await
        })
    }

    fn execute(&self, line: String, folder: Option<RemotePath>) -> Pending<Execution> {
        let pool = Arc::clone(&self.pool);
        run(&self.runtime, async move {
            let open = || {
                let dialer = pool.dialer();
                let (line, folder) = (line.clone(), folder.clone());
                async move { dialer.execute(line, folder).await }
            };
            with_room(&pool, open).await
        })
    }

    fn follow(&self, path: RemotePath) -> Pending<Execution> {
        let pool = Arc::clone(&self.pool);
        run(&self.runtime, async move {
            let open = || {
                let (dialer, path) = (pool.dialer(), path.clone());
                async move { dialer.follow(path).await }
            };
            with_room(&pool, open).await
        })
    }
}

/// What needs a channel of its own, a shell or a command, for which sessions that only wait
/// for the next transfer make room.
pub(crate) async fn with_room<D: Dialer, T, F>(
    pool: &Pool<D>,
    open: impl Fn() -> F,
) -> Result<T, RemoteError>
where
    F: Future<Output = Result<T, RemoteError>>,
{
    let mut started = open().await;
    for _ in 0..ROOM_TRIES {
        if !matches!(started, Err(RemoteError::NoChannel)) {
            break;
        }
        pool.drop_idle();
        tokio::time::sleep(ROOM_PAUSE).await;
        started = open().await;
    }
    started
}
