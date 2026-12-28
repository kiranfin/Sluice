//! The word in the status bar about the command after upload.

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _, Role,
    StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _, div,
};
use sluice_core::ServerId;

use super::{Shell, after_upload::Said, status_bar::part};
use crate::{
    components::{ActionButton, ButtonKind, TextButton},
    model::Phase,
    strings, theme,
};

impl Shell {
    /// What the status bar says about it for the server in front.
    pub(super) fn follower_status(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let session = self.tabs.front().session.read(cx);
        if !matches!(session.phase(), Phase::Connected(_)) {
            return None;
        }
        let server = session.chosen()?.clone();
        let command = self.follower(&server, cx)?;
        match self.running.after.said(&server)? {
            said @ (Said::Offer | Said::Missing(_)) => {
                let busy = self.transfers.read(cx).uploads_of(&server).under_way > 0;
                (!busy).then(|| Self::follower_button(server, &command.name, said, cx))
            }
            Said::Running(run) | Said::Done(run) | Said::Failed(run) => {
                self.follower_word(server, run, cx)
            }
        }
    }

    /// The offer to run it, after what stands in the way of running it by itself.
    fn follower_button(
        server: ServerId,
        name: &str,
        said: Said,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = &theme::current(cx).colors;
        let (text, color, label) = match said {
            Said::Missing(count) => (
                strings::not_run_missing(count),
                colors.status_changed,
                strings::RUN_ANYWAY.to_owned(),
            ),
            _ => (
                strings::ALL_UPLOADED.to_owned(),
                colors.muted,
                strings::run_named(name),
            ),
        };
        let words = div()
            .id("after-upload")
            .test_support()
            .role(Role::Status)
            .aria_label(text.clone())
            .text_color(color)
            .child(text);
        let run = ActionButton::new("after-run", label, ButtonKind::Secondary)
            .small()
            .on_click(cx.listener(move |this, _, _, cx| this.run_follower(&server, cx)));
        part().child(words).child(run).into_any_element()
    }

    /// How its run stands; a click shows the output.
    fn follower_word(
        &self,
        server: ServerId,
        id: u64,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let run = self.running.runs.read(cx).get(id)?;
        let name = &run.command.name;
        let colors = &theme::current(cx).colors;
        let (text, tone) = match self.running.after.said(&server)? {
            Said::Done(_) => (strings::went_well(name), Some(colors.ok)),
            Said::Failed(_) => (strings::went_wrong(name), Some(colors.bad)),
            _ => (strings::still_running(name), None),
        };
        let view = cx.entity();
        let show = move |_: &_, window: &mut _, cx: &mut gpui_kit::App| {
            view.update(cx, |this, cx| this.show_follower(&server, id, window, cx));
        };
        let word = TextButton::new("after-state", text, strings::SHOW_OUTPUT, show);
        let word = match tone {
            Some(tone) => word.toned(tone),
            None => word,
        };
        Some(part().child(word).into_any_element())
    }
}
