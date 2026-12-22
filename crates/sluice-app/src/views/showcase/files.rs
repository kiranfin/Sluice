//! The two file lists with the floating action bar, filled with sample data.

use std::{ops::Range, rc::Rc};

use gpui_kit::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement as _, Styled as _, div, px,
};

use super::{Showcase, Side, sample};
use crate::{
    components::{
        ActionButton, ButtonKind, FileRow, Status, file_list, floating, panel, transfer_popover,
    },
    strings, theme,
};

pub(super) fn header(
    showcase: &Showcase,
    cx: &mut Context<Showcase>,
) -> (AnyElement, Vec<AnyElement>) {
    let ok = theme::current(cx).colors.ok;
    let title = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .text_size(px(22.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(sample::SERVER_NAME),
        )
        .child(div().text_color(ok).child(strings::CONNECTED_SAFELY))
        .into_any_element();
    let terminal = ActionButton::new("terminal", strings::TERMINAL, ButtonKind::Quiet);
    let transfers = ActionButton::new("show-transfers", strings::TRANSFERS, ButtonKind::Quiet)
        .held(showcase.transfers_open)
        .on_click(cx.listener(|this, _, _, cx| {
            this.transfers_open = !this.transfers_open;
            cx.notify();
        }));
    (
        title,
        vec![terminal.into_any_element(), transfers.into_any_element()],
    )
}

pub(super) fn transfers(cx: &Context<Showcase>) -> AnyElement {
    transfer_popover(&sample::transfers(), cx)
}

pub(super) fn render(showcase: &Showcase, cx: &mut Context<Showcase>) -> AnyElement {
    let local = panel(
        "local",
        strings::THIS_PC,
        sample::LOCAL_PATH,
        list(showcase, Side::Local, cx),
        cx,
    );
    let remote = panel(
        "remote",
        strings::SERVER,
        sample::REMOTE_PATH,
        list(showcase, Side::Remote, cx),
        cx,
    );
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .flex()
        .gap(px(14.))
        .child(local)
        .child(remote)
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(18.))
                .flex()
                .justify_center()
                .child(action_bar(showcase, cx)),
        )
        .into_any_element()
}

fn list(showcase: &Showcase, side: Side, cx: &mut Context<Showcase>) -> AnyElement {
    let (id, files, scroll) = match side {
        Side::Local => ("local-files", &showcase.local, &showcase.local_scroll),
        Side::Remote => ("remote-files", &showcase.remote, &showcase.remote_scroll),
    };
    let count = files.len();
    let files = Rc::clone(files);
    let rows = cx.processor(
        move |this, range: Range<usize>, _, cx: &mut Context<Showcase>| {
            range
                .filter_map(|index| {
                    let entry = files.get(index)?.clone();
                    let selected = this.selected == Some((side, index));
                    let select = cx.listener(move |this, _, _, cx| {
                        let clicked = Some((side, index));
                        this.selected = if this.selected == clicked {
                            None
                        } else {
                            clicked
                        };
                        cx.notify();
                    });
                    Some(FileRow::new((id, index), entry, selected, select))
                })
                .collect()
        },
    );
    file_list(id, count, scroll, rows)
}

fn action_bar(showcase: &Showcase, cx: &mut Context<Showcase>) -> AnyElement {
    let bar = floating(cx)
        .flex()
        .items_center()
        .gap(px(6.))
        .min_h(px(60.))
        .pl(px(20.))
        .pr(px(7.))
        .py(px(7.));
    let show_transfers = cx.listener(|this: &mut Showcase, _, _, cx| {
        this.transfers_open = true;
        cx.notify();
    });
    let selected = showcase.selected.and_then(|(side, index)| {
        let files = match side {
            Side::Local => &showcase.local,
            Side::Remote => &showcase.remote,
        };
        Some((side, files.get(index)?))
    });
    let Some((side, entry)) = selected else {
        let changed = showcase
            .local
            .iter()
            .filter(|entry| matches!(entry.status, Some(Status::New | Status::Changed)))
            .count();
        let upload = ActionButton::new("upload-all", strings::UPLOAD_ALL, ButtonKind::Primary)
            .on_click(show_transfers);
        return bar
            .child(div().pr(px(14.)).child(strings::changed_files(changed)))
            .child(upload)
            .into_any_element();
    };
    let transfer = match side {
        Side::Local => strings::UPLOAD,
        Side::Remote => strings::DOWNLOAD,
    };
    bar.child(
        div()
            .max_w(px(220.))
            .truncate()
            .pr(px(8.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(entry.name.clone()),
    )
    .child(ActionButton::new(
        "rename",
        strings::RENAME,
        ButtonKind::Quiet,
    ))
    .child(ActionButton::new(
        "delete",
        strings::DELETE,
        ButtonKind::QuietDanger,
    ))
    .children(
        (side == Side::Remote).then(|| ActionButton::new("edit", strings::EDIT, ButtonKind::Quiet)),
    )
    .child(ActionButton::new("transfer", transfer, ButtonKind::Primary).on_click(show_transfers))
    .into_any_element()
}
