//! The bar above the text for searching and replacing. The kit finds and marks the hits; its
//! own bar has no German texts, so this one drives it.

use gpui_kit::{
    AnyElement, Context, Div, Entity, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    Subscription, Window, base::TestSupportExt as _, div, px,
};

use super::EditorView;
use crate::{
    components::{
        ActionButton, ButtonKind, CodeState, FieldEvent, FieldState, IconButton, TextField,
        field_state,
    },
    strings, theme,
};

/// Wide enough for a long phrase, and it leaves room for the buttons beside it.
const FIELD_WIDTH: f32 = 340.;
/// Keeps the buttons in place while the number of hits changes.
const COUNT_WIDTH: f32 = 116.;

/// The two fields of the search, for as long as it is open.
pub(super) struct Search {
    query: Entity<FieldState>,
    replacement: Entity<FieldState>,
    _typed: [Subscription; 2],
}

impl Search {
    fn new(window: &mut Window, cx: &mut Context<EditorView>) -> Self {
        let query = field_state(strings::FIND_HINT, false, window, cx);
        let replacement = field_state(strings::REPLACE_HINT, false, window, cx);
        let typed = [
            cx.subscribe_in(&query, window, |this, field, event, _, cx| match event {
                FieldEvent::Change => this.look_for(&field.read(cx).value(), cx),
                FieldEvent::PressEnter { shift, .. } => this.step_search(!shift, cx),
                _ => {}
            }),
            cx.subscribe_in(&replacement, window, |this, _, event, window, cx| {
                if matches!(event, FieldEvent::PressEnter { .. }) {
                    this.replace(false, window, cx);
                }
            }),
        ];
        Self {
            query,
            replacement,
            _typed: typed,
        }
    }
}

impl EditorView {
    fn text_state(&self) -> Option<Entity<CodeState>> {
        let code = self.front()?.code.as_ref()?;
        Some(code.state.clone())
    }

    /// Opens the search, or brings the keyboard back to it, into the field of the
    /// replacement if `replacing`.
    pub(super) fn open_search(
        &mut self,
        replacing: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (Some(state), Some(open)) = (self.text_state(), self.front_mut()) else {
            return;
        };
        let search = open.search.get_or_insert_with(|| Search::new(window, cx));
        let (query, replacement) = (search.query.clone(), search.replacement.clone());
        // What is marked in the text is looked for, else what was looked for last.
        let state = state.read(cx);
        let marked = state.selected_value();
        let text: SharedString = if marked.is_empty() || marked.contains('\n') {
            state.search_session().query.clone().into()
        } else {
            marked
        };
        query.update(cx, |field, cx| field.set_value(text.clone(), window, cx));
        self.look_for(&text, cx);
        let field = if replacing { replacement } else { query };
        // After this frame, in which a new field is drawn for the first time.
        window.defer(cx, move |window, cx| {
            field.update(cx, |field, cx| {
                field.focus(window, cx);
                field.select_all(window, cx);
            });
        });
        cx.notify();
    }

