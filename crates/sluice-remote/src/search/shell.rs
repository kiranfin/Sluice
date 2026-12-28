//! The search done by the server itself, over a channel of its own.

use std::sync::Arc;

use sluice_core::{HitCount, RemotePath, SearchHit, SearchQuestion};
use tokio::sync::mpsc;

use super::{SearchEnd, SearchEvent, SearchReport, output::Output};
use crate::{
    Execution, ExecutionEvent, Finish, RemoteError, files::with_room, transfer::Pool, wire::Dialer,
};

/// The exit code of a script that found no `find`.
const NO_FIND: u32 = 127;

/// `None` if this login runs no commands.
pub(super) async fn search<D: Dialer>(
    pool: &Pool<D>,
    folder: &RemotePath,
    question: &SearchQuestion,
    events: &mpsc::Sender<SearchEvent>,
) -> Option<SearchReport> {
    let open = || {
        let dialer = pool.dialer();
        async move {
            let connection = dialer.ssh().await?;
            if !Arc::clone(&connection).runs_commands().await? {
                return Err(RemoteError::NoShell);
            }
            connection.find(folder, question).await
        }
    };
    match with_room(pool, open).await {
        Ok(execution) => read(execution, question, events).await,
        Err(RemoteError::NoShell) => None,
        Err(error) => Some(SearchReport {
            end: SearchEnd::Failed(error),
            refused: 0,
        }),
    }
}

/// Reads what the script says. Leaving it closes its input, which ends it on the server.
async fn read(
    mut execution: Execution,
    question: &SearchQuestion,
    events: &mpsc::Sender<SearchEvent>,
) -> Option<SearchReport> {
    let mut output = Output::new(question.look_in);
    let mut count = HitCount::default();
    let end = loop {
        let event = tokio::select! {
            event = execution.events.next() => event,
            () = events.closed() => break SearchEnd::Complete,
        };
        let (hits, end) = match event {
            Some(ExecutionEvent::Output { bytes, error: true }) => {
                output.errors(&bytes);
                continue;
            }
            Some(ExecutionEvent::Output { bytes, .. }) => (output.take(&bytes, question), None),
            Some(ExecutionEvent::Ended(Finish::NoCommands | Finish::Code(NO_FIND))) => return None,
            Some(ExecutionEvent::Ended(Finish::Lost)) | None => (
                Vec::new(),
                Some(SearchEnd::Failed(RemoteError::Disconnected)),
            ),
            Some(ExecutionEvent::Ended(_)) => (output.finish(), Some(SearchEnd::Complete)),
        };
        if !report(hits, &mut count, events).await {
            break SearchEnd::Full;
        }
        if let Some(end) = end {
            break end;
        }
    };
    Some(SearchReport {
        end,
        refused: output.refused(),
    })
}

/// Passes on the hits that are still wanted. `false` once there are enough.
async fn report(
    hits: Vec<SearchHit>,
    count: &mut HitCount,
    events: &mpsc::Sender<SearchEvent>,
) -> bool {
    for hit in hits {
        if count.takes(&hit) && events.send(SearchEvent::Hit(hit)).await.is_err() {
            break;
        }
        if count.is_full() {
            return false;
        }
    }
    true
}
