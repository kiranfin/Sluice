//! Upload on save in the window: which servers are watched, and what the status bar says.

use std::{collections::HashSet, path::PathBuf, sync::Arc};

use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement as _, ParentElement as _, Rgba,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    base::TestSupportExt as _, div, px,
};
use sluice_core::ServerId;

use super::{Shell, queue};
use crate::{
    components::TextButton,
    model::{Conflict, Off, Origin, Phase, SaveStatus, Version, Versions},
    strings, theme,
    views::diff::Opener,
};

/// What the status bar has to say about saved files, the most pressing first.
enum News {
    /// A large change that was left alone.
    Flood,
    /// Files that stayed here; with one, it can be looked at.
    Held(String, Option<Conflict>),
    Trouble(String),
    Arrived(String),
}

impl News {
    fn of(status: &SaveStatus<'_>) -> Option<Self> {
        let report = status.report;
        if report.flood.is_some() {
            return Some(Self::Flood);
        }
        if let Some(first) = report.conflicts.values().next() {
            let count = report.conflicts.len();
            let taken = report.conflicts.values().all(|one| one.taken);
            let text = strings::held_back(count, first.remote.name(), taken);
            let single = (count == 1 && first.there.is_some()).then(|| first.clone());
            return Some(Self::Held(text, single));
        }
        if let Some(trouble) = &report.trouble {
            let text = strings::saves_not_sent(&trouble.names, &trouble.reason, trouble.again);
            return Some(Self::Trouble(text));
        }
        let arrived = &report.arrived;
        (!arrived.is_empty()).then(|| Self::Arrived(strings::saved_up(arrived)))
    }
}

/// A word of the status bar that gives way when the window is narrow.
fn words(id: &'static str, text: impl Into<SharedString>, color: Rgba) -> AnyElement {
    let text = text.into();
    div()
        .id(id)
        .test_support()
        .role(Role::Status)
        .aria_label(text.clone())
        .min_w_0()
        .truncate()
        .text_color(color)
        .child(text)
        .into_any_element()
}

fn off_words(off: &Off) -> String {
    let shown = |folder: &PathBuf| folder.display().to_string();
    match off {
        Off::Missing(folder) => strings::save_folder_missing(&shown(folder)),
        Off::Unreadable(folder) => strings::save_folder_unreadable(&shown(folder)),
        Off::Unwatched => strings::SAVE_UNWATCHED.into(),
    }
}

impl Shell {
    /// Tells upload on save which servers are connected now.
    pub(super) fn watch_folders(&mut self, cx: &mut Context<Self>) {
        // The tab in front first: it decides between servers that link the same folder.
        let front = self.tabs.list.get(self.tabs.front);
        let tabs = front.into_iter().chain(&self.tabs.list);
        let connected = tabs.filter_map(|tab| {
            let session = tab.session.read(cx);
            match (session.phase(), session.chosen()) {
                (Phase::Connected(files), Some(server)) => {
                    Some((server.clone(), Arc::clone(files)))
                }
                _ => None,
            }
        });
        let mut connected: Vec<_> = connected.collect();
        let mut seen = HashSet::new();
        connected.retain(|(server, _)| seen.insert(server.clone()));
        // Anything but idle may still get there, and then what waits goes up.
        let coming: Vec<ServerId> = self
            .tabs
            .list
            .iter()
            .filter_map(|tab| {
                let session = tab.session.read(cx);
                let idle = matches!(session.phase(), Phase::Idle | Phase::Connected(_));
                session.chosen().filter(|_| !idle).cloned()
            })
            .collect();
        let saves = &self.running.saves;
        saves.update(cx, |saves, cx| saves.follow(connected, &coming, cx));
    }

    /// What the status bar says about it for the server in front.
    pub(super) fn save_status(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let session = self.tabs.front().session.read(cx);
        if !matches!(session.phase(), Phase::Connected(_)) {
            return None;
        }
        let server = session.chosen()?.clone();
        let colors = &theme::current(cx).colors;
        let (bad, warn) = (colors.bad, colors.status_changed);
        let saves = self.running.saves.read(cx);
        let status = saves.status(&server)?;
        let line = div()
            .flex()
            .min_w_0()
            .overflow_hidden()
            .items_center()
            .gap(px(8.))
            .px(px(10.));
        if let Some(off) = status.off {
            let off = words("save-off", off_words(off), bad);
            return Some(line.child(off).into_any_element());
        }
        let (paused, news) = (status.paused, News::of(&status));
        let toggle = Self::pause_word(server.clone(), paused, warn, cx);
        let news = news.map(|news| self.news(server, news, cx));
        Some(
            line.child(toggle)
                .children(news.into_iter().flatten())
                .into_any_element(),
        )
    }

