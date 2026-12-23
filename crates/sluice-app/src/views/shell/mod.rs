//! The window: title line with menus and tabs and the toolbar above, servers on the left,
//! the page of the front tab beside them and the status bar below.

mod closing;
mod connect;
mod dock;
mod edit_dialog;
mod editing;
mod lines;
mod menus;
mod queue;
mod shortcuts;
mod sidebar;
mod status_bar;
mod tab_bar;
mod tabs;
mod toolbar;

use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, FocusHandle, FontFeatures, IntoElement,
    ParentElement as _, Render, Styled as _, Subscription, Window, div,
    prelude::FluentBuilder as _, px, relative,
};
use sluice_core::ServerId;

use super::{
    gallery::Gallery,
    servers::{Servers, ServersEvent},
    settings::SettingsDialog,
};
use crate::{
    components::{OpenMenu, strip},
    model::{Catalog, Edits, Phase, Transfers},
    services::Services,
    theme,
};
use closing::Closing;
use dock::Lower;
use menus::Menu;
use tabs::Tabs;

/// Which page is on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Files,
    Gallery,
}

/// Root view of the app.
pub struct Shell {
    services: Services,
    catalog: Entity<Catalog>,
    transfers: Entity<Transfers>,
    edits: Entity<Edits>,
    tabs: Tabs,
    page: Page,
    /// What the lower area shows.
    lower: Lower,
    /// Whether the server management lies over the page.
    managing: bool,
    servers: Entity<Servers>,
    gallery: Entity<Gallery>,
    /// The settings and about dialogs.
    settings: Entity<SettingsDialog>,
    /// The open menu of the title line.
    menu: Option<(Menu, OpenMenu)>,
    /// The menu that was open when the button went down on a menu title.
    pressed_menu: Option<Menu>,
    /// The open menu of the right mouse button on a tab or a server.
    context: Option<OpenMenu>,
    /// The tab that is only closed after a question.
    closing: Option<Closing>,
    closing_focus: FocusHandle,
    edit_focus: FocusHandle,
    /// Where the keyboard goes back to once the question about an edit closes.
    edit_return: Option<FocusHandle>,
    _keys: Subscription,
}

impl Shell {
    /// The app as it starts: with the tabs of last time, and without a server with the form
    /// for one.
    #[must_use]
    pub fn new(services: Services, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let catalog = cx.new(|_| Catalog::load(services.store.clone()));
        // Before the first frame, so that nothing jumps.
        theme::apply(catalog.read(cx).settings().appearance, cx);
        let transfers = cx.new(|cx| Transfers::new(catalog.clone(), cx));
        let settings = cx.new(|cx| SettingsDialog::new(catalog.clone(), transfers.clone(), cx));
        cx.observe(&settings, |_, _, cx| cx.notify()).detach();
        let servers = cx.new(|cx| Servers::new(services.clone(), catalog.clone(), window, cx));
        cx.observe(&transfers, |_, _, cx| cx.notify()).detach();
        let edits = cx.new(|_| Edits::new(services.clone(), catalog.clone()));
        cx.observe(&edits, |_, _, cx| cx.notify()).detach();
        cx.observe_in(&catalog, window, |this, _, window, cx| {
            this.follow_look(cx);
            this.forget_removed(window, cx);
            cx.notify();
        })
        .detach();
        cx.subscribe_in(&servers, window, |this, _, event, window, cx| {
            this.managed(event, window, cx);
        })
        .detach();
        let view = cx.entity().downgrade();
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            // The shell is gone when the window closes; then there is nothing to switch.
            view.update(cx, |this, cx| this.shortcut(&event.keystroke, window, cx))
                .ok();
        });
        let mut this = Self {
            services,
            catalog,
            transfers,
            edits,
            tabs: Tabs::default(),
            page: Page::Files,
            lower: Lower::default(),
            managing: false,
            servers,
            gallery: cx.new(|cx| Gallery::new(window, cx)),
            settings,
            menu: None,
            pressed_menu: None,
            context: None,
            closing: None,
            closing_focus: cx.focus_handle(),
            edit_focus: cx.focus_handle(),
            edit_return: None,
            _keys: keys,
        };
        this.restore_tabs(window, cx);
        if this.catalog.read(cx).servers().is_empty() {
            this.manage(None, window, cx);
        }
        this
    }

    /// Puts a changed color scheme, row height or font on screen.
    fn follow_look(&self, cx: &mut Context<Self>) {
        let look = self.catalog.read(cx).settings().appearance;
        if look != theme::current(cx).appearance {
            theme::apply(look, cx);
        }
    }

    fn show(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        cx.notify();
    }

    /// Opens the server management on `server`, or on an empty form.
    fn manage(&mut self, server: Option<&ServerId>, window: &mut Window, cx: &mut Context<Self>) {
        self.managing = true;
        self.servers
            .update(cx, |servers, cx| servers.open(server, window, cx));
        cx.notify();
    }

    /// Opens the server management on the server of the front tab, or else on the first.
    fn manage_chosen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let first = self.catalog.read(cx).servers().first();
        let first = first.map(|server| server.id.clone());
        let chosen = self.tabs.front().session.read(cx).chosen().cloned();
        self.manage(chosen.or(first).as_ref(), window, cx);
    }

    fn managed(&mut self, event: &ServersEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.managing = false;
        if let ServersEvent::Connect(id) = event {
            self.connect(id.clone(), false, window, cx);
        }
        cx.notify();
    }

    /// Whether the front tab is for this server.
    fn chosen_in_front(&self, id: &ServerId, cx: &gpui_kit::App) -> bool {
        self.tabs.front().session.read(cx).chosen() == Some(id)
    }

    /// Whether the connection of the front tab is open.
    fn live(&self, cx: &gpui_kit::App) -> bool {
        let session = self.tabs.front().session.read(cx);
        matches!(session.phase(), Phase::Connected(_))
    }
}

