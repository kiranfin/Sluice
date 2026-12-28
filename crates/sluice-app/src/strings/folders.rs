//! Linked folder pairs, bookmarks and web addresses.

use super::Text;

/// The star in the path bar, and the heading of the bookmarks in its menu.
pub const FOLDER_MARKS: Text = Text::new("Gemerkte Ordner", "Bookmarked folders");
/// Menu entry.
pub const MARK_FOLDER: Text = Text::new("Diesen Ordner merken", "Bookmark this folder");
/// Menu entry for a folder that is a bookmark.
pub const UNMARK_FOLDER: Text = Text::new(
    "Diesen Ordner nicht mehr merken",
    "Remove the bookmark of this folder",
);
/// Menu line without bookmarks.
pub const NO_MARKS: Text = Text::new("Noch keine", "None yet");
/// Heading in the menu of the star.
pub const PAIRS_HEADING: Text = Text::new(
    "Verknüpfte Ordner, öffnet beide Seiten",
    "Linked folders, opens both sides",
);
/// Opens the server form from the menu of the star.
pub const MANAGE_FOLDERS: Text = Text::new("Verwalten …", "Manage …");
/// Said after linking.
pub const FOLDERS_LINKED: Text = Text::new(
    "Die beiden Ordner sind jetzt verknüpft.",
    "The two folders are now linked.",
);
/// Status bar, on a server that links other folders.
pub const NOT_LINKED: Text = Text::new(
    "Diese Ordner sind nicht verknüpft",
    "These folders are not linked",
);
/// Kind of a search hit.
pub const HIT_MARK: Text = Text::new("Gemerkt", "Bookmark");

/// Field label of the server form.
pub const FIELD_WEB: Text = Text::new("Webadresse", "Web address");
/// Hint of that field.
pub const WEB_HINT: &str = "https://www.example.net";
/// Hint of the same field of a further pair, which has no label.
pub const PAIR_WEB_HINT: Text = Text::new(
    "Webadresse, zum Beispiel https://www.example.net",
    "Web address, for example https://www.example.net",
);
/// Label of the further pairs in the server form.
pub const MORE_PAIRS: Text = Text::new("Weitere Paare", "More pairs");
/// Shown without further pairs.
pub const NO_PAIRS: Text = Text::new(
    "Keine. Öffne beide Ordner und wähle „Ordner verknüpfen“.",
    "None. Open both folders and choose “Link folders”.",
);
/// Hint of the name of a pair.
pub const PAIR_NAME: Text = Text::new("Name", "Name");
/// Label of the bookmarks in the server form.
pub const MARKED: Text = Text::new("Gemerkt", "Bookmarked");
/// Shown without bookmarks.
pub const NOTHING_MARKED: Text = Text::new("Noch keine Ordner", "No folders yet");
/// Why the form cannot be saved.
pub const BAD_WEB_ADDRESS: Text = Text::new(
    "Die Webadresse muss mit http:// oder https:// beginnen und darf keine Leerzeichen, ? oder # \
     enthalten.",
    "The web address must start with http:// or https:// and must not contain spaces, ? or #.",
);
