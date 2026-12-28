//! The list of pages in the settings and what is on them.

use gpui_kit::{
    AnyElement, Context, Entity, IntoElement as _, ParentElement as _, Styled as _, Window, div, px,
};
use sluice_core::{
    Accent, ColorScheme, Density, EditWith, EditorFontSize, LanguageChoice, Motion, Panes,
    TerminalPlace, Typeface,
};

use super::{
    Listening, Open, SettingsDialog, SettingsPage,
    accent::OwnAccent,
    options::{
        ACCENTS, AccentPick, DENSITIES, EDIT_WITH, EDITOR_SIZES, LARGEST_VERSION, PANES, PLACES,
        VERSIONS_PER_FILE, VERSIONS_TOTAL, languages, schemes,
    },
};
use crate::{
    components::{CheckRow, Choice, Segmented, form_row},
    model::Catalog,
    strings,
};

/// Every page has this height, so that the dialog does not jump.
const HEIGHT: f32 = 480.;
const PAGES_WIDTH: f32 = 150.;

/// The select fields, which live as long as the dialog is open.
pub(super) struct Choices {
    language: Choice<LanguageChoice>,
    scheme: Choice<ColorScheme>,
    accent: Choice<AccentPick>,
    /// The color wheel, while the accent is one's own.
    pub(super) wheel: Option<OwnAccent>,
    typeface: Choice<Typeface>,
    density: Choice<Density>,
    panes: Choice<Panes>,
    place: Choice<TerminalPlace>,
    pub(super) edit_with: Choice<EditWith>,
    pub(super) editor_size: Choice<EditorFontSize>,
    pub(super) per_file: Choice<u32>,
    pub(super) largest: Choice<u32>,
    pub(super) total: Choice<u32>,
}

impl Choices {
    pub(super) fn new(
        catalog: &Entity<Catalog>,
        window: &mut Window,
        cx: &mut Context<SettingsDialog>,
    ) -> Self {
        let catalog = catalog.read(cx);
        let settings = catalog.settings();
        let (look, panes) = (settings.appearance.clone(), settings.layout.panes);
        let language = settings.language;
        let place = settings.layout.terminal_place;
        let (edit_with, size) = (settings.edit_with, settings.editor_font_size);
        let limits = settings.versions;
        let schemes = schemes(catalog.schemes());
        let (accent, wheel) = accent_choices(look.accent, window, cx);
        macro_rules! choice {
            ($options:expr, $chosen:expr, $($field:ident).+) => {
                Choice::new(
                    &$options,
                    &$chosen,
                    |this: &mut SettingsDialog, value, _, cx| {
                        this.change(|settings| settings.$($field).+.clone_from(&value), cx);
                    },
                    window,
                    cx,
                )
            };
        }
        let typefaces = [Typeface::Geist, Typeface::SegoeUi, Typeface::Figtree]
            .map(|face| (face, face.family()));
        Self {
            language: choice!(languages(), language, language),
            scheme: choice!(schemes, look.scheme, appearance.scheme),
            accent,
            wheel,
            typeface: choice!(typefaces, look.typeface, appearance.typeface),
            density: choice!(DENSITIES, look.density, appearance.density),
            panes: choice!(PANES, panes, layout.panes),
            place: choice!(PLACES, place, layout.terminal_place),
            edit_with: choice!(EDIT_WITH, edit_with, edit_with),
            editor_size: choice!(EDITOR_SIZES, size, editor_font_size),
            per_file: choice!(VERSIONS_PER_FILE, limits.per_file, versions.per_file),
            largest: choice!(LARGEST_VERSION, limits.largest_mb, versions.largest_mb),
            total: choice!(VERSIONS_TOTAL, limits.total_mb, versions.total_mb),
        }
    }
}

