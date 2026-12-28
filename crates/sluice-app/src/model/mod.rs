//! State of the app, without any layout.

mod archives;
mod catalog;
mod column;
mod comparison;
mod difference;
mod edits;
mod highlight;
mod local_edits;
mod logs;
mod picture;
mod place;
mod restoring;
mod runs;
mod saves;
mod selection;
mod server_search;
mod session;
mod sudo;
mod tabs;
mod terminal;
mod transfers;
mod updates;

pub use archives::{ArchiveEnded, ArchiveRun, ArchiveTask, ArchiveWork, Archives};
pub use catalog::Catalog;
pub use column::{Column, ColumnEvent, ColumnOrigin};
pub use comparison::Review;
pub use difference::{Difference, Origin, Patches, Unread, Version, Versions};
pub use edits::{
    Edit, EditQuestion, EditState, EditorWish, Edits, MOST_AT_ONCE, NotSaved, Page, TooLargeFile,
    Uploaded,
};
#[cfg(test)]
pub(crate) use highlight::COLOR_NAMES;
pub(crate) use highlight::{highlighter_factory, spans_of};
pub use local_edits::{Doc, LocalEdit, Outside, SavedHere};
pub use logs::{Log, LogState, Logs};
pub use picture::{
    PictureFile, PictureNote, PictureWork, Refusal, ShownPicture, draw_svg_instead, redraw,
};
pub use place::{Listing, Place, Source};
pub use restoring::Restoring;
pub use runs::{Finished, Request, Run, RunState, Runs};
pub use saves::{Conflict, Off, SaveStatus, Saves, UploadTarget};
pub use selection::{Frame, Pick, Selection, TO_THE_END};
pub(crate) use server_search::{Findings, FoundRow, below};
pub use session::{Phase, SecretKind, SecretRequest, Session, Setback};
pub use sudo::{RootJob, SudoAsk, SudoProblem};
pub use tabs::{Destination, Occupant, SavedTabs, destination, front_after_close};
pub(crate) use terminal::{Grain, Screen, ScreenLink, ShellStatus, Spot, Terminal, Went};
pub use transfers::{Arrived, Ended, LoginWanted, Outcome, TransferItem, Transfers, UploadEnded};
pub(crate) use updates::{Asked, LoadProblem, ReadyToInstall, Step, Updates};

/// The current time in seconds since 1970.
pub(crate) fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}
