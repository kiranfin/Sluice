//! What the window does before its first frame: what is saved takes effect, and the
//! keyboard gets its first place.

use gpui_kit::{AppContext as _, Context, Entity, Window};
use sluice_core::Motion;

use super::Shell;
use crate::{
    model::{Catalog, Updates},
    services::Services,
    strings, theme,
    views::keys,
};

impl Shell {
    /// What is saved, with the language, the look and the keys of it in force before the
    /// first frame, so that nothing jumps.
    pub(super) fn load(services: &Services, cx: &mut Context<Self>) -> Entity<Catalog> {
        let choice = Catalog::saved_language(&services.store);
        strings::speak(choice.language(services.system_language));
        let catalog = cx.new(|_| Catalog::load(services.store.clone()));
        let loaded = catalog.read(cx);
        let look = loaded.settings().appearance.clone();
        theme::apply(look.clone(), loaded.schemes().palette(&look), cx);
        let calm = catalog.read(cx).settings().motion == Motion::Reduced;
        cx.set_reduce_motion(calm);
        keys::follow(catalog.read(cx).settings().shortcuts.clone(), cx);
        catalog
    }

    /// The tabs of last time, or the form for a first server.
    pub(super) fn begin(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.updating.model.update(cx, Updates::check_at_start);
        self.restore_tabs(window, cx);
        if self.catalog.read(cx).servers().is_empty() {
            self.manage(None, window, cx);
        } else {
            // With the keyboard on the servers, one can be chosen without the mouse.
            self.sidebar.focus.focus(window, cx);
        }
    }
}
