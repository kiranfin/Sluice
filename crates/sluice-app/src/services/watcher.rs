//! Watching folders of this PC for what is saved in them.

use std::{
    any::Any,
    collections::HashMap,
    future::poll_fn,
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    task::{Poll, Waker},
};

use notify::{Event, EventKind, RecursiveMode, Watcher as _, event::ModifyKind};

/// What has happened in watched folders since the last look.
#[derive(Debug, Default)]
pub struct Noticed {
    /// What was touched, and whether it appeared under its name: created or moved there.
    pub paths: HashMap<PathBuf, bool>,
    /// The system has dropped reports.
    pub lost: bool,
    /// No further reports will come.
    pub broken: bool,
}

impl Noticed {
    /// Whether there is nothing to look at.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.paths.is_empty() && !self.lost && !self.broken
    }

    /// Takes in what was noticed later.
    pub fn add(&mut self, later: Self) {
        for (path, appeared) in later.paths {
            *self.paths.entry(path).or_default() |= appeared;
        }
        self.lost |= later.lost;
        self.broken |= later.broken;
    }
}

/// Carries reports from the thread that watches to the app.
#[derive(Clone, Default)]
pub struct Changes(Arc<Mutex<Inbox>>);

#[derive(Default)]
struct Inbox {
    noticed: Noticed,
    waiting: Option<Waker>,
}

impl Changes {
    /// Something happened to `path`.
    pub fn touched(&self, path: PathBuf, appeared: bool) {
        self.note(|noticed| *noticed.paths.entry(path).or_default() |= appeared);
    }

    /// Reports were dropped.
    pub fn lost(&self) {
        self.note(|noticed| noticed.lost = true);
    }

    /// The watching has ended.
    pub fn broken(&self) {
        self.note(|noticed| noticed.broken = true);
    }

    /// Waits until there is something to look at, and takes it.
    pub async fn next(&self) -> Noticed {
        poll_fn(|context| {
            let mut inbox = self.inbox();
            if inbox.noticed.is_empty() {
                inbox.waiting = Some(context.waker().clone());
                return Poll::Pending;
            }
            Poll::Ready(std::mem::take(&mut inbox.noticed))
        })
        .await
    }

    fn note(&self, add: impl FnOnce(&mut Noticed)) {
        let waiting = {
            let mut inbox = self.inbox();
            add(&mut inbox.noticed);
            inbox.waiting.take()
        };
        if let Some(waiting) = waiting {
            waiting.wake();
        }
    }

    /// A panic while the lock was held leaves nothing half done that would matter.
    fn inbox(&self) -> MutexGuard<'_, Inbox> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Watches folders of this PC.
pub trait FolderWatcher: Send + Sync {
    /// Reports what happens in `folders` and below to `changes`, until the returned guard is
    /// dropped.
    ///
    /// # Errors
    ///
    /// Says why a folder cannot be watched.
    fn watch(&self, folders: &[PathBuf], changes: Changes) -> Result<Box<dyn Any + Send>, String>;
}

/// The reports of Windows.
pub struct DiskWatcher;

impl FolderWatcher for DiskWatcher {
    fn watch(&self, folders: &[PathBuf], changes: Changes) -> Result<Box<dyn Any + Send>, String> {
        let report = move |event| report(&changes, event);
        let mut watcher = notify::recommended_watcher(report).map_err(|error| error.to_string())?;
        for folder in folders {
            let added = watcher.watch(folder, RecursiveMode::Recursive);
            added.map_err(|error| error.to_string())?;
        }
        Ok(Box::new(watcher))
    }
}

fn report(changes: &Changes, event: notify::Result<Event>) {
    match event {
        Ok(event) if event.need_rescan() => changes.lost(),
        Ok(event) => {
            let appeared = matches!(
                event.kind,
                EventKind::Create(_) | EventKind::Modify(ModifyKind::Name(_))
            );
            for path in event.paths {
                changes.touched(path, appeared);
            }
        }
        Err(error) => {
            tracing::warn!(%error, "watching failed");
            changes.broken();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::Path,
        pin::pin,
        task::Context,
        thread,
        time::{Duration, Instant},
    };

    use super::*;

    /// Collects reports until `done` holds, or for five seconds.
    fn collect(changes: &Changes, done: impl Fn(&Noticed) -> bool) -> Noticed {
        let until = Instant::now() + Duration::from_secs(5);
        let mut all = Noticed::default();
        let mut context = Context::from_waker(Waker::noop());
        while !done(&all) && Instant::now() < until {
            match pin!(changes.next()).poll(&mut context) {
                Poll::Ready(more) => all.add(more),
                Poll::Pending => thread::sleep(Duration::from_millis(20)),
            }
        }
        all
    }

    /// Windows reports what is saved by writing beside the file and renaming it over, under
    /// the folder as it was named.
    #[test]
    fn a_file_written_beside_and_renamed_is_reported() {
        let folder = std::env::temp_dir().join(format!("sluice-watch-{}", std::process::id()));
        fs::create_dir_all(folder.join("deep")).unwrap();
        let file = folder.join("deep").join("index.html");
        fs::write(&file, "old").unwrap();
        let changes = Changes::default();
        let watch = DiskWatcher
            .watch(std::slice::from_ref(&folder), changes.clone())
            .unwrap();

        let beside = folder.join("deep").join("index.html.tmp");
        fs::write(&beside, "new").unwrap();
        fs::rename(&beside, &file).unwrap();

        let seen = |noticed: &Noticed, path: &Path| noticed.paths.get(path) == Some(&true);
        let noticed = collect(&changes, |noticed| seen(noticed, &file));
        assert!(seen(&noticed, &file), "{:?}", noticed.paths);
        drop(watch);
        fs::remove_dir_all(&folder).unwrap();
    }
}
