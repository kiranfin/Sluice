//! What a screen reader is told about the window, as GPUI hands it on.

use serde_json::Value;

use super::App;

/// The roles of what a person can act on, which all need a name.
const USABLE: [&str; 8] = [
    "Button",
    "CheckBox",
    "ComboBox",
    "ListBoxOption",
    "MultilineTextInput",
    "PasswordInput",
    "Slider",
    "TextInput",
];

/// The tree of one drawn frame.
pub struct Heard(Value);

/// The words a node is named by: Windows takes a plain text by its value.
fn name(node: &Value) -> &str {
    let aria = &node["aria"];
    let spoken = if aria["role"] == "Label" {
        &aria["value"]
    } else {
        &aria["label"]
    };
    spoken.as_str().unwrap_or_default()
}

impl Heard {
    fn nodes(&self) -> impl Iterator<Item = &Value> {
        self.0["nodes"]
            .as_object()
            .into_iter()
            .flat_map(|all| all.values())
    }

    /// Every name in the window.
    pub fn texts(&self) -> Vec<&str> {
        self.nodes()
            .map(name)
            .filter(|text| !text.is_empty())
            .collect()
    }

    pub fn says(&self, text: &str) -> bool {
        self.texts().contains(&text)
    }

    /// Whether something carries `text` as its description.
    pub fn describes(&self, text: &str) -> bool {
        let nodes = self.0["nodes"].as_object().into_iter().flatten();
        nodes
            .filter_map(|(_, node)| node["aria"]["description"].as_str())
            .any(|description| description == text)
    }

    pub fn says_part(&self, part: &str) -> bool {
        self.texts().iter().any(|text| text.contains(part))
    }

    /// Whether the window has a dialog with a name. That it is modal does not show here.
    pub fn has_dialog(&self) -> bool {
        self.nodes()
            .any(|node| node["aria"]["role"] == "Dialog" && !name(node).is_empty())
    }

    /// What can be acted on and has no name, as told by where it is in the window.
    pub fn nameless(&self) -> Vec<String> {
        self.nodes()
            .filter(|node| {
                let role = node["aria"]["role"].as_str().unwrap_or_default();
                USABLE.contains(&role) && name(node).is_empty()
            })
            .map(|node| format!("{} {}", node["aria"]["role"], node["element_id"]))
            .collect()
    }
}

impl App<'_> {
    /// Connects a screen reader, as one that is running does.
    pub fn listen(&mut self) {
        self.cx.simulate_accessibility_activation();
        self.cx.update(|window, _| window.refresh());
        self.settle();
    }

    /// What the screen reader is told about the window as it is now.
    pub fn heard(&mut self) -> Heard {
        let tree = self.cx.update(|window, _| window.debug_a11y_tree_json());
        Heard(serde_json::from_str(&tree.unwrap()).unwrap())
    }

    /// The name of what the screen reader is on: the row the keys are on, or else what has
    /// the keyboard.
    pub fn read_now(&mut self) -> String {
        let heard = self.heard();
        let on = heard.0["active_descendant_focus"]
            .as_str()
            .or_else(|| heard.0["gpui_focus"].as_str())
            .unwrap_or_default();
        name(&heard.0["nodes"][on]).to_owned()
    }
}