    /// The word that says whether it is on; a click pauses it.
    fn pause_word(
        server: ServerId,
        paused: bool,
        warn: Rgba,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (text, label) = if paused {
            (strings::SAVING_PAUSED, strings::RESUME_SAVING)
        } else {
            (strings::SAVING_ON, strings::PAUSE_SAVING)
        };
        let view = cx.entity();
        let toggle = move |_: &_, _: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| {
                let saves = &this.running.saves;
                saves.update(cx, |saves, cx| saves.toggle_pause(&server, cx));
            });
        };
        let word = TextButton::new("save-toggle", text, label, toggle);
        let word = if paused { word.toned(warn) } else { word };
        word.into_any_element()
    }

    /// The word about the last saves, with the button that leads on.
    fn news(&self, server: ServerId, news: News, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let colors = &theme::current(cx).colors;
        let (ok, bad, warn) = (colors.ok, colors.bad, colors.status_changed);
        match news {
            News::Arrived(text) => vec![words("save-news", text, ok)],
            News::Trouble(text) => vec![words("save-news", text, bad)],
            News::Flood => {
                let count = self.running.saves.read(cx).status(&server);
                let count = count.and_then(|status| status.report.flood.as_ref()?.count);
                let text = words("save-news", strings::left_alone(count), warn);
                vec![text, Self::compare_button(server, cx)]
            }
            News::Held(text, single) => {
                let button = match single {
                    Some(conflict) => Self::differences_button(server, conflict, cx),
                    None => Self::compare_button(server, cx),
                };
                vec![words("save-news", text, warn), button]
            }
        }
    }

    fn differences_button(
        server: ServerId,
        conflict: Conflict,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        queue::tool("save-differences", strings::SAVE_DIFFERENCES.get())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.show_held_back(&server, &conflict, cx);
            }))
            .into_any_element()
    }

    fn compare_button(server: ServerId, cx: &mut Context<Self>) -> AnyElement {
        queue::tool("save-compare", strings::COMPARE.get())
            .on_click(cx.listener(move |this, _, window, cx| {
                this.compare_held_back(&server, window, cx);
            }))
            .into_any_element()
    }

    /// The differences of a file that stayed here.
    fn show_held_back(&mut self, server: &ServerId, conflict: &Conflict, cx: &mut Context<Self>) {
        let Some(files) = self.running.saves.read(cx).connection(server) else {
            return;
        };
        let Some(profile) = self.catalog.read(cx).server(server) else {
            return;
        };
        let place = conflict
            .remote
            .parent()
            .unwrap_or_else(sluice_core::RemotePath::root);
        let versions = Versions {
            name: conflict.remote.name().to_owned(),
            place: place.as_str().to_owned().into(),
            old: Version {
                title: profile.name.clone().into(),
                stamp: conflict.there,
                source: Origin::Server(files, conflict.remote.clone()),
            },
            new: Version {
                title: strings::THIS_PC.into(),
                stamp: Some(conflict.here),
                source: Origin::Local(conflict.local.clone()),
            },
        };
        self.show_differences(&versions, Opener::Files, cx);
    }

    /// Compares the pair that holds what was left alone.
    fn compare_held_back(
        &mut self,
        server: &ServerId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let saves = self.running.saves.read(cx);
        let Some(status) = saves.status(server) else {
            return;
        };
        let pair = if let Some(flood) = &status.report.flood {
            Some((flood.local.clone(), flood.remote.clone()))
        } else {
            let first = status.report.conflicts.keys().next();
            first.and_then(|local| saves.pair_around(server, local))
        };
        let Some((local, remote)) = pair else {
            return;
        };
        let saves = &self.running.saves;
        saves.update(cx, |saves, cx| saves.take_up_flood(server, cx));
        let files = &self.tabs.front().files;
        files.update(cx, |files, cx| {
            files.compare_folders(local, remote, window, cx);
        });
    }
}
