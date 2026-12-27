//! What `sudo` needs from the user before something can go on. The edits and the logs say
//! it, and the window asks.

use std::sync::Arc;

use sluice_core::ServerId;
use sluice_remote::{NoRoot, RemoteError, RemoteFs};

/// Why `sudo` did not go on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SudoProblem {
    /// It asks for the password of the account.
    Password {
        /// The one that was known did not work.
        rejected: bool,
    },
    /// No password would help.
    Unusable(NoRoot),
}

impl SudoProblem {
    /// What an error of a `sudo` job means for the user, if it is about `sudo`.
    #[must_use]
    pub fn of(error: &RemoteError) -> Option<Self> {
        match error {
            RemoteError::NeedsRootPassword { rejected } => Some(Self::Password {
                rejected: *rejected,
            }),
            RemoteError::NoRoot(reason) => Some(Self::Unusable(*reason)),
            _ => None,
        }
    }
}

/// What waits for `sudo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RootJob {
    /// A file in an editor, by the id of its edit.
    Edit(u64),
    /// A followed file, by the id of its log.
    Log(u64),
}

/// One thing that cannot go on without the user.
#[derive(Clone)]
pub struct SudoAsk {
    /// What waits.
    pub job: RootJob,
    /// Whose `sudo` it is.
    pub server: ServerId,
    /// The connection that takes the password.
    pub files: Arc<dyn RemoteFs>,
    /// What is missing.
    pub problem: SudoProblem,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_errors_of_sudo_need_the_user_for_it() {
        let wrong = RemoteError::NeedsRootPassword { rejected: true };
        let missing = RemoteError::NoRoot(NoRoot::Missing);

        assert_eq!(
            SudoProblem::of(&wrong),
            Some(SudoProblem::Password { rejected: true })
        );
        assert_eq!(
            SudoProblem::of(&missing),
            Some(SudoProblem::Unusable(NoRoot::Missing))
        );
        assert_eq!(SudoProblem::of(&RemoteError::PermissionDenied), None);
    }
}