    pub(super) fn close_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(open) = self.front_mut() {
            open.search = None;
        }
        if let Some(state) = self.text_state() {
            state.update(cx, CodeState::close_search);
        }
        self.take_keyboard(window, cx);
        cx.notify();
    }

    /// Marks every hit of `query`, without regard to upper and lower case.
    fn look_for(&self, query: &str, cx: &mut Context<Self>) {
        let Some(state) = self.text_state() else {
            return;
        };
        state.update(cx, |state, cx| {
            state.set_search_query(query.to_owned(), true, cx);
            // The kit marks the first hit from the top of the screen but does not scroll to
            // it; one step on and back does.
            state.next_search_match(cx);
            state.previous_search_match(cx);
        });
        cx.notify();
    }

    /// Marks the next hit, or the one before it.
    fn step_search(&self, forward: bool, cx: &mut Context<Self>) {
        let Some(state) = self.text_state() else {
            return;
        };
        state.update(cx, |state, cx| {
            if forward {
                state.next_search_match(cx);
            } else {
                state.previous_search_match(cx);
            }
        });
        cx.notify();
    }

    /// Replaces the marked hit, or all of them as one step that can be undone.
    fn replace(&self, every: bool, window: &mut Window, cx: &mut Context<Self>) {
        let search = self.front().and_then(|open| open.search.as_ref());
        let (Some(search), Some(state)) = (search, self.text_state()) else {
            return;
        };
        let field = search.replacement.clone();
        let with = field.read(cx).value();
        if !every {
            state.update(cx, |state, cx| {
                state.replace_current_search_match(&with, window, cx);
            });
            return;
        }
        state.update(cx, |state, cx| {
            let cursor = state.cursor_position();
            if state.replace_all_search_matches(&with, window, cx) > 0 {
                // The kit leaves the cursor at the end of the text.
                state.set_cursor_position(cursor, window, cx);
            }
        });
        // Moving the cursor gave the text the keyboard.
        field.update(cx, |field, cx| field.focus(window, cx));
    }

    /// The bar, while the search is open.
    pub(super) fn search_bar(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let search = self.front()?.search.as_ref()?;
        let state = self.text_state()?;
        let session = state.read(cx).search_session();
        let hits = session.matcher.len();
        let found: SharedString = if session.query.is_empty() {
            "".into()
        } else if hits == 0 {
            strings::NO_HITS.into()
        } else {
            strings::hit_of(session.matcher.current_match_index() + 1, hits).into()
        };
        let line = div().border_color(theme::current(cx).colors.line);
        let bar = line
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(6.))
            .px(px(10.))
            .py(px(8.))
            .border_b_1()
            .child(Self::find_line(search, found, hits > 0, cx))
            .child(Self::replace_line(search, hits > 0, cx));
        Some(bar.into_any_element())
    }

    /// The field of what is looked for, what was found and the ways through it.
    fn find_line(search: &Search, found: SharedString, any: bool, cx: &Context<Self>) -> Div {
        let field = TextField::new("editor-search", strings::FIND_HINT, &search.query);
        let count = div()
            .id("editor-hits")
            .test_support()
            .role(Role::Status)
            .aria_label(found.clone())
            .w(px(COUNT_WIDTH))
            .px(px(6.))
            .whitespace_nowrap()
            .text_color(theme::current(cx).colors.muted)
            .child(found);
        row(field)
            .child(count)
            .children(Self::step_buttons(any, cx))
    }

    /// The field of the replacement with what it can be used for.
    fn replace_line(search: &Search, any: bool, cx: &Context<Self>) -> Div {
        let label = strings::REPLACE_HINT;
        let field = TextField::new("editor-replacement", label, &search.replacement);
        row(field).children(Self::replace_buttons(any, cx))
    }

    fn step_buttons(any: bool, cx: &Context<Self>) -> [IconButton; 3] {
        let step = |id: &'static str, icon, label: &'static str, forward| {
            let go = cx.listener(move |this: &mut Self, _, _, cx| this.step_search(forward, cx));
            IconButton::new(id, icon, label, go).enabled(any)
        };
        let close = cx.listener(|this, _, window, cx| this.close_search(window, cx));
        [
            step(
                "editor-previous",
                "up",
                strings::PREVIOUS_HIT_TIP.get(),
                false,
            ),
            step("editor-next", "down", strings::NEXT_HIT_TIP.get(), true),
            IconButton::new(
                "editor-search-close",
                "close",
                strings::END_SEARCH_TIP,
                close,
            ),
        ]
    }

    fn replace_buttons(any: bool, cx: &Context<Self>) -> [ActionButton; 2] {
        let button = |id: &'static str, label: &'static str, every| {
            let go = cx.listener(move |this: &mut Self, _, window, cx| {
                this.replace(every, window, cx);
            });
            ActionButton::new(id, label, ButtonKind::Secondary)
                .enabled(any)
                .on_click(go)
        };
        [
            button("editor-replace", strings::REPLACE_HIT.get(), false),
            button("editor-replace-all", strings::REPLACE_EVERY_HIT.get(), true),
        ]
    }
}

/// A line of the bar, starting with its field.
fn row(field: TextField) -> Div {
    let field = div()
        .w(px(FIELD_WIDTH))
        .min_w_0()
        .mr(px(4.))
        .child(field.bare());
    div().flex().items_center().gap(px(4.)).child(field)
}
