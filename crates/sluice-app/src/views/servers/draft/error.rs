//! Why the form cannot be saved, and where that is told.

use crate::strings;

/// What is wrong with the form. The text follows from it, never the other way round, so
/// that the place does not depend on the language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::views::servers) enum FormError {
    Host,
    Port,
    User,
    KeyFile,
    Command,
    CommandControl,
    WebAddress,
}

impl FormError {
    pub(in crate::views::servers) fn text(self) -> strings::Text {
        match self {
            Self::Host => strings::NEED_HOST,
            Self::Port => strings::NEED_PORT,
            Self::User => strings::NEED_USER,
            Self::KeyFile => strings::NEED_KEY,
            Self::Command => strings::NEED_COMMAND,
            Self::CommandControl => strings::BAD_COMMAND,
            Self::WebAddress => strings::BAD_WEB_ADDRESS,
        }
    }

    /// Whether it is told among the commands.
    pub(in crate::views::servers) fn about_commands(self) -> bool {
        matches!(self, Self::Command | Self::CommandControl)
    }

    /// Whether it is told under "Erweitert".
    pub(in crate::views::servers) fn about_advanced(self) -> bool {
        self == Self::WebAddress || self.about_commands()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_error_is_told_where_it_belongs() {
        assert!(!FormError::Host.about_advanced());
        assert!(FormError::WebAddress.about_advanced());
        assert!(!FormError::WebAddress.about_commands());
        for error in [FormError::Command, FormError::CommandControl] {
            assert!(error.about_commands() && error.about_advanced());
        }
    }
}
