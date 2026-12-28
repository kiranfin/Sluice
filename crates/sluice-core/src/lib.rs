//! Core of Sluice: models and rules without any user interface or network code.

mod accent;
mod aftermath;
mod agent_key;
mod appearance;
mod archive;
mod changelog;
mod compare;
mod contrast;
mod copied;
mod edit;
mod entry;
mod file_kind;
mod filezilla;
mod folders;
mod groups;
mod history;
mod ignore;
mod import;
mod jump;
mod known_hosts;
mod language;
mod layout;
mod link;
mod local;
mod local_file;
mod log_buffer;
mod log_level;
mod log_view;
mod login_prompt;
mod names;
mod output;
mod permissions;
mod picture;
mod profile;
mod rate;
mod release;
mod remote_path;
mod retry;
mod route;
mod saves;
mod search;
mod server_command;
mod server_icon;
mod server_search;
mod settings;
mod shell_quote;
mod shortcut;
mod ssh_config;
mod store;
#[cfg(test)]
mod store_formats;
mod synced;
mod tab_names;
mod tail_note;
mod terminal;
mod text_file;
mod tree;
mod ui_language;
mod versions;
mod web_address;
mod window_place;

pub use accent::{AccentColor, Hsv, READABLE};
pub use aftermath::{Aftermath, Due, Uploads};
pub use agent_key::{AgentKey, key_kind};
pub use appearance::{Accent, Appearance, ColorScheme, Density, Typeface};
pub use archive::{
    ArchiveContents, ArchiveKind, ArchiveReading, ListingFormat, MOST_ARCHIVE_ENTRIES,
    MOST_PACKED_LETTERS, NAMED_ENTRIES, Refusal, bare_name, fits_one_command, free_name, named_as,
};
pub use changelog::{NoteBlock, VersionNotes, release_notes, versions_noted};
pub use compare::{Mark, Stamp, compare};
pub use contrast::{CONTRAST_LIMIT, Contrast, Note};
pub use copied::{path_lines, scp_command};
pub use edit::{FileState, Launch, SaveWatch, name_beside};
pub use entry::{Entry, EntryKind, SortKey, SortOrder, visible};
pub use file_kind::{FileKind, is_packed};
pub use filezilla::{Import, ImportError, parse_sitemanager};
pub use folders::{Bookmark, FolderPair};
pub use groups::{ServerGroup, grouped};
pub use history::{History, LONGEST_WAY, Way};
pub use ignore::IgnoreRules;
pub use import::{ImportedServer, not_yet_saved, toggle_pick};
pub use jump::TypeAhead;
pub use known_hosts::{HostAddress, HostKey, KnownHost, KnownHosts, Previous, Trust};
pub use language::Language;
pub use layout::{ColumnWidths, Layout, Panes, TerminalPlace};
pub use link::{Links, closest_linked};
pub use local::list_folder;
pub use local_file::{Content, Probe, Unwritten, probe, read_content, write_into, write_new};
pub use log_buffer::{LevelFilter, LogBuffer, LogFilter, LogRow};
pub use log_level::{LogLevel, goes_on, log_level};
pub use log_view::LogView;
pub use login_prompt::{asks_for_password, server_message, server_prompt, split_prompt};
pub use names::{NameError, check_name, shown_name, shown_text};
pub use output::{Output, OutputLine};
pub use permissions::{CommonMode, ModeChange, closes_folder, octal, symbols};
pub use picture::{
    LONGEST_SIDE, MOST_ANIMATION_PIXELS, MOST_PICTURE_BYTES, MOST_PIXELS, MOST_SVG_BYTES,
    PictureKind, drawn_scale, fit_scale, is_picture, is_vector, jpeg_is_complete,
    most_picture_bytes, shrunk, within_pixels, zoom_step,
};
pub use profile::{Login, Protocol, ServerId, ServerProfile, unique_id};
pub use rate::{Rate, TimeLeft};
pub use release::{
    PROJECT_PAGE, Release, SIGNATURE_FILE, SUMS_FILE, Version, checksum_of, is_offered,
};
pub use remote_path::RemotePath;
pub use retry::{PARALLEL_TRANSFERS, retry_delay};
pub use route::{RouteError, may_jump_through, reached_through, route};
pub use saves::{MOST_AT_ONCE, Saved, Verdict, save_target};
pub use search::{keeps, marked, search, search_either};
pub use server_command::{CommandError, CommandId, ServerCommand};
pub use server_icon::ServerIcon;
pub use server_search::{
    HitCount, LookIn, MOST_FILE_BYTES, MOST_HITS, MOST_HITS_IN_FILE, MOST_LINE_LETTERS, SearchHit,
    SearchQuestion,
};
pub use settings::{EditWith, EditorFontSize, Motion, Settings};
pub use shell_quote::shell_quote;
pub use shortcut::{Binding, Chord, Reach, Shortcuts, Unusable};
pub use ssh_config::{
    DiskFiles, LeftOut, LeftOutReason, LocalAccount, SshFiles, SshImport, read_ssh_config,
};
pub use store::{Store, StoreError};
pub use synced::Synced;
pub use tab_names::{TabFile, tab_names};
pub use tail_note::{FOLLOW_DENIED, FOLLOW_MISSING, TailNote, tail_note};
pub use terminal::{
    Cell, CellColor, Cursor, CursorKind, KeyPress, Screenful, Style, TerminalSize, key_bytes,
    link_at, paste_asks, paste_bytes, pasted_lines, xterm_rgb,
};
pub use text_file::{Encoding, LineEnding, Opening, TextFile, TextFormat, Unmappable};
pub use tree::{CompareRules, Difference, State};
pub use ui_language::{LanguageChoice, UiLanguage};
pub use versions::{Draft, KeptVersion, Replaced, Vault, VersionList, VersionRules};
pub use web_address::is_web_address;
pub use window_place::WindowPlace;
