//! Joins the updating to the window: when its dialog may open, and how Sluice closes for
//! Setup without losing anything.

use std::path::PathBuf;

use gpui_kit::{AnyElement, AppContext as _, Context, Entity, IntoElement as _, Window};

use super::Shell;
use crate::{
    model::{Asked, Catalog, ReadyToInstall, Updates},
    services::Services,
    views::updates::UpdateDialog,
};

/// What the window keeps about newer versions.
pub(super) struct Updating {
    /// The search and the download.
    pub(super) model: Entity<Updates>,
    /// What is said about them.
    pub(super) dialog: Entity<UpdateDialog>,
    /// The installer that is started once Sluice has closed.
    setup: Option<PathBuf>,
}

impl Shell {
    pub(super) fn updating(
        services: &Services,
        catalog: &Entity<Catalog>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Updating {
        let data = services.store.folder().to_path_buf();
        let parts = services.updates.clone();
        let model = cx.new(|cx| Updates::new(parts, catalog.clone(), &data, cx));
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(
            &model,
            window,
            |this, _, ready: &ReadyToInstall, window, cx| {
                this.close_for_setup(ready.0.clone(), window, cx);
            },
        )
        .detach();
        let dialog = cx.new(|cx| UpdateDialog::new(model.clone(), cx));
        cx.observe(&dialog, |_, _, cx| cx.notify()).detach();
        Updating {
            model,
            dialog,
            setup: None,
        }
    }

    /// Looks for a newer version and says what there is, as the menu asks for it.
    pub(super) fn check_for_updates(&mut self, cx: &mut Context<Self>) {
        self.updating
            .model
            .update(cx, |updates, cx| updates.check(Asked::FromMenu, cx));
    }

    /// Quits, after asking if something would be lost, so that Setup can replace Sluice.
    fn close_for_setup(&mut self, setup: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.updating.setup = Some(setup);
        self.quit(window, cx);
    }

    /// Passes the installer on, now that Sluice is on its way out.
    pub(super) fn hand_over_setup(&mut self, cx: &mut Context<Self>) {
        if let Some(setup) = self.updating.setup.take() {
            self.updating.model.read(cx).hand_over(setup);
        }
    }

    /// The user would rather keep what is under way than update now.
    pub(super) fn give_up_setup(&mut self, cx: &mut Context<Self>) {
        if self.updating.setup.take().is_some() {
            self.updating.model.update(cx, Updates::drop_ready);
        }
    }

    /// The dialog of the updating, which waits while another one is open.
    pub(super) fn update_dialog(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let dialog = self.updating.dialog.clone();
        // Once open it counts as a dialog of its own, so it is not asked about again.
        let free = !dialog.read(cx).is_open()
            && !self.asks(cx)
            && self.menu.is_none()
            && self.context.is_none();
        dialog.update(cx, |dialog, cx| dialog.follow(free, window, cx));
        let open = dialog.read(cx).is_open();
        open.then(|| dialog.into_any_element())
    }
}
