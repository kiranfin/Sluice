//! Searching a folder of a server and everything below it. With commands, the server does
//! the looking; without them, and over FTP, Sluice walks through the folders itself and only
//! sees names.

mod output;
mod shell;
mod walk;

use sluice_core::{LookIn, RemotePath, SearchHit, SearchQuestion};
use tokio::sync::mpsc;

use crate::{RemoteError, browse::Browse, transfer::Pool, wire::Dialer};

/// How many reports may wait until the search has to wait too.
const WAITING_EVENTS: usize = 256;

/// What a running search reports.
#[derive(Debug)]
pub enum SearchEvent {
    /// No commands run here, so only names are looked through.
    NamesOnly,
    /// One thing found.
    Hit(SearchHit),
    /// The last thing that is reported.
    Ended(SearchReport),
}

/// How a search went.
#[derive(Debug)]
pub struct SearchReport {
    /// Why it ended.
    pub end: SearchEnd,
    /// Folders the account may not read.
    pub refused: usize,
}

/// Why a search ended.
#[derive(Debug)]
pub enum SearchEnd {
    /// Everything has been looked through.
    Complete,
    /// It found as many as are taken.
    Full,
    /// The contents cannot be searched, because no commands run here.
    NeedsShell,
    /// It could not go on.
    Failed(RemoteError),
}

/// A running search as its user holds it. Letting go of it stops the search.
#[derive(Debug)]
pub struct Searching(mpsc::Receiver<SearchEvent>);

impl Searching {
    /// Both ends of a new search, the other one for whoever runs it.
    #[must_use]
    pub fn pair() -> (Self, mpsc::Sender<SearchEvent>) {
        let (events, received) = mpsc::channel(WAITING_EVENTS);
        (Self(received), events)
    }

    /// The next report, or `None` if there is nothing more.
    pub async fn next(&mut self) -> Option<SearchEvent> {
        self.0.recv().await
    }

    /// The next report if one is already there.
    pub fn waiting(&mut self) -> Option<SearchEvent> {
        self.0.try_recv().ok()
    }
}

/// Searches until everything is seen, enough is found or nobody listens any more.
pub(crate) async fn search<D: Dialer>(
    pool: &Pool<D>,
    browse: &Browse<D::Wire>,
    folder: RemotePath,
    question: SearchQuestion,
    events: mpsc::Sender<SearchEvent>,
) {
    let report = if let Some(report) = shell::search(pool, &folder, &question, &events).await {
        report
    } else {
        // Fails only once nobody listens, which the search notices by itself.
        let _ = events.send(SearchEvent::NamesOnly).await;
        by_listing(pool, browse, folder, &question, &events).await
    };
    if let SearchEnd::Failed(error) = &report.end {
        tracing::warn!(%error, "the search failed");
    }
    let _ = events.send(SearchEvent::Ended(report)).await;
}

/// The search without commands, which only sees names.
async fn by_listing<D: Dialer>(
    pool: &Pool<D>,
    browse: &Browse<D::Wire>,
    folder: RemotePath,
    question: &SearchQuestion,
    events: &mpsc::Sender<SearchEvent>,
) -> SearchReport {
    let ended = |end| SearchReport { end, refused: 0 };
    if question.look_in != LookIn::Names {
        return ended(SearchEnd::NeedsShell);
    }
    let wire = match browse.wire(pool.dialer().as_ref()).await {
        Ok(wire) => wire,
        Err(error) => return ended(SearchEnd::Failed(error)),
    };
    let report = walk::search(wire.as_ref(), folder, question, events).await;
    if matches!(report.end, SearchEnd::Failed(RemoteError::Disconnected)) {
        browse.lost(&wire);
    }
    report
}
