//! The right click menu of every field. It takes the place of the toolkit's own, which has
//! no German texts.

use gpui_kit::{
    App, Entity, Window,
    base::input::{Copy, Cut, EditorState, InputContextMenuCapabilities, Paste, SelectAll},
    component::{input::InputState, native_menu::NativeMenu},
};

use crate::strings;

/// The menu of a single line field.
pub(super) fn field_menu(
    state: &Entity<InputState>,
) -> impl Fn(NativeMenu, &mut Window, &mut App) -> NativeMenu + 'static {
    let state = state.clone();
    move |menu, _, cx| entries(menu, state.read(cx).context_menu_capabilities())
}

/// The menu of the text area of the editor.
pub(super) fn editor_menu(
    state: &Entity<EditorState>,
) -> impl Fn(NativeMenu, &mut Window, &mut App) -> NativeMenu + 'static {
    let state = state.clone();
    move |menu, _, cx| entries(menu, state.read(cx).context_menu_capabilities())
}

fn entries(menu: NativeMenu, can: InputContextMenuCapabilities) -> NativeMenu {
    let editable = can.is_editable();
    menu.menu_with_disabled(
        strings::CUT,
        !(editable && can.is_copyable()),
        Box::new(Cut),
    )
    .menu_with_disabled(strings::COPY, !can.is_copyable(), Box::new(Copy))
    .menu_with_disabled(strings::PASTE, !editable, Box::new(Paste))
    .separator()
    .menu(strings::SELECT_ALL, Box::new(SelectAll))
}