/// The select field of the accent and the wheel below it.
fn accent_choices(
    accent: Accent,
    window: &mut Window,
    cx: &mut Context<SettingsDialog>,
) -> (Choice<AccentPick>, Option<OwnAccent>) {
    let choice = Choice::new(
        &ACCENTS,
        &AccentPick::of(accent),
        SettingsDialog::pick_accent,
        window,
        cx,
    );
    (choice, OwnAccent::of(accent, window, cx))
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
            (SettingsPage::Look, strings::PAGE_LOOK.get()),
            (SettingsPage::Layout, strings::PAGE_LAYOUT.get()),
            (SettingsPage::Editor, strings::PAGE_EDITOR.get()),
            (SettingsPage::Versions, strings::PAGE_VERSIONS.get()),
            (SettingsPage::Keys, strings::PAGE_KEYS.get()),
            (SettingsPage::Updates, strings::PAGE_UPDATES.get()),
        ];
        let view = cx.entity();
        let list = Segmented::new("settings-page", &options, page, move |picked, _, cx| {
            view.update(cx, |this, cx| {
                if picked == SettingsPage::Versions {
                    this.count_versions(cx);
                }
                if let Some(Open::Settings { page, .. }) = &mut this.open {
                    *page = picked;
                    this.listening = Listening::default();
                    cx.notify();
                }
            });
        })
        .vertical();
        let content = match page {
            SettingsPage::Look => Self::look(choices, self.calm(cx), cx),
            SettingsPage::Layout => self.layout(choices, cx),
            SettingsPage::Editor => self.editor(choices, cx),
            SettingsPage::Versions => self.versions(choices, cx),
            SettingsPage::Keys => self.keys(cx),
            SettingsPage::Updates => self.update_page(cx),
        };
        div()
            .h(px(HEIGHT))
            .flex()
            .gap(px(16.))
            .child(div().w(px(PAGES_WIDTH)).flex_shrink_0().child(list))
            .child(div().flex_1().min_w_0().child(content))
            .into_any_element()
    }

    /// Whether things stay still that could move.
    fn calm(&self, cx: &mut Context<Self>) -> AnyElement {
        CheckRow::new(
            "reduce-motion",
            strings::REDUCE_MOTION,
            self.catalog.read(cx).settings().motion == Motion::Reduced,
            cx.listener(|this, _, _, cx| {
                this.change(
                    |s| {
                        s.motion = match s.motion {
                            Motion::Full => Motion::Reduced,
                            Motion::Reduced => Motion::Full,
                        };
                    },
                    cx,
                );
            }),
        )
        .detail(strings::REDUCE_MOTION_DETAIL)
        .into_any_element()
    }

    fn look(choices: &Choices, calm: AnyElement, cx: &mut Context<Self>) -> AnyElement {
        let wheel = choices.wheel.as_ref().map(OwnAccent::row);
        let rows = [
            Some(form_row(
                strings::LANGUAGE,
                choices
                    .language
                    .element("choice-language", strings::LANGUAGE),
            )),
            Some(form_row(
                strings::SCHEME,
                choices.scheme.element("choice-scheme", strings::SCHEME),
            )),
            Some(form_row(
                strings::ACCENT,
                choices.accent.element("choice-accent", strings::ACCENT),
            )),
            wheel,
            Some(form_row(
                strings::TYPEFACE,
                choices
                    .typeface
                    .element("choice-typeface", strings::TYPEFACE),
            )),
            Some(form_row(
                strings::DENSITY,
                choices.density.element("choice-density", strings::DENSITY),
            )),
            Some(calm),
            Some(Self::own_schemes(cx)),
        ];
        column(rows.into_iter().flatten())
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
        let message = CheckRow::new(
            "queue-message",
            strings::QUEUE_MESSAGE,
            !settings.no_queue_message,
            cx.listener(|this, _, _, cx| {
                this.change(|s| s.no_queue_message = !s.no_queue_message, cx);
            }),
        );
        column([
            form_row(
                strings::PANES,
                choices.panes.element("choice-panes", strings::PANES),
            ),
            form_row(
                strings::TERMINAL,
                choices.place.element("choice-terminal", strings::TERMINAL),
            ),
            sidebar.into_any_element(),
            bottom.into_any_element(),
            hidden.into_any_element(),
            message.into_any_element(),
        ])
    }
}

fn column(rows: impl IntoIterator<Item = AnyElement>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .children(rows)
        .into_any_element()
}
