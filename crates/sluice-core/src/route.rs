//! The way to a server: the jump hosts before it, as they are saved.

use crate::{Protocol, ServerId, ServerProfile};

/// Why a server cannot be reached the way it says. It never connects directly instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteError {
    /// A jump host is not saved any more.
    Missing,
    /// The jump hosts lead back to one that was passed.
    Circle,
    /// A server on the way does not speak SFTP.
    NotSftp,
}

/// The servers on the way to `server`, the first jump host first and `server` itself last.
/// Jump hosts come from `saved`.
///
/// # Errors
///
/// Says why there is no such way.
pub fn route<'a>(
    saved: &'a [ServerProfile],
    server: &'a ServerProfile,
) -> Result<Vec<&'a ServerProfile>, RouteError> {
    let mut way = vec![server];
    let mut next = server;
    while let Some(id) = &next.jump {
        next = find(saved, id).ok_or(RouteError::Missing)?;
        if way.iter().any(|passed| passed.id == next.id) {
            return Err(RouteError::Circle);
        }
        way.push(next);
    }
    let ssh = |server: &&ServerProfile| server.protocol == Protocol::Sftp;
    if way.len() > 1 && !way.iter().all(ssh) {
        return Err(RouteError::NotSftp);
    }
    way.reverse();
    Ok(way)
}

fn find<'a>(saved: &'a [ServerProfile], id: &ServerId) -> Option<&'a ServerProfile> {
    saved.iter().find(|server| server.id == *id)
}

/// Whether `hop` can be the jump host of the server `this`, which is `None` while it has not
/// been saved.
#[must_use]
pub fn may_jump_through(
    saved: &[ServerProfile],
    this: Option<&ServerId>,
    hop: &ServerProfile,
) -> bool {
    let circles = |way: &[&ServerProfile]| way.iter().any(|server| Some(&server.id) == this);
    hop.protocol == Protocol::Sftp && route(saved, hop).is_ok_and(|way| !circles(&way))
}

/// The saved servers that are reached through `id`, at once or further on.
#[must_use]
pub fn reached_through<'a>(saved: &'a [ServerProfile], id: &ServerId) -> Vec<&'a ServerProfile> {
    let passes = |server: &&ServerProfile| {
        let mut next = *server;
        // No longer than the list, so that a circle ends.
        for _ in 0..saved.len() {
            match &next.jump {
                Some(hop) if hop == id => return true,
                Some(hop) => match find(saved, hop) {
                    Some(further) => next = further,
                    None => return false,
                },
                None => return false,
            }
        }
        false
    };
    let others = saved.iter().filter(|server| server.id != *id);
    others.filter(passes).collect()
}

#[cfg(test)]
mod tests;
