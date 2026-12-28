//! The search without commands: Sluice lists one folder after the other and looks at the
//! names. It leaves out what the search on the server leaves out.

use std::collections::VecDeque;

use sluice_core::{Entry, EntryKind, HitCount, RemotePath, SearchHit, SearchQuestion};
use tokio::sync::mpsc;

use super::{SearchEnd, SearchEvent, SearchReport};
use crate::{RemoteError, wire::Wire};

/// Folders whose files are not files.
const SYSTEM: [&str; 3] = ["/proc", "/sys", "/dev"];

/// What one walk has seen so far.
#[derive(Default)]
struct Walk {
    waiting: VecDeque<RemotePath>,
    count: HitCount,
    refused: usize,
}

pub(super) async fn search<W: Wire>(
    wire: &W,
    folder: RemotePath,
    question: &SearchQuestion,
    events: &mpsc::Sender<SearchEvent>,
) -> SearchReport {
    let mut walk = Walk::default();
    let end = walk.run(wire, folder, question, events).await;
    SearchReport {
        end,
        refused: walk.refused,
    }
}

impl Walk {
    async fn run<W: Wire>(
        &mut self,
        wire: &W,
        top: RemotePath,
        question: &SearchQuestion,
        events: &mpsc::Sender<SearchEvent>,
    ) -> SearchEnd {
        self.waiting.push_back(top.clone());
        while let Some(folder) = self.waiting.pop_front() {
            if events.is_closed() {
                break;
            }
            let entries = match listed(wire, &folder, folder != top).await {
                Ok(entries) => entries,
                Err(RemoteError::PermissionDenied) => {
                    self.refused += 1;
                    continue;
                }
                // Removed while the search ran.
                Err(RemoteError::NotFound) => continue,
                Err(error) => return SearchEnd::Failed(error),
            };
            for hit in self.look_at(&folder, entries, question) {
                // Fails only once nobody listens, which the next folder notices.
                let _ = events.send(SearchEvent::Hit(hit)).await;
            }
            if self.count.is_full() {
                return SearchEnd::Full;
            }
        }
        SearchEnd::Complete
    }

    /// The hits among the entries of `folder`; its folders wait for their turn.
    fn look_at(
        &mut self,
        folder: &RemotePath,
        mut entries: Vec<Entry>,
        question: &SearchQuestion,
    ) -> Vec<SearchHit> {
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        let mut hits = Vec::new();
        for entry in entries {
            let left_out = question.left_out.matches(&entry.name);
            let Some(path) = folder.join(&entry.name).filter(|_| !left_out) else {
                continue;
            };
            if SYSTEM.contains(&path.as_str()) {
                continue;
            }
            if entry.kind == EntryKind::Folder && !entry.link {
                self.waiting.push_back(path.clone());
            }
            let hit = question.takes_name(&entry.name).then_some(SearchHit::Name {
                path,
                kind: entry.kind,
            });
            hits.extend(hit.filter(|hit| self.count.takes(hit)));
        }
        hits
    }
}

/// What is in `folder`, nothing if it is in truth a link to somewhere else. The searched
/// folder itself is the user's choice, wherever it leads.
async fn listed<W: Wire>(
    wire: &W,
    folder: &RemotePath,
    below: bool,
) -> Result<Vec<Entry>, RemoteError> {
    if below && wire.is_linked_folder(folder).await? {
        return Ok(Vec::new());
    }
    wire.list(folder).await
}
