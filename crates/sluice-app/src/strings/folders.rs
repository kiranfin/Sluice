//! Linked folder pairs, bookmarks and web addresses.

/// The star in the path bar, and the heading of the bookmarks in its menu.
pub const FOLDER_MARKS: &str = "Gemerkte Ordner";
/// Menu entry.
pub const MARK_FOLDER: &str = "Diesen Ordner merken";
/// Menu entry for a folder that is a bookmark.
pub const UNMARK_FOLDER: &str = "Diesen Ordner nicht mehr merken";
/// Menu line without bookmarks.
pub const NO_MARKS: &str = "Noch keine";
/// Heading in the menu of the star.
pub const PAIRS_HEADING: &str = "Verknüpfte Ordner, öffnet beide Seiten";
/// Opens the server form from the menu of the star.
pub const MANAGE_FOLDERS: &str = "Verwalten …";
/// Said after linking.
pub const FOLDERS_LINKED: &str = "Die beiden Ordner sind jetzt verknüpft.";
/// Status bar, on a server that links other folders.
pub const NOT_LINKED: &str = "Diese Ordner sind nicht verknüpft";
/// Kind of a search hit.
pub const HIT_MARK: &str = "Gemerkt";

/// Field label of the server form.
pub const FIELD_WEB: &str = "Webadresse";
/// Hint of that field.
pub const WEB_HINT: &str = "https://www.example.net";
/// Hint of the same field of a further pair, which has no label.
pub const PAIR_WEB_HINT: &str = "Webadresse, zum Beispiel https://www.example.net";
/// Label of the further pairs in the server form.
pub const MORE_PAIRS: &str = "Weitere Paare";
/// Shown without further pairs.
pub const NO_PAIRS: &str = "Keine. Öffne beide Ordner und wähle „Ordner verknüpfen“.";
/// Hint of the name of a pair.
pub const PAIR_NAME: &str = "Name";
/// Label of the bookmarks in the server form.
pub const MARKED: &str = "Gemerkt";
/// Shown without bookmarks.
pub const NOTHING_MARKED: &str = "Noch keine Ordner";
/// Why the form cannot be saved.
pub const BAD_WEB_ADDRESS: &str = "Die Webadresse muss mit http:// oder https:// beginnen und darf keine Leerzeichen, ? oder # \
     enthalten.";
