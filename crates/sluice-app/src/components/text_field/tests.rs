use gpui_kit::{Empty, TestAppContext};
use sluice_core::UiLanguage;

use super::*;
use crate::strings::speak;

struct Holder {
    field: Entity<FieldState>,
}

impl gpui_kit::Render for Holder {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

#[gpui_kit::test]
fn a_hint_follows_the_language(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (holder, cx) = cx.add_window_view(|window, cx| Holder {
        field: field_state(Text::new("Filtern", "Filter"), false, window, cx),
    });

    cx.update(|_, cx| {
        speak(UiLanguage::English);
        cx.set_global(Spoken);
    });
    cx.run_until_parked();

    let shown = cx.update(|_, cx| {
        let field = holder.read(cx).field.read(cx);
        field.presentation().placeholder().clone()
    });
    assert_eq!(shown, "Filter");
    speak(UiLanguage::German);
}
