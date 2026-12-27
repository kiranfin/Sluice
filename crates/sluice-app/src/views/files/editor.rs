//! Typing a name into a row: renaming, and naming a new folder. Nothing changes before
//! Enter; Escape or a click elsewhere gives the name up.

use gpui_kit::{
    AnyElement, App, Context, Entity, Focusable as _, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Styled as _, Subscription, Window, base::TestSupportExt as _, div, px,
};
use sluice_core::{Entry, EntryKind, check_name};

use super::{
    column::ColumnView,
    side::{Request, Side},
};
use crate::{
    components::{FieldEvent, FieldState, field_state},
    model::{Listing, Place},
    strings, theme,
};

/// What the typed name is for.
#[derive(Debug, Clone)]
pub(super) enum Naming {
    /// Another name for this entry.
    Rename(Entry),
    /// A folder that does not exist yet.
    NewFolder,
}

/// The name that is being typed.
pub(super) struct Editor {
    folder: Place,
    pub(super) naming: Naming,
    pub(super) field: Entity<FieldState>,
    /// Why the name cannot be used.
    error: Option<&'static str>,
    _events: Subscription,
}

/// Why a typed name cannot be used in a folder that holds `entries`.
fn refusal(side: Side, name: &str, entries: &[Entry]) -> Option<&'static str> {
    if let Err(error) = check_name(name) {
        return Some(strings::name_error(error).get());
    }
    taken(side, name, entries).then_some(strings::NAME_TAKEN.get())
}

fn taken(side: Side, name: &str, entries: &[Entry]) -> bool {
    entries.iter().any(|entry| match side {
        // Windows does not tell upper from lower case.
        Side::Local => entry.name.to_lowercase() == name.to_lowercase(),
        Side::Remote => entry.name == name,
    })
}

/// The name of a new folder that no entry has yet.
fn free_name(side: Side, entries: &[Entry]) -> String {
    let mut name: String = strings::NEW_FOLDER.into();
    let mut number = 2;
    while taken(side, &name, entries) {
        name = format!("{} ({number})", strings::NEW_FOLDER);
        number += 1;
    }
    name
}

/// How much of a name is selected for renaming: all of it but the ending of a file.
fn stem(entry: &Entry) -> usize {
    match entry.name.rfind('.') {
        Some(dot) if dot > 0 && entry.kind == EntryKind::File => dot,
        _ => entry.name.len(),
    }
}