impl Shell {
    /// The question before something is pasted into the shell of the front tab.
    fn paste_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let terminal = self.tabs.front().terminal.clone();
        self.terminal_shown(cx)
            .then(|| terminal.update(cx, |terminal, cx| terminal.dialog(cx)))
            .flatten()
    }

    /// A data file that could not be read or written.
    fn problem(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let problem = self.catalog.read(cx).problem()?.clone();
        Some(strip(problem, None, cx))
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::current(cx);
        let (bg, text) = (theme.colors.bg, theme.colors.text);
        let family = theme.appearance.typeface.family();
        let on_files = self.page == Page::Files;
        let content = match self.page {
            Page::Files => self.tabs.front().files.clone().into_any_element(),
            Page::Gallery => self.gallery.clone().into_any_element(),
        };
        // Questions about the connection lie above everything else.
        let manager = self.managing.then(|| self.servers.clone());
        let tab = self.tabs.front();
        let question = on_files
            .then(|| tab.files.update(cx, |files, cx| files.dialog(window, cx)))
            .flatten();
        let keys = on_files.then(|| tab.keys.clone());
        let prompt = on_files.then(|| tab.prompt.clone());
        let edit_question = self.edit_dialog(window, cx);
        let settings = self.settings.read(cx).is_open();
        let sidebar = self.catalog.read(cx).settings().layout.sidebar;
        let page = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(8.))
            .pr(px(10.))
            .when(!sidebar, |this| this.pl(px(10.)))
            .children(self.problem(cx))
            .children(self.edit_notice(cx))
            .child(div().flex_1().min_h_0().child(self.with_lower(content, cx)));
        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(bg)
            .text_color(text)
            .font_family(family)
            .text_size(px(13.))
            .line_height(relative(1.4))
            .font_features(FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)])))
            .child(self.title(cx))
            .child(self.toolbar(window, cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .children(sidebar.then(|| self.sidebar(cx)))
                    .child(page),
            )
            .child(self.status_bar(cx))
            .children(manager)
            .children(settings.then(|| self.settings.clone()))
            .children(question)
            .children(keys)
            .children(prompt)
            .children(edit_question)
            .children(self.paste_dialog(cx))
            .children(self.closing_dialog(cx))
            .children(self.context.as_ref().map(OpenMenu::element))
    }
}
