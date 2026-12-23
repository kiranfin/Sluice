//! The window: title line and toolbar above, servers on the left, the current page beside
//! them and the status bar below.

mod menus;
mod queue;
mod sidebar;
mod status_bar;
mod toolbar;

use std::rc::Rc;

use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, FontFeatures, IntoElement, ParentElement as _,
    Render, Styled as _, Window, div, px, relative,
};
use sluice_core::ServerId;

use super::{
    files::Files,
    gallery::Gallery,
    prompt::{Cancelled, Prompt},
    servers::{Servers, ServersEvent},
    trust::trust_page,
};
use crate::{
    components::{OpenMenu, strip},
    model::{Catalog, Session, Transfers},
    services::Services,
    theme,
};
use menus::Menu;

/// Which page is on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Files,
    Servers,
    Gallery,
}

/// Root view of the app.
pub struct Shell {
    catalog: Entity<Catalog>,
    session: Entity<Session>,
    transfers: Entity<Transfers>,
    page: Page,
    files: Entity<Files>,
    servers: Entity<Servers>,
    prompt: Entity<Prompt>,
    gallery: Entity<Gallery>,
    /// The open menu of the title line.
    menu: Option<(Menu, OpenMenu)>,
    /// The menu that was open when the button went down on a menu title.
    pressed_menu: Option<Menu>,
}

impl Shell {
    /// The app as it starts: on the server list.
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
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        cx.observe(&transfers, |_, _, cx| cx.notify()).detach();
        // The dialogs of the file view are drawn here, above everything.
        cx.observe(&files, |_, _, cx| cx.notify()).detach();
        cx.observe(&catalog, |this, _, cx| this.forget_removed(cx))
            .detach();
        cx.subscribe(&servers, |this, _, event, cx| {
            let ServersEvent::Connect(id) = event;
            this.connect(id.clone(), cx);
        })
        .detach();
        cx.subscribe(&prompt, |this, _, _: &Cancelled, cx| this.leave(cx))
            .detach();
        Self {
            catalog,
            session,
            transfers,
            page: Page::Servers,
            files,
            servers,
            prompt,
            gallery: cx.new(|_| Gallery),
            menu: None,
            pressed_menu: None,
        }
    }

    fn show(&mut self, page: Page, cx: &mut Context<Self>) {
        if page == Page::Servers {
            self.servers.update(cx, Servers::read_filezilla);
        }
        self.page = page;
        cx.notify();
    }

    fn connected_to(&self, id: &ServerId, cx: &gpui_kit::App) -> bool {
        let session = self.session.read(cx);
        session.server(cx).is_some_and(|server| server.id == *id)
    }

    /// Opens a server. The one already chosen is only brought to the front.
    fn connect(&mut self, id: ServerId, cx: &mut Context<Self>) {
        self.page = Page::Files;
        let live = self.connected_to(&id, cx)
            && matches!(
                self.session.read(cx).phase(),
                crate::model::Phase::Connected(_)
            );
        if !live {
            if !self.connected_to(&id, cx) {
                self.files.update(cx, Files::reset);
            }
            self.session
                .update(cx, |session, cx| session.connect(id, cx));
        }
        cx.notify();
    }

    /// Gives up on the current server and goes back to the list.
    fn leave(&mut self, cx: &mut Context<Self>) {
        self.session.update(cx, Session::disconnect);
        self.show(Page::Servers, cx);
    }

    fn forget_removed(&mut self, cx: &mut Context<Self>) {
        let session = self.session.read(cx);
        let gone =
            !matches!(session.phase(), crate::model::Phase::Idle) && session.server(cx).is_none();
        if gone {
            self.session.update(cx, Session::disconnect);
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
        let shell = cx.entity();
        let leave = Rc::new(move |_: &mut Window, cx: &mut gpui_kit::App| {
            shell.update(cx, Shell::leave);
        });
        let content = match self.page {
            Page::Files => trust_page(&self.session, leave, cx)
                .unwrap_or_else(|| self.files.clone().into_any_element()),
            Page::Servers => self.servers.clone().into_any_element(),
            Page::Gallery => self.gallery.clone().into_any_element(),
        };
        let prompt = (self.page == Page::Files).then(|| self.prompt.clone());
        let dialog = match self.page {
            Page::Servers => self.servers.update(cx, |servers, cx| servers.dialog(cx)),
            Page::Files => self.files.update(cx, |files, cx| files.dialog(window, cx)),
            Page::Gallery => None,
        };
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
            .children(prompt)
            .children(dialog)
    }
}
