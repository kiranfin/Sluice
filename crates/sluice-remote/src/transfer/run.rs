//! One transfer from start to end, across lost connections.

use sluice_core::{RemotePath, retry_delay};

use super::{Control, Phase, Pool, Receipt, Task, turn::Turn};
use crate::{
    RemoteError,
    wire::{Dialer, Wire},
};

pub(super) async fn run<D: Dialer, T: Task<D::Wire>>(
    pool: &Pool<D>,
    mut task: T,
    control: &Control,
) -> Result<Receipt, RemoteError> {
    let mut turn = Turn::new(pool);
    let failure = match attempts(pool, &mut turn, &mut task, control).await {
        Ok(receipt) => return Ok(receipt),
        Err(failure) => failure,
    };
    task.discard_local().await;
    if task.has_leftover()
        && let Ok(loan) = pool.take().await
    {
        // The copy may have arrived after all, or the old file has to go back first.
        let arrived = match task.settle(&loan.wire).await {
            Ok(arrived) => arrived,
            Err(error) => {
                tracing::warn!(%error, "the server was not tidied up");
                None
            }
        };
        if arrived.is_none() {
            task.discard(&loan.wire).await;
        }
        pool.give_back(loan);
        if let Some(receipt) = arrived {
            return Ok(receipt);
        }
    }
    Err(task.stranded().unwrap_or(failure))
}

/// Tries until it works, the failure is final or the patience is used up.
async fn attempts<'a, D: Dialer, T: Task<D::Wire>>(
    pool: &'a Pool<D>,
    turn: &mut Turn<'a, D>,
    task: &mut T,
    control: &Control,
) -> Result<Receipt, RemoteError> {
    let mut retry = 0;
    loop {
        turn.wait(control).await?;
        let failure = match control.guard(pool.take()).await? {
            Err(error) => error,
            Ok(loan) => match attempt(&loan.wire, task, control).await {
                Ok(receipt) => {
                    pool.give_back(loan);
                    return Ok(receipt);
                }
                Err(error) if broken(&loan.wire, &error).await => error,
                Err(error) => {
                    pool.give_back(loan);
                    return Err(error);
                }
            },
        };
        if !matches!(
            failure,
            RemoteError::Unreachable(_) | RemoteError::Disconnected | RemoteError::Protocol(_)
        ) {
            return Err(failure);
        }
        // A login that is gone is no attempt: the next round waits for a new one.
        if control.is_patient() && pool.is_lost() {
            continue;
        }
        retry += 1;
        let Some(pause) = retry_delay(retry) else {
            return Err(failure);
        };
        tracing::warn!(error = %failure, retry, "transfer interrupted");
        control.enter(Phase::Retrying);
        control.guard(tokio::time::sleep(pause)).await?;
    }
}

async fn attempt<W: Wire, T: Task<W>>(
    wire: &W,
    task: &mut T,
    control: &Control,
) -> Result<Receipt, RemoteError> {
    // What an earlier attempt left half done comes first.
    if let Some(receipt) = task.settle(wire).await? {
        return Ok(receipt);
    }
    // Cancelling stops the copying, never the step that puts the copy in place.
    let sent = control.guard(task.send(wire, control)).await??;
    task.commit(wire, sent).await
}

/// Whether the connection is to blame, so that a new one may help.
async fn broken<W: Wire>(wire: &W, error: &RemoteError) -> bool {
    match error {
        RemoteError::Disconnected | RemoteError::Unreachable(_) => true,
        // The message does not tell, so the connection is asked.
        RemoteError::Protocol(_) => {
            !wire.is_alive()
                || matches!(
                    wire.stat(&RemotePath::root()).await,
                    Err(RemoteError::Disconnected | RemoteError::Protocol(_))
                )
        }
        _ => false,
    }
}
