//! The window: title line and toolbar above, servers on the left, the current page beside
//! them and the status bar below.

mod menus;
mod queue;
mod sidebar;
mod status_bar;
mod toolbar;

use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, FontFeatures, IntoElement, ParentElement as _,
    Render, Styled as _, Window, div, px, relative,
};
use sluice_core::ServerId;

use super::{
    files::{Files, FilesEvent},
    gallery::Gallery,
    prompt::{Cancelled, Prompt},
    servers::{Servers, ServersEvent},
    trust::KeyQuestion,
};
use crate::{
    components::{OpenMenu, strip},
    model::{Catalog, Phase, Session, Transfers},
    services::Services,
    theme,
};
use menus::Menu;

/// Which page is on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Files,
    Gallery,
}

/// Root view of the app.
pub struct Shell {
    catalog: Entity<Catalog>,
    session: Entity<Session>,
    transfers: Entity<Transfers>,
    page: Page,
    /// Whether the server management lies over the page.
    managing: bool,
    files: Entity<Files>,
    servers: Entity<Servers>,
    prompt: Entity<Prompt>,
    keys: Entity<KeyQuestion>,
    gallery: Entity<Gallery>,
    /// The open menu of the title line.
    menu: Option<(Menu, OpenMenu)>,
    /// The menu that was open when the button went down on a menu title.
    pressed_menu: Option<Menu>,
}

impl Shell {
    /// The app as it starts: on the files, and without a server with the form for one.
    #[must_use]
    pub fn new(services: Services, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let catalog = cx.new(|_| Catalog::load(services.store.clone()));
        let session = cx.new(|_| Session::new(services.clone(), catalog.clone()));
        let transfers = cx.new(|_| Transfers::new(catalog.clone()));
        let files = cx.new(|cx| {
            Files::new(
                services.clone(),
                catalog.clone(),
                session.clone(),
                transfers.clone(),
                window,
                cx,
            )
        });
        let servers = cx.new(|cx| Servers::new(services, catalog.clone(), window, cx));
        let prompt = cx.new(|cx| Prompt::new(session.clone(), window, cx));
        let keys = cx.new(|cx| KeyQuestion::new(session.clone(), window, cx));
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        cx.observe(&transfers, |_, _, cx| cx.notify()).detach();
        // The dialogs of the file view are drawn here, above everything.
        cx.observe(&files, |_, _, cx| cx.notify()).detach();
        cx.observe(&catalog, |this, _, cx| this.forget_removed(cx))
            .detach();
        cx.subscribe(&servers, |this, _, event, cx| this.managed(event, cx))
            .detach();
        cx.subscribe_in(&files, window, |this, _, event, window, cx| {
            let FilesEvent::NewServer = event;
            this.manage(None, window, cx);
        })
        .detach();
        cx.subscribe(&prompt, |this, _, _: &Cancelled, cx| this.leave(cx))
            .detach();
        cx.subscribe(&keys, |this, _, _: &Cancelled, cx| this.leave(cx))
            .detach();
        let mut this = Self {
            catalog,
            session,
            transfers,
            page: Page::Files,
            managing: false,
            files,
            servers,
            prompt,
            keys,
            gallery: cx.new(|_| Gallery),
            menu: None,
            pressed_menu: None,
        };
        if this.catalog.read(cx).servers().is_empty() {
            this.manage(None, window, cx);
        }
        this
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

    /// Opens the server management on the chosen server, or else on the first.
    fn manage_chosen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let first = self.catalog.read(cx).servers().first();
        let first = first.map(|server| server.id.clone());
        let chosen = self.session.read(cx).chosen().cloned();
        self.manage(chosen.or(first).as_ref(), window, cx);
    }

    fn managed(&mut self, event: &ServersEvent, cx: &mut Context<Self>) {
        self.managing = false;
        if let ServersEvent::Connect(id) = event {
            self.connect(id.clone(), cx);
        }
        cx.notify();
    }

    fn connected_to(&self, id: &ServerId, cx: &gpui_kit::App) -> bool {
        self.session.read(cx).chosen() == Some(id)
    }

    /// Whether the connection to the chosen server is open.
    fn live(&self, cx: &gpui_kit::App) -> bool {
        matches!(self.session.read(cx).phase(), Phase::Connected(_))
    }

    /// Opens a server. The one already open is only brought to the front.
    fn connect(&mut self, id: ServerId, cx: &mut Context<Self>) {
        self.page = Page::Files;
        let same = self.connected_to(&id, cx);
        if !(same && self.live(cx)) {
            if !same {
                self.files.update(cx, Files::reset);
            }
            self.session
                .update(cx, |session, cx| session.connect(id, cx));
        }
        cx.notify();
    }

    /// Gives up on the current server.
    fn leave(&mut self, cx: &mut Context<Self>) {
        self.session.update(cx, Session::disconnect);
        cx.notify();
    }

    fn forget_removed(&mut self, cx: &mut Context<Self>) {
        let session = self.session.read(cx);
        if session.chosen().is_some() && session.server(cx).is_none() {
            self.session.update(cx, Session::forget);
        }
        cx.notify();
    }
}

impl Shell {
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
            Page::Files => self.files.clone().into_any_element(),
            Page::Gallery => self.gallery.clone().into_any_element(),
        };
        // Questions about the connection lie above everything else.
        let manager = self.managing.then(|| self.servers.clone());
        let question = on_files
            .then(|| self.files.update(cx, |files, cx| files.dialog(window, cx)))
            .flatten();
        let keys = on_files.then(|| self.keys.clone());
        let prompt = on_files.then(|| self.prompt.clone());
        let page = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(8.))
            .pr(px(10.))
            .children(self.problem(cx))
            .child(div().flex_1().min_h_0().child(content))
            .children(self.queue_panel(cx));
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
                    .child(self.sidebar(cx))
                    .child(page),
            )
            .child(self.status_bar(cx))
            .children(manager)
            .children(question)
            .children(keys)
            .children(prompt)
    }
}