impl ColumnView {
    /// Types a new name into the row of the selected entry.
    pub(super) fn start_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let selection = model.selection();
        let [entry] = selection.as_slice() else {
            return;
        };
        let entry = entry.clone();
        let row = model
            .shown()
            .iter()
            .position(|other| other.name == entry.name);
        if let Some(row) = row {
            model
                .scroll
                .scroll_to_item(row, gpui_kit::ScrollStrategy::Nearest);
        }
        let (name, selected) = (entry.name.clone(), stem(&entry));
        self.start_typing(Naming::Rename(entry), name, selected, window, cx);
    }

    /// Adds a row for a new folder, which is only created once it is named.
    pub(super) fn start_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A filter could hide the row the name is typed into.
        self.model
            .update(cx, |column, cx| column.set_filter(None, cx));
        let model = self.model.read(cx);
        model
            .scroll
            .scroll_to_item(0, gpui_kit::ScrollStrategy::Top);
        let name = free_name(self.side, model.entries());
        let selected = name.len();
        self.start_typing(Naming::NewFolder, name, selected, window, cx);
    }

    fn start_typing(
        &mut self,
        naming: Naming,
        name: String,
        selected: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(folder) = self.model.read(cx).place().cloned() else {
            return;
        };
        let field = field_state("", false, window, cx);
        field.update(cx, |field, cx| {
            field.set_value(name, window, cx);
            field.set_selected_range(0..selected, cx);
        });
        let events = cx.subscribe_in(&field, window, |this, field, event, window, cx| {
            match event {
                FieldEvent::PressEnter { .. } => this.submit_name(window, cx),
                FieldEvent::Change => this.forget_refusal(cx),
                // The field keeps the focus while another program is in front.
                FieldEvent::Blur if !field.focus_handle(cx).is_focused(window) => {
                    this.editor = None;
                    cx.notify();
                }
                _ => {}
            }
        });
        let focus = field.focus_handle(cx);
        // After this frame, so that the row is there and a closing menu has let go.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        self.editor = Some(Editor {
            folder,
            naming,
            field,
            error: None,
            _events: events,
        });
        cx.notify();
    }

    fn forget_refusal(&mut self, cx: &mut Context<Self>) {
        if let Some(editor) = &mut self.editor
            && editor.error.take().is_some()
        {
            cx.notify();
        }
    }

    /// Asks for the change, or keeps the field open and says why not.
    fn submit_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = &self.editor else {
            return;
        };
        let name = editor.field.read(cx).value().trim().to_owned();
        let folder = editor.folder.clone();
        let mut others = self.model.read(cx).entries().to_vec();
        let request = match &editor.naming {
            Naming::Rename(entry) if entry.name == name => {
                return self.close_editor(window, cx);
            }
            Naming::Rename(entry) => {
                others.retain(|other| other.name != entry.name);
                Request::Rename {
                    folder,
                    from: entry.name.clone(),
                    to: name.clone(),
                }
            }
            Naming::NewFolder => Request::CreateFolder {
                folder,
                name: name.clone(),
            },
        };
        if let Some(error) = refusal(self.side, &name, &others) {
            if let Some(editor) = &mut self.editor {
                editor.error = Some(error);
            }
            return cx.notify();
        }
        self.close_editor(window, cx);
        cx.emit(request);
    }

    /// Gives up the typed name and hands the keyboard back to the list.
    pub(super) fn close_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.editor.take().is_some() {
            self.focus.focus(window, cx);
            cx.notify();
        }
    }

    /// Whether the keyboard is in the path field, a name field or the filter.
    pub(super) fn is_typing(&self, window: &Window, cx: &App) -> bool {
        let name = self.editor.as_ref().map(|editor| &editor.field);
        let path = self.address.as_ref().map(|address| &address.field);
        let filter = self.filter.as_ref().map(|filter| &filter.field);
        name.into_iter()
            .chain(path)
            .chain(filter)
            .any(|field| field.focus_handle(cx).is_focused(window))
    }

    /// Gives up without touching the keyboard, for a view that is leaving the screen.
    pub(super) fn discard_fields(&mut self, cx: &mut Context<Self>) {
        self.editor = None;
        self.address = None;
        cx.notify();
    }

    /// Closes fields whose folder or entry is gone.
    pub(super) fn drop_outdated_fields(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let outdated = self.editor.as_ref().is_some_and(|editor| {
            let gone = match &editor.naming {
                Naming::Rename(entry) => {
                    *model.listing() == Listing::Ready
                        && !model.shown().iter().any(|other| other.name == entry.name)
                }
                Naming::NewFolder => false,
            };
            gone || model.place() != Some(&editor.folder)
        });
        if outdated {
            self.close_editor(window, cx);
        }
        if self.path_outdated(cx) {
            self.close_path(window, cx);
        }
        self.drop_outdated_filter(window, cx);
    }

    /// The line below the list while a name is refused.
    pub(super) fn refusal(&self, cx: &App) -> Option<AnyElement> {
        let error = self.editor.as_ref()?.error?;
        let color = theme::current(cx).colors.bad;
        let line = div()
            .id(self.side.id("local-refusal", "remote-refusal"))
            .test_support()
            .flex_shrink_0()
            .px(px(8.))
            .py(px(4.))
            .text_size(px(12.))
            .text_color(color)
            .child(error);
        Some(line.into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use sluice_core::NameError;

    use super::*;

    #[test]
    fn a_taken_name_is_refused_as_each_side_reads_it() {
        let entries = [Entry::file("Index.html", 1, None)];
        assert_eq!(
            refusal(Side::Local, "index.html", &entries),
            Some(strings::NAME_TAKEN.get())
        );
        assert_eq!(refusal(Side::Remote, "index.html", &entries), None);
        assert_eq!(
            refusal(Side::Remote, "", &entries),
            Some(strings::name_error(NameError::Empty).get())
        );
    }

    #[test]
    fn a_new_folder_is_offered_under_a_free_name() {
        let entries = [
            Entry::folder("neuer ordner"),
            Entry::folder("Neuer Ordner (2)"),
        ];
        assert_eq!(free_name(Side::Local, &entries), "Neuer Ordner (3)");
        assert_eq!(free_name(Side::Remote, &entries), "Neuer Ordner");
    }

    #[test]
    fn renaming_keeps_the_ending_of_a_file_out_of_the_selection() {
        assert_eq!(stem(&Entry::file("index.html", 1, None)), 5);
        assert_eq!(stem(&Entry::file(".env", 1, None)), 4);
        assert_eq!(stem(&Entry::folder("site.old")), 8);
    }
}
