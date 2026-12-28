//! The dialog about a newer version: what is new, how far the download is and what went
//! wrong. The window only lets it open when no other dialog is in the way.

use std::mem::Discriminant;

use gpui_kit::{
    AnyElement, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Window, base::TestSupportExt as _, div,
};
use sluice_core::{PROJECT_PAGE, Release, release_notes as notes_of};

use crate::{
    components::{ActionButton, ButtonKind, Dialog, Link, progress_bar, release_notes, said},
    model::{Asked, LoadProblem, Step, Updates},
    strings, theme,
};

const WIDTH: f32 = 520.;
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The update dialog of the window.
pub(crate) struct UpdateDialog {
    updates: Entity<Updates>,
    open: bool,
    /// The step the dialog last drew, so that the keyboard starts anew when it changes.
    shown: Option<Discriminant<Step>>,
    focus: FocusHandle,
    /// Where the keyboard was before.
    back: Option<FocusHandle>,
}

impl UpdateDialog {
    pub(crate) fn new(updates: Entity<Updates>, cx: &mut Context<Self>) -> Self {
        cx.observe(&updates, |_, _, cx| cx.notify()).detach();
        Self {
            updates,
            open: false,
            shown: None,
            focus: cx.focus_handle(),
            back: None,
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    /// Opens or closes to fit what there is to say. It opens only while `free`, and then
    /// stays until it is put away.
    pub(crate) fn follow(&mut self, free: bool, window: &mut Window, cx: &mut Context<Self>) {
        let updates = self.updates.read(cx);
        let wanted = updates.wanted() && !matches!(updates.step(), Step::Idle | Step::Ready(..));
        let kind = updates.step_kind();
        if wanted && !self.open && free {
            self.open = true;
            self.back = window.focused(cx);
            self.start(kind, window, cx);
        } else if wanted && self.open && self.shown != Some(kind) {
            self.start(kind, window, cx);
        } else if !wanted && self.open {
            self.open = false;
            if let Some(back) = self.back.take() {
                window.defer(cx, move |window, cx| back.focus(window, cx));
            }
            cx.notify();
        }
    }

    /// Puts the keyboard where the dialog of this step starts.
    fn start(&mut self, kind: Discriminant<Step>, window: &mut Window, cx: &mut Context<Self>) {
        self.shown = Some(kind);
        // A new handle, so that the dialog starts anew on its safe button.
        self.focus = cx.focus_handle();
        let focus = self.focus.clone();
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        cx.notify();
    }

    fn act(&self, cx: &mut Context<Self>, act: fn(&mut Updates, &mut Context<Updates>)) {
        self.updates.update(cx, act);
    }

    fn button(
        id: &'static str,
        label: strings::Text,
        kind: ButtonKind,
        act: fn(&mut Updates, &mut Context<Updates>),
        cx: &mut Context<Self>,
    ) -> ActionButton {
        ActionButton::new(id, label, kind)
            .on_click(cx.listener(move |this, _, _, cx| this.act(cx, act)))
    }

    /// The frame of every step, which Escape puts away by `cancel`.
    fn frame(
        &self,
        title: strings::Text,
        cancel: fn(&mut Updates, &mut Context<Updates>),
        cx: &mut Context<Self>,
    ) -> Dialog {
        let view = cx.entity();
        Dialog::new(title, &self.focus, move |_, cx| {
            view.update(cx, |this, cx| this.act(cx, cancel));
        })
        .width(WIDTH)
    }

    fn dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let updates = self.updates.read(cx);
        let installed = updates.installed();
        Some(match updates.step() {
            Step::Idle | Step::Ready(..) => return None,
            Step::Checking => self.checking(cx),
            Step::Current => self.current(cx),
            Step::CheckFailed => self.check_failed(cx),
            Step::Found(release) => {
                let release = release.clone();
                self.found(&release, installed, cx)
            }
            Step::Loading(_, progress) => {
                let percent = progress.percent();
                self.loading(percent, cx)
            }
            Step::LoadFailed(release, problem) => {
                let (page, problem) = (release.page(), *problem);
                self.load_failed(page, problem, cx)
            }
        })
    }

    fn checking(&self, cx: &mut Context<Self>) -> AnyElement {
        let cancel = Self::button(
            "update-cancel",
            strings::CANCEL,
            ButtonKind::Secondary,
            Updates::dismiss,
            cx,
        );
        self.frame(strings::SEARCHING_TITLE, Updates::dismiss, cx)
            .child(said(strings::CHECKING))
            .buttons([cancel])
            .into_any_element()
    }

    fn current(&self, cx: &mut Context<Self>) -> AnyElement {
        let ok = Self::button(
            "update-ok",
            strings::OK,
            ButtonKind::Primary,
            Updates::dismiss,
            cx,
        );
        self.frame(strings::SEARCHING_TITLE, Updates::dismiss, cx)
            .child(said(strings::up_to_date(VERSION)))
            .buttons([ok])
            .into_any_element()
    }

    fn check_failed(&self, cx: &mut Context<Self>) -> AnyElement {
        let again = Self::button(
            "update-retry",
            strings::TRY_AGAIN,
            ButtonKind::Primary,
            |updates, cx| updates.check(Asked::FromMenu, cx),
            cx,
        );
        let close = Self::button(
            "update-close",
            strings::CLOSE,
            ButtonKind::Secondary,
            Updates::dismiss,
            cx,
        );
        let page = format!("{PROJECT_PAGE}/releases/latest");
        self.frame(strings::SEARCHING_TITLE, Updates::dismiss, cx)
            .child(said(strings::CHECK_FAILED))
            .child(page_link(page))
            .buttons([again, close])
            .into_any_element()
    }

    fn found(&self, release: &Release, installed: bool, cx: &mut Context<Self>) -> AnyElement {
        let version = release.version.to_string();
        let label = if installed {
            strings::UPDATE_NOW
        } else {
            strings::RELEASE_PAGE
        };
        let update = Self::button(
            "update-now",
            label,
            ButtonKind::Primary,
            Updates::install,
            cx,
        );
        let skip = Self::button(
            "update-skip",
            strings::SKIP_VERSION,
            ButtonKind::Secondary,
            Updates::skip,
            cx,
        );
        let later = Self::button(
            "update-later",
            strings::LATER,
            ButtonKind::Secondary,
            Updates::dismiss,
            cx,
        );
        let notes = notes_of(&release.notes);
        let muted = theme::current(cx).colors.muted;
        let after = if installed {
            strings::RESTART_NOTE
        } else {
            strings::PORTABLE_NOTE
        };
        self.frame(strings::UPDATE_TITLE, Updates::dismiss, cx)
            .child(said(strings::newer_version(&version, VERSION)))
            .child(release_notes("update-notes", &notes, cx))
            .child(said(after).text_color(muted))
            .buttons([update, skip, later])
            .into_any_element()
    }

    fn loading(&self, percent: Option<u64>, cx: &mut Context<Self>) -> AnyElement {
        let cancel = Self::button(
            "update-cancel",
            strings::CANCEL,
            ButtonKind::Secondary,
            Updates::cancel,
            cx,
        );
        let text: SharedString = match percent {
            None => strings::UPDATE_LOADING.into(),
            Some(100) => strings::VERIFYING.into(),
            Some(percent) => strings::update_loading(percent).into(),
        };
        let share = percent.map_or(0., |percent| {
            f32::from(u8::try_from(percent).unwrap_or(100))
        });
        let bar = div()
            .id("update-progress")
            .child(progress_bar(share / 100., cx))
            .test_support();
        self.frame(strings::UPDATING_TITLE, Updates::cancel, cx)
            .child(said(text))
            .child(bar)
            .buttons([cancel])
            .into_any_element()
    }

    fn load_failed(
        &self,
        page: String,
        problem: LoadProblem,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let again = Self::button(
            "update-retry",
            strings::TRY_AGAIN,
            ButtonKind::Primary,
            Updates::install,
            cx,
        );
        let close = Self::button(
            "update-close",
            strings::CLOSE,
            ButtonKind::Secondary,
            Updates::dismiss,
            cx,
        );
        self.frame(strings::UPDATE_FAILED_TITLE, Updates::dismiss, cx)
            .child(said(problem.text()))
            .child(page_link(page))
            .buttons([again, close])
            .into_any_element()
    }
}

/// A link to a page of the releases, for when Sluice cannot do it itself.
fn page_link(page: String) -> impl IntoElement {
    let link = Link::new("update-page", strings::RELEASE_PAGE, move |_, _, cx| {
        cx.open_url(&page);
    });
    div().flex().flex_shrink_0().child(link)
}

impl Render for UpdateDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dialog = self.open.then(|| self.dialog(cx)).flatten();
        div().absolute().inset_0().children(dialog)
    }
}
