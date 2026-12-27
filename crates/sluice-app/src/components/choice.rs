//! A value chosen from a list that opens below the field.

use gpui_kit::{
    AnyElement, App, AppContext as _, Context, ElementId, Entity, InteractiveElement as _,
    IntoElement, ParentElement as _, SharedString, Styled as _, Subscription, Window,
    base::TestSupportExt as _,
    component::{
        IndexPath, Sizable as _,
        select::{Select, SelectEvent, SelectItem, SelectState},
    },
    div, px,
};

/// Wide enough for the longest value.
const WIDTH: f32 = 220.;
/// As high as a text field, so that the rows of a form line up.
const HEIGHT: f32 = 32.;
/// The text of one row of the open list. The toolkit adds 2 px above and below it.
const ROW_HEIGHT: f32 = 26.;
/// The open list shows all built-in color schemes before it scrolls.
const LIST_HEIGHT: f32 = 400.;

#[derive(Clone)]
struct Choosable<T> {
    value: T,
    label: SharedString,
}

impl<T: Clone + PartialEq + 'static> SelectItem for Choosable<T> {
    type Value = T;

    fn title(&self) -> SharedString {
        self.label.clone()
    }

    fn value(&self) -> &T {
        &self.value
    }

    fn render(&self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .h(px(ROW_HEIGHT))
            .flex()
            .items_center()
            .child(self.label.clone())
    }
}

/// A select field over values of type `T`. Views keep it while it is on screen.
pub struct Choice<T: Clone + PartialEq + 'static> {
    state: Entity<SelectState<Vec<Choosable<T>>>>,
    /// As wide as its place, for long values.
    full_width: bool,
    _picked: Subscription,
}

impl<T: Clone + PartialEq + 'static> Choice<T> {
    /// Shows `chosen`; `on_pick` receives what the user picks instead.
    pub fn new<V: 'static>(
        options: &[(T, impl Into<SharedString> + Clone)],
        chosen: &T,
        on_pick: impl Fn(&mut V, T, &mut Window, &mut Context<V>) + 'static,
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> Self {
        let row = options.iter().position(|(value, _)| value == chosen);
        let index = row.map(|row| IndexPath::default().row(row));
        let items: Vec<_> = options
            .iter()
            .map(|(value, label)| Choosable {
                value: value.clone(),
                label: label.clone().into(),
            })
            .collect();
        let state = cx.new(|cx| SelectState::new(items, index, window, cx));
        let picked = cx.subscribe_in(&state, window, move |view, _, event, window, cx| {
            let SelectEvent::Confirm(value) = event;
            if let Some(value) = value {
                on_pick(view, value.clone(), window, cx);
            }
        });
        Self {
            state,
            full_width: false,
            _picked: picked,
        }
    }

    /// Makes the field as wide as its place, for values of any length.
    #[must_use]
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// The field, named `id` for tests and scripts. `label` is what stands beside it, which
    /// a screen reader calls it.
    pub fn element(&self, id: impl Into<ElementId>, label: impl Into<SharedString>) -> AnyElement {
        self.element_enabled(id, label, true)
    }

    /// The same, dimmed and closed unless `enabled`.
    pub fn element_enabled(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        enabled: bool,
    ) -> AnyElement {
        let field = div().id(id).test_support();
        let field = if self.full_width {
            field.w_full()
        } else {
            field.w(px(WIDTH))
        };
        field
            .child(
                Select::new(&self.state)
                    .accessibility_label(label)
                    .small()
                    // Only shows if the chosen value is gone; the toolkit's word is English.
                    .placeholder("")
                    .h(px(HEIGHT))
                    .menu_max_h(px(LIST_HEIGHT))
                    .disabled(!enabled),
            )
            .into_any_element()
    }
}
