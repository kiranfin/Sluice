//! Zooming, and drawing vector graphics anew for the size they are shown at.

use std::sync::Arc;

use gpui_kit::{Context, Window};
use sluice_core::zoom_step;

use super::{Abort, PreviewView, Ready, State, stage};
use crate::model::{Refusal, ShownPicture, redraw};

impl PreviewView {
    pub(super) fn ready(&mut self) -> Option<&mut Ready> {
        match &mut self.open.as_mut()?.state {
            State::Ready(ready) => Some(ready),
            _ => None,
        }
    }

    pub(super) fn zoom_to(
        &mut self,
        zoom: Option<u16>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(ready) = self.ready() else {
            return;
        };
        ready.zoom = zoom;
        self.draw_anew(window, cx);
        cx.notify();
    }

    pub(super) fn zoom_step(&mut self, larger: bool, window: &mut Window, cx: &mut Context<Self>) {
        let room = self.room;
        let Some(ready) = self.ready() else {
            return;
        };
        let percent = stage::scale(ready, room) * 100.;
        if let Some(step) = zoom_step(percent, larger) {
            self.zoom_to(Some(step), window, cx);
        }
    }

    /// Draws vector graphics for the size they are shown at, so that they stay sharp. Until
    /// that is done, the image on screen is stretched.
    fn draw_anew(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (room, program) = (self.room, self.program.clone());
        let screen = window.scale_factor();
        let Some(ready) = self.ready() else {
            return;
        };
        let wanted = stage::scale(ready, room) * screen;
        let Some(vector) = ready.picture.vector.clone() else {
            return;
        };
        if (vector.scale - wanted).abs() < 0.01 {
            ready.redraw = None;
            return;
        }
        let abort = Abort::default();
        let stop = Arc::clone(&abort.stop);
        let drawing = cx.spawn(async move |this, cx| {
            let drawn = redraw(vector, wanted, program, stop, cx).await;
            this.update(cx, |this, cx| this.drawn(drawn, cx)).ok();
        });
        ready.redraw = Some((abort, drawing));
    }

    fn drawn(&mut self, drawn: Result<ShownPicture, Refusal>, cx: &mut Context<Self>) {
        let Some(ready) = self.ready() else {
            return;
        };
        match drawn {
            Ok(picture) => {
                let before = std::mem::replace(&mut ready.picture, picture);
                cx.drop_image(before.image, None);
            }
            // The stretched image stays.
            Err(refusal) => tracing::warn!(?refusal, "a picture was not drawn anew"),
        }
        cx.notify();
    }
}
