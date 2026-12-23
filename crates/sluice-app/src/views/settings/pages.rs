//! The list of pages in the settings and what is on them.

use gpui_kit::{
    AnyElement, Context, Entity, IntoElement, ParentElement as _, Rgba, SharedString, Styled as _,
    Window, div, px,
};
use sluice_core::{Accent, ColorScheme, Density, Panes, Typeface};

use super::{
    Open, SettingsDialog, SettingsPage,
    options::{ACCENTS, DENSITIES, PANES, SCHEMES},
};
use crate::{
    components::{CheckRow, Choice, Segmented, form_row},
    model::Catalog,
    strings, theme,
    views::{
        files::Command,
        keys::{Action, Keys, TerminalKey},
    },
};

/// Every page has this height, so that the dialog does not jump.
const HEIGHT: f32 = 260.;
const PAGES_WIDTH: f32 = 150.;

/// The select fields, which live as long as the dialog is open.
pub(super) struct Choices {
    scheme: Choice<ColorScheme>,
    accent: Choice<Accent>,
    typeface: Choice<Typeface>,
    density: Choice<Density>,
    panes: Choice<Panes>,
}

impl Choices {
    pub(super) fn new(
        catalog: &Entity<Catalog>,
        window: &mut Window,
        cx: &mut Context<SettingsDialog>,
    ) -> Self {
        let settings = catalog.read(cx).settings();
        let (look, panes) = (settings.appearance, settings.layout.panes);
        macro_rules! choice {
            ($options:expr, $chosen:expr, $($field:ident).+) => {
                Choice::new(
                    &$options,
                    &$chosen,
                    |this: &mut SettingsDialog, value, _, cx| {
                        this.change(|settings| settings.$($field).+ = value, cx);
                    },
                    window,
                    cx,
                )
            };
        }
        let typefaces = [Typeface::Geist, Typeface::SegoeUi, Typeface::Figtree]
            .map(|face| (face, face.family()));
        Self {
            scheme: choice!(SCHEMES, look.scheme, appearance.scheme),
            accent: choice!(ACCENTS, look.accent, appearance.accent),
            typeface: choice!(typefaces, look.typeface, appearance.typeface),
            density: choice!(DENSITIES, look.density, appearance.density),
            panes: choice!(PANES, panes, layout.panes),
        }
    }
}

impl SettingsDialog {
    /// The list of pages with the chosen one beside it.
    pub(super) fn pages(
        &self,
        page: SettingsPage,
        choices: &Choices,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let options = [
            (SettingsPage::Look, strings::PAGE_LOOK),
            (SettingsPage::Layout, strings::PAGE_LAYOUT),
            (SettingsPage::Editor, strings::PAGE_EDITOR),
            (SettingsPage::Keys, strings::PAGE_KEYS),
        ];
        let view = cx.entity();
        let list = Segmented::new("settings-page", &options, page, move |picked, _, cx| {
            view.update(cx, |this, cx| {
                if let Some(Open::Settings { page, .. }) = &mut this.open {
                    *page = picked;
                    cx.notify();
                }
            });
        })
        .vertical();
        let content = match page {
            SettingsPage::Look => Self::look(choices),
            SettingsPage::Layout => self.layout(choices, cx),
            SettingsPage::Editor => self.editor(cx),
            SettingsPage::Keys => Self::keys(cx),
        };
        div()
            .h(px(HEIGHT))
            .flex()
            .gap(px(16.))
            .child(div().w(px(PAGES_WIDTH)).flex_shrink_0().child(list))
            .child(div().flex_1().min_w_0().child(content))
            .into_any_element()
    }

    fn look(choices: &Choices) -> AnyElement {
        column([
            form_row(strings::SCHEME, choices.scheme.element("choice-scheme")),
            form_row(strings::ACCENT, choices.accent.element("choice-accent")),
            form_row(
                strings::TYPEFACE,
                choices.typeface.element("choice-typeface"),
            ),
            form_row(strings::DENSITY, choices.density.element("choice-density")),
        ])
    }

    fn layout(&self, choices: &Choices, cx: &mut Context<Self>) -> AnyElement {
        let catalog = self.catalog.read(cx);
        let settings = catalog.settings();
        let sidebar = CheckRow::new(
            "show-sidebar",
            strings::SHOW_SIDEBAR,
            settings.layout.sidebar,
            cx.listener(|this, _, _, cx| {
                this.change(|s| s.layout.sidebar = !s.layout.sidebar, cx);
            }),
        );
        let hidden = CheckRow::new(
            "show-hidden",
            strings::SHOW_HIDDEN_FILES,
            settings.show_hidden,
            cx.listener(|this, _, _, cx| {
                this.change(|s| s.show_hidden = !s.show_hidden, cx);
            }),
        );
        let bottom = CheckRow::new(
            "show-bottom",
            strings::SHOW_BOTTOM,
            self.transfers.read(cx).is_open(),
            cx.listener(|this, _, _, cx| {
                this.transfers.update(cx, |transfers, cx| {
                    let open = !transfers.is_open();
                    transfers.set_open(open, cx);
                });
            }),
        );
        column([
            form_row(strings::PANES, choices.panes.element("choice-panes")),
            sidebar.into_any_element(),
            bottom.into_any_element(),
            hidden.into_any_element(),
        ])
    }

    /// Every key: what the window does on the left, the files on the right.
    fn keys(cx: &mut Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let window = Action::ALL
            .into_iter()
            .map(|action| (action.label(), action.keys()));
        let terminal = TerminalKey::ALL
            .into_iter()
            .map(|key| (key.label(), key.keys()));
        let files = Command::ALL
            .into_iter()
            .filter_map(|command| Some((command.label(), command.keys()?)));
        div()
            .flex()
            .gap(px(20.))
            .child(key_column(window.chain(terminal), muted))
            .child(key_column(files, muted))
            .into_any_element()
    }
}

fn key_column(keys: impl Iterator<Item = (&'static str, Keys)>, muted: Rgba) -> impl IntoElement {
    let lines = keys.map(|(label, keys)| {
        let label: SharedString = label.trim_end_matches(" …").to_owned().into();
        div()
            .flex()
            .justify_between()
            .gap(px(8.))
            .py(px(2.))
            .child(div().min_w_0().truncate().child(label))
            .child(div().flex_shrink_0().text_color(muted).child(keys.label()))
    });
    div().flex_1().min_w_0().text_size(px(12.)).children(lines)
}

fn column<const N: usize>(rows: [AnyElement; N]) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .children(rows)
        .into_any_element()
}
