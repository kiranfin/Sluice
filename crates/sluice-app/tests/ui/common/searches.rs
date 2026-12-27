//! The searches of an invented server: a test sees what is asked, lets hits arrive and ends
//! the search, and sees whether it was let go.

use std::sync::Mutex;

use sluice_core::{EntryKind, RemotePath, SearchHit, SearchQuestion};
use sluice_remote::{SearchEnd, SearchEvent, SearchReport, Searching};
use tokio::sync::mpsc::Sender;

/// One search that was asked for.
struct Asked {
    folder: String,
    question: SearchQuestion,
    events: Sender<SearchEvent>,
}

/// Every search that has been asked for.
#[derive(Default)]
pub struct Searches(Mutex<Vec<Asked>>);

impl Searches {
    pub fn search(&self, folder: &RemotePath, question: SearchQuestion) -> Searching {
        let (searching, events) = Searching::pair();
        self.0.lock().unwrap().push(Asked {
            folder: folder.as_str().to_owned(),
            question,
            events,
        });
        searching
    }

    /// How often a search has been asked for.
    pub fn count(&self) -> usize {
        self.0.lock().unwrap().len()
    }

    /// The folder and the question of a search.
    pub fn asked(&self, search: usize) -> (String, SearchQuestion) {
        let asked = &self.0.lock().unwrap()[search];
        (asked.folder.clone(), asked.question.clone())
    }

    fn report(&self, search: usize, event: SearchEvent) {
        self.0.lock().unwrap()[search]
            .events
            .try_send(event)
            .unwrap();
    }

    /// Finds a file by its name.
    pub fn name(&self, search: usize, path: &str, kind: EntryKind) {
        let path = RemotePath::parse(path);
        self.report(search, SearchEvent::Hit(SearchHit::Name { path, kind }));
    }

    /// Finds a line of a file.
    pub fn line(&self, search: usize, path: &str, number: u64, line: &str) {
        let hit = SearchHit::Line {
            path: RemotePath::parse(path),
            number,
            line: line.into(),
        };
        self.report(search, SearchEvent::Hit(hit));
    }

    /// Finds out that no commands run.
    pub fn names_only(&self, search: usize) {
        self.report(search, SearchEvent::NamesOnly);
    }

    pub fn end(&self, search: usize, end: SearchEnd, refused: usize) {
        self.report(search, SearchEvent::Ended(SearchReport { end, refused }));
    }

    /// Whether nobody listens any more, which ends the search on a server.
    pub fn let_go(&self, search: usize) -> bool {
        self.0.lock().unwrap()[search].events.is_closed()
    }
}
