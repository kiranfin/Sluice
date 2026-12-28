//! Putting in force what the settings say, at once and without a restart.

use gpui_kit::{Context, Window};
use sluice_core::Motion;

use super::{super::keys, Shell};
use crate::{strings, theme};

impl Shell {
    /// Puts changed keys, a changed language, color scheme, row height, font or motion in force.
    pub(super) fn follow_settings(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.follow_language(window, cx);
        keys::follow(self.catalog.read(cx).settings().shortcuts.clone(), cx);
        let calm = self.catalog.read(cx).settings().motion == Motion::Reduced;
        cx.set_reduce_motion(calm);
        let catalog = self.catalog.read(cx);
        let look = catalog.settings().appearance.clone();
        // The colors also change when the file of an own scheme is read again.
        let colors = catalog.schemes().palette(&look);
        let shown = theme::current(cx);
        if look != shown.appearance || colors != shown.colors {
            theme::apply(look, colors, cx);
        }
    }

    /// Everything on screen is drawn anew in another language. A message that is already
    /// there keeps the one it was said in.
    fn follow_language(&self, window: &mut Window, cx: &mut Context<Self>) {
        let choice = self.catalog.read(cx).settings().language;
        let language = choice.language(self.services.system_language);
        if language != strings::language() {
            strings::speak(language);
            cx.set_global(strings::Spoken);
            self.settings
                .update(cx, |settings, cx| settings.say_anew(window, cx));
            self.servers
                .update(cx, |servers, cx| servers.say_anew(window, cx));
            cx.refresh_windows();
        }
    }
}
