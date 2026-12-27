//! Getting two versions of a file and turning them into what is shown.

mod patch;

use std::{fs, io, path::PathBuf, sync::Arc};

use gpui_kit::{AsyncApp, SharedString};
use sluice_core::{CONTRAST_LIMIT, Contrast, Language, Note, RemotePath, Stamp};
use sluice_remote::{Control, Job, RemoteError, RemoteFs};

use super::edits::Workspace;
pub use patch::Patches;

/// Where one version comes from.
#[derive(Clone)]
pub enum Origin {
    /// A file on a server.
    Server(Arc<dyn RemoteFs>, RemotePath),
    /// A file on a server that only `sudo` may read.
    Rooted(Arc<dyn RemoteFs>, RemotePath),
    /// A file on this PC.
    Local(PathBuf),
}

/// One of the two versions.
#[derive(Clone)]
pub struct Version {
    /// Where the user knows it to be, such as "Dieser PC" or the name of the server.
    pub title: SharedString,
    /// Size and time, as far as they are known.
    pub stamp: Option<Stamp>,
    /// Where it is read from.
    pub source: Origin,
}

/// Two versions of a file, to be shown one against the other.
#[derive(Clone)]
pub struct Versions {
    /// File name.
    pub name: String,
    /// The folder, behind the name.
    pub place: SharedString,
    /// What is replaced, on the left.
    pub old: Version,
    /// What would replace it, on the right.
    pub new: Version,
}

/// What there is to show of two versions.
pub enum Difference {
    /// One of them is beyond the size that is compared.
    TooLarge,
    /// Byte for byte the same.
    Same,
    /// At least one of them is not text.
    NotText,
    /// The same text, stored differently.
    Stored(Vec<Note>),
    /// Lines differ.
    Lines {
        /// The differences as patches.
        patches: Box<Patches>,
        /// What differs besides.
        notes: Vec<Note>,
        /// The syntax the lines are colored as.
        syntax: Option<&'static str>,
    },
}

/// Why the two could not be read.
#[derive(Debug, thiserror::Error)]
pub enum Unread {
    /// The server did not hand out the file.
    #[error(transparent)]
    Server(#[from] RemoteError),
    /// This PC could not read or keep it.
    #[error(transparent)]
    Local(#[from] io::Error),
}

/// The folder a server file is fetched into. It goes away with the copy, also when the
/// comparison is given up half way.
struct Scratch(Option<Workspace>);

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Some(folder) = self.0.take() {
            // What cannot be removed now is removed at the next start.
            folder.remove();
        }
    }
}

/// The content of a file, or `None` if it is larger than `most`. `known` is its size if that
/// is known already, so that such a file is not even fetched. A server file is fetched into a
/// folder of its own in `data`, which is gone again afterwards.
pub(super) async fn content(
    source: &Origin,
    known: Option<u64>,
    most: u64,
    data: &std::path::Path,
    control: &Arc<Control>,
    cx: &mut AsyncApp,
) -> Result<Option<Vec<u8>>, Unread> {
    if known.is_some_and(|size| size > most) {
        return Ok(None);
    }
    let (path, scratch) = match source {
        Origin::Local(path) => (path.clone(), None),
        Origin::Server(files, remote) | Origin::Rooted(files, remote) => {
            let folder = Workspace::create(data)?;
            let to = folder.path("server");
            let scratch = Scratch(Some(folder));
            let job = Job::Download {
                from: remote.clone(),
                to: to.clone(),
                root: matches!(source, Origin::Rooted(..)),
            };
            files.transfer(job, Arc::clone(control)).await?;
            (to, Some(scratch))
        }
    };
    let read = cx.background_executor().spawn(async move {
        let size = fs::metadata(&path)?.len();
        let content = (size <= most).then(|| fs::read(&path)).transpose();
        drop(scratch);
        content
    });
    Ok(read.await?)
}

fn contrast(old: &[u8], new: &[u8], name: &str) -> Difference {
    match Contrast::of(old, new) {
        Contrast::Same => Difference::Same,
        Contrast::NotText => Difference::NotText,
        Contrast::Stored(notes) => Difference::Stored(notes),
        Contrast::Lines { old, new, notes } => {
            let first = new.lines().next().unwrap_or_default();
            Difference::Lines {
                syntax: Language::of(name, first).syntax,
                patches: Box::new(Patches::of(&old, &new)),
                notes,
            }
        }
    }
}

impl Versions {
    /// Reads both and compares them. `control` stops a download under way.
    pub async fn compare(
        self,
        data: PathBuf,
        control: Arc<Control>,
        cx: &mut AsyncApp,
    ) -> Result<Difference, Unread> {
        let size = |version: &Version| version.stamp.map(|stamp| stamp.size);
        let (old, new) = (&self.old, &self.new);
        let limit = CONTRAST_LIMIT;
        let Some(old) = content(&old.source, size(old), limit, &data, &control, cx).await? else {
            return Ok(Difference::TooLarge);
        };
        let Some(new) = content(&new.source, size(new), limit, &data, &control, cx).await? else {
            return Ok(Difference::TooLarge);
        };
        let name = self.name;
        let found = cx
            .background_executor()
            .spawn(async move { contrast(&old, &new, &name) });
        Ok(found.await)
    }
}
