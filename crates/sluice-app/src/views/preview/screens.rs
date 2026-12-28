//! What is in the middle of the card: the picture, how far it is, or why there is none.

use std::io::ErrorKind;

use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, Pixels, SharedString, Size,
    Styled as _, div, px,
};
use sluice_core::{MOST_PIXELS, PictureKind};
use sluice_remote::RemoteError;

use super::{Open, PreviewView, State, stage};
use crate::{
    components::{ActionButton, ButtonKind, icon, progress_bar, state_screen, warning_strip},
    format,
    model::{PictureNote, Place, Refusal, Unread},
    strings, theme,
};

/// A way out of a screen without picture.
#[derive(Clone, Copy)]
enum Way {
    Cancel,
    Again,
    Download,
}

/// What is said instead of a picture, and which ways lead on.
struct Why {
    sign: &'static str,
    heading: String,
    details: SharedString,
    again: bool,
    download: bool,
}

impl Why {
    fn of(refusal: &Refusal, name: &str) -> Self {
        match refusal {
            Refusal::Unread(unread) => Self::unread(unread, name),
            Refusal::FileTooLarge { size, most } => Self::refused(
                strings::picture_too_large(name),
                strings::picture_file_too_large(&format::size(*size), &format::size(*most)),
            ),
            Refusal::TooManyPixels { width, height } => Self::refused(
                strings::picture_too_large(name),
                strings::picture_too_many_pixels(*width, *height, MOST_PIXELS),
            ),
            Refusal::NotShown(kind) => Self {
                sign: "image",
                ..Self::refused(
                    strings::picture_not_shown(name),
                    strings::picture_kind_not_shown(kind.label()),
                )
            },
            Refusal::Broken(Some(PictureKind::Svg)) => Self::refused(
                strings::picture_is_broken(name),
                strings::SVG_NOT_DRAWN.into(),
            ),
            Refusal::Broken(Some(kind)) => Self::refused(
                strings::picture_is_broken(name),
                strings::picture_broken(kind.label()),
            ),
            Refusal::Broken(None) => Self::refused(
                strings::picture_unknown(name),
                strings::PICTURE_UNKNOWN_BODY.into(),
            ),
            Refusal::TooSlow => Self::refused(
                strings::picture_too_slow(name),
                strings::PICTURE_TOO_SLOW_BODY.into(),
            ),
        }
    }

    /// The file is there, only not for the preview, so it can still be downloaded.
    fn refused(heading: String, details: String) -> Self {
        Self {
            sign: "warn",
            heading,
            details: details.into(),
            again: false,
            download: true,
        }
    }

    fn unread(unread: &Unread, name: &str) -> Self {
        let denied = match unread {
            Unread::Server(error) => matches!(error, RemoteError::PermissionDenied),
            Unread::Local(error) => error.kind() == ErrorKind::PermissionDenied,
        };
        let (heading, details) = match unread {
            Unread::Server(_) if denied => (
                strings::picture_unreadable(name),
                strings::PICTURE_DENIED.into(),
            ),
            Unread::Server(error) => (
                strings::picture_not_loaded(name),
                strings::transfer_error(error),
            ),
            Unread::Local(error) => (
                strings::picture_unreadable(name),
                strings::unread(error.kind()).into(),
            ),
        };
        Self {
            sign: if denied { "lock" } else { "warn" },
            heading,
            details,
            again: true,
            // What may not be read cannot be downloaded either.
            download: !denied,
        }
    }
}

fn note_text(note: PictureNote) -> &'static str {
    match note {
        PictureNote::FirstFrameOnly => strings::FIRST_FRAME_ONLY.get(),
        PictureNote::ScaledDown => strings::SCALED_DOWN.get(),
        PictureNote::Incomplete => strings::PICTURE_INCOMPLETE.get(),
    }
}

impl PreviewView {
    pub(super) fn body(open: &Open, room: Size<Pixels>, cx: &mut Context<Self>) -> AnyElement {
        match &open.state {
            State::Loading => Self::loading(open, cx),
            State::Refused(refusal) => Self::refused(open, refusal, cx),
            State::Ready(ready) => {
                let note = ready.picture.note;
                let note = note.map(|note| warning_strip(note_text(note), None, cx));
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .children(note)
                    .child(stage::stage(ready, room, cx))
                    .into_any_element()
            }
        }
    }

    fn loading(open: &Open, cx: &mut Context<Self>) -> AnyElement {
        let (done, total) = open.abort.control.progress();
        #[allow(clippy::cast_precision_loss, reason = "only for a bar on screen")]
        let share = if total > 0 {
            done as f32 / total as f32
        } else {
            0.
        };
        let name = open.gallery.entry().map(|entry| entry.name.clone());
        let buttons = vec![Self::button(Way::Cancel, ButtonKind::Secondary, cx)];
        state_screen(
            "preview-loading",
            Some(progress_bar(share, cx)),
            strings::PICTURE_LOADING,
            name.map(SharedString::from),
            buttons,
            cx,
        )
    }

    fn refused(open: &Open, refusal: &Refusal, cx: &mut Context<Self>) -> AnyElement {
        let name = open.gallery.entry().map_or("", |entry| &entry.name);
        let why = Why::of(refusal, name);
        let mut ways = Vec::new();
        ways.extend(why.again.then_some(Way::Again));
        let remote = matches!(open.gallery.place, Place::Remote(_));
        ways.extend((remote && why.download).then_some(Way::Download));
        let buttons = ways.into_iter().enumerate().map(|(index, way)| {
            let kind = if index == 0 {
                ButtonKind::Primary
            } else {
                ButtonKind::Secondary
            };
            Self::button(way, kind, cx)
        });
        let buttons = buttons.collect();
        let c = &theme::current(cx).colors;
        let color = match why.sign {
            "image" => c.muted,
            _ => c.status_changed,
        };
        let sign = icon(why.sign, color).size(px(28.));
        state_screen(
            "preview-refused",
            Some(sign.into_any_element()),
            why.heading,
            [why.details],
            buttons,
            cx,
        )
    }

    fn button(way: Way, kind: ButtonKind, cx: &mut Context<Self>) -> ActionButton {
        let (id, label) = match way {
            Way::Cancel => ("preview-cancel", strings::CANCEL),
            Way::Again => ("preview-again", strings::RETRY),
            Way::Download => ("preview-fetch", strings::DOWNLOAD),
        };
        let click = cx.listener(move |this, _, window, cx| match way {
            Way::Cancel => this.close(cx),
            Way::Again => this.retry(window, cx),
            Way::Download => this.download(cx),
        });
        ActionButton::new(id, label, kind).on_click(click)
    }
}
