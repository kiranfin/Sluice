//! A list of the saved servers below the headings of their groups, as the sidebar and the
//! server management show it.

use gpui_kit::{App, Entity};
use sluice_core::{ServerProfile, grouped};

use crate::{components::GroupHeading, model::Catalog};

/// One line of such a list.
pub(crate) enum ServerLine {
    /// Where a group begins.
    Group(GroupHeading),
    /// Where the next group begins in a list without headings.
    Divider,
    /// A server with its place in the saved list, and whether it stands below a heading.
    Server(usize, Box<ServerProfile>, bool),
}

/// The lines of the list. Headings fold their group, which keeps only what `stays`; without
/// headings everything is shown. `id` names the headings for tests and scripts.
pub(crate) fn server_lines(
    catalog: &Entity<Catalog>,
    id: &'static str,
    headings: bool,
    stays: impl Fn(&ServerProfile) -> bool,
    cx: &App,
) -> Vec<ServerLine> {
    let read = catalog.read(cx);
    let folded = &read.settings().layout.folded_groups;
    let mut lines = Vec::new();
    for (place, group) in grouped(read.servers()).into_iter().enumerate() {
        match group.name {
            Some(name) if headings => {
                let heading = heading((id, place), name, folded.contains(name), catalog);
                lines.push(ServerLine::Group(heading));
            }
            _ if place > 0 => lines.push(ServerLine::Divider),
            _ => {}
        }
        let shown = if headings {
            group.shown(folded, &stays)
        } else {
            group.servers.clone()
        };
        let indented = headings && group.name.is_some();
        lines.extend(
            shown.into_iter().map(|(index, server)| {
                ServerLine::Server(index, Box::new(server.clone()), indented)
            }),
        );
    }
    lines
}

fn heading(
    id: (&'static str, usize),
    name: &str,
    folded: bool,
    catalog: &Entity<Catalog>,
) -> GroupHeading {
    let (catalog, group) = (catalog.clone(), name.to_owned());
    GroupHeading::new(id, name.to_owned(), folded, move |_, _, cx| {
        catalog.update(cx, |catalog, cx| {
            catalog.change_settings(|settings| settings.layout.fold_group(&group, !folded), cx);
        });
    })
}
