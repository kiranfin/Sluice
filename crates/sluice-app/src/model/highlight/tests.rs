use std::cell::RefCell;

use gpui_kit::{
    Entity, IntoElement, Render, TestAppContext, VisualTestContext, base::input::Position,
    component::input::Editor,
};

use super::*;

/// What the highlighter of a text looks like after it went through `language` as a whole.
fn full(language: &str, text: &Rope) -> Vec<Vec<document::Span>> {
    let mut document = Document::new(syntax(language).unwrap());
    document.fit(text.lines_len());
    document.parse(
        text,
        Budget {
            time: Duration::MAX,
            longest: LONGEST_COLORED,
        },
    );
    (0..text.lines_len())
        .map(|row| document.spans(row).to_vec())
        .collect()
}

struct Page(Entity<EditorState>);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Editor::new(&self.0)
    }
}

/// Where the highlighter of an editor puts its colors, once there is one.
type Installed = Rc<RefCell<Option<Rc<RefCell<Document>>>>>;

/// The kit's editor with our highlighter, and the colors it writes into.
fn editor<'a>(
    text: &str,
    cx: &'a mut TestAppContext,
) -> (Entity<EditorState>, Installed, &'a mut VisualTestContext) {
    cx.update(crate::app::init);
    let installed = Rc::new(RefCell::new(None));
    let seen = Rc::clone(&installed);
    let factory: InputHighlighterFactory = Rc::new(move |language| {
        let highlighter = Highlighter::new(language, syntax(language)?);
        *seen.borrow_mut() = Some(Rc::clone(&highlighter.document));
        Some(Box::new(highlighter))
    });
    let text = text.to_owned();
    let (page, cx) = cx.add_window_view(move |window, cx| {
        Page(cx.new(|cx| {
            let mut state = EditorState::new(window, cx).default_value(text);
            state.set_highlighter_factory(factory, cx);
            state.set_highlighter("rs", cx);
            state
        }))
    });
    cx.run_until_parked();
    let state = page.read_with(cx, |page, _| page.0.clone());
    (state, installed, cx)
}

fn assert_colored_like_a_full_parse(
    state: &Entity<EditorState>,
    installed: &Installed,
    cx: &mut VisualTestContext,
) {
    cx.run_until_parked();
    let text = state.read_with(cx, |state, _| state.text().clone());
    let document = installed.borrow().clone().unwrap();
    let mut document = document.borrow_mut();
    assert!(!document.pending());
    let colors: Vec<_> = (0..text.lines_len())
        .map(|row| document.spans(row).to_vec())
        .collect();
    assert_eq!(colors, full("rs", &text));
}

#[gpui_kit::test]
fn the_colors_follow_what_is_typed_into_the_editor(cx: &mut TestAppContext) {
    let (state, installed, cx) = editor(&"let a = \"b\";\r\n".repeat(400), cx);
    assert_colored_like_a_full_parse(&state, &installed, cx);

    for (line, text) in [
        (3, "/* "),
        (200, "*/ fn x() {}\n\n"),
        (0, "\"\n"),
        (400, "é"),
    ] {
        cx.update(|window, cx| {
            state.update(cx, |state, cx| {
                state.set_cursor_position(Position::new(line, 0), window, cx);
                state.insert(text, window, cx);
            });
        });
        assert_colored_like_a_full_parse(&state, &installed, cx);
    }

    cx.update(|window, cx| {
        state.update(cx, |state, cx| state.set_value("// all new\n", window, cx));
    });
    assert_colored_like_a_full_parse(&state, &installed, cx);
}

#[test]
fn languages_are_found_by_ending_and_by_name() {
    for language in [
        "html",
        "css",
        "js",
        "php",
        "yaml",
        "json",
        "nginx.conf",
        "sh",
        "XML",
    ] {
        assert!(syntax(language).is_some(), "{language}");
    }
    assert!(syntax("txt").is_none());
    assert!(syntax("no such language").is_none());
}

#[test]
fn every_type_the_core_tells_apart_has_the_syntax_it_names() {
    for language in sluice_core::Language::colored() {
        let found = language.syntax.and_then(syntax);
        assert_eq!(found.map(|found| found.name.as_str()), language.syntax);
    }
}
