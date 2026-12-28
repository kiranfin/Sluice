//! The buttons at the bottom of the dialog.

use gpui_kit::Context;

use super::{Servers, ask::Next};
use crate::{
    components::{ActionButton, ButtonKind},
    strings,
};

impl Servers {
    pub(super) fn footer(&self, cx: &mut Context<Self>) -> Vec<ActionButton> {
        let connect = ActionButton::new("submit", strings::CONNECT, ButtonKind::Primary)
            .on_click(cx.listener(|this, _, window, cx| this.connect(window, cx)));
        let save = self.form.dirty(cx).then(|| {
            ActionButton::new("save", strings::SAVE, ButtonKind::Secondary).on_click(cx.listener(
                |this, _, window, cx| {
                    this.save(window, cx);
                },
            ))
        });
        let duplicate = self.form.editing.clone().map(|id| {
            ActionButton::new("duplicate", strings::DUPLICATE, ButtonKind::Secondary).on_click(
                cx.listener(move |this, _, window, cx| {
                    this.go(Next::Copy(id.clone()), window, cx);
                }),
            )
        });
        let close = ActionButton::new("close-manager", strings::CLOSE, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.go(Next::Close, window, cx)));
        [Some(connect), save, duplicate, Some(close)]
            .into_iter()
            .flatten()
            .collect()
    }
}
