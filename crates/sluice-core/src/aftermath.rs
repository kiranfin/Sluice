//! When the command after upload of a server is due.

/// Where the uploads of one server stand, as the queue shows them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Uploads {
    /// Waiting or running, also those that wait for a login.
    pub under_way: usize,
    /// Ended without the file being there: failed, stopped or waiting for an answer.
    pub missing: usize,
}

/// What is to be done about the command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Due {
    /// Everything has arrived.
    Run,
    /// This many files have not, so it must not run by itself.
    Missing(usize),
}

/// What has happened with the uploads of one server since the command was last decided on.
#[derive(Debug, Clone, Default)]
pub struct Aftermath {
    fresh: bool,
}

impl Aftermath {
    /// An upload has ended, whatever came of it.
    pub fn uploaded(&mut self) {
        self.fresh = true;
    }

    /// What is due for the uploads so far, asked once it has been quiet for a moment. `busy`
    /// is whether the command still runs; then they are kept for afterwards, so that however
    /// many there were lead to one more run.
    pub fn due(&mut self, uploads: Uploads, busy: bool) -> Option<Due> {
        if !self.fresh || busy || uploads.under_way > 0 {
            return None;
        }
        self.fresh = false;
        Some(match uploads.missing {
            0 => Due::Run,
            missing => Due::Missing(missing),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: Uploads = Uploads {
        under_way: 0,
        missing: 0,
    };

    fn missing(missing: usize) -> Uploads {
        Uploads { missing, ..ALL }
    }

    fn after_uploads() -> Aftermath {
        let mut rule = Aftermath::default();
        rule.uploaded();
        rule
    }

    #[test]
    fn it_runs_once_when_all_uploads_have_arrived() {
        let mut rule = after_uploads();
        rule.uploaded();

        assert_eq!(rule.due(ALL, false), Some(Due::Run));
        assert_eq!(rule.due(ALL, false), None, "once");
    }

    #[test]
    fn it_waits_for_what_is_still_under_way() {
        let mut rule = after_uploads();
        let waiting = Uploads {
            under_way: 1,
            missing: 0,
        };

        assert_eq!(rule.due(waiting, false), None);
        assert_eq!(rule.due(ALL, false), Some(Due::Run));
    }

    #[test]
    fn missing_files_keep_it_from_running() {
        let mut rule = after_uploads();

        assert_eq!(rule.due(missing(2), false), Some(Due::Missing(2)));
        assert_eq!(rule.due(missing(2), false), None);
    }

    #[test]
    fn it_runs_once_the_rest_has_arrived() {
        let mut rule = after_uploads();
        assert_eq!(rule.due(missing(1), false), Some(Due::Missing(1)));

        rule.uploaded();

        assert_eq!(rule.due(ALL, false), Some(Due::Run));
    }

    #[test]
    fn uploads_during_a_run_lead_to_one_more_afterwards() {
        let mut rule = after_uploads();
        assert_eq!(rule.due(ALL, false), Some(Due::Run));

        rule.uploaded();
        assert_eq!(rule.due(ALL, true), None);
        rule.uploaded();
        assert_eq!(rule.due(ALL, true), None);

        assert_eq!(rule.due(ALL, false), Some(Due::Run));
        assert_eq!(rule.due(ALL, false), None);
    }

    #[test]
    fn without_an_upload_nothing_happens() {
        assert_eq!(Aftermath::default().due(ALL, false), None);
        assert_eq!(Aftermath::default().due(missing(1), false), None);
    }
}
