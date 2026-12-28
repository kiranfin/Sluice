//! The user's own color schemes.

use std::path::PathBuf;

use gpui_kit::{Context, SharedString};
use sluice_core::{ColorScheme, Settings};

use super::Catalog;
use crate::{strings, theme::OwnSchemes};

impl Catalog {
    /// The user's own color schemes.
    #[must_use]
    pub fn schemes(&self) -> &OwnSchemes {
        &self.schemes
    }

    /// Reads the color schemes again, after their files may have changed.
    pub fn reload_schemes(&mut self, cx: &mut Context<Self>) {
        let (schemes, broken) = OwnSchemes::read(self.store.folder());
        self.problem = problem(&schemes, &broken, &self.settings).or(self.problem.take());
        self.schemes = schemes;
        cx.notify();
    }

    /// Writes a new color scheme that looks like the chosen one, chooses it and returns its
    /// file.
    pub fn new_scheme(&mut self, cx: &mut Context<Self>) -> Option<PathBuf> {
        let chosen = &self.settings.appearance.scheme;
        match self.schemes.create(self.store.folder(), chosen) {
            Ok((name, path)) => {
                self.reload_schemes(cx);
                self.change_settings(
                    |settings| settings.appearance.scheme = ColorScheme::Own(name.clone()),
                    cx,
                );
                Some(path)
            }
            Err(error) => {
                tracing::error!(%error, "a color scheme cannot be written");
                self.warn(strings::SCHEME_NOT_CREATED, cx);
                None
            }
        }
    }
}

/// What to say about color schemes that cannot be used.
pub(super) fn problem(
    schemes: &OwnSchemes,
    broken: &[String],
    settings: &Settings,
) -> Option<SharedString> {
    if let Some(name) = broken.first() {
        return Some(strings::scheme_unreadable(name).into());
    }
    match &settings.appearance.scheme {
        ColorScheme::Own(name) if !schemes.has(&settings.appearance.scheme) => {
            Some(strings::scheme_missing(name).into())
        }
        _ => None,
    }
}
