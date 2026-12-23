//! The pictures a server can have in the lists.

use serde::{Deserialize, Serialize};

/// The enum, the list of all of them and the names in the server list from one table.
macro_rules! server_icons {
    ($first:ident => $first_key:literal, $($variant:ident => $key:literal,)+) => {
        /// The picture of a server in the lists, to tell servers apart at a glance.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
        pub enum ServerIcon {
            #[default]
            #[doc = $first_key]
            #[serde(rename = $first_key)]
            $first,
            $(
                #[doc = $key]
                #[serde(rename = $key)]
                $variant,
            )+
        }

        impl ServerIcon {
            /// Every icon, in the order they are offered and declared.
            pub const ALL: [Self; [$first_key, $($key),+].len()] =
                [Self::$first, $(Self::$variant),+];

            /// How it is written in the server list.
            #[must_use]
            pub const fn key(self) -> &'static str {
                match self {
                    Self::$first => $first_key,
                    $(Self::$variant => $key,)+
                }
            }
        }
    };
}

server_icons! {
    Server => "server",
    Globe => "globe",
    Cloud => "cloud",
    Database => "database",
    Home => "home",
    Computer => "computer",
    Terminal => "terminal",
    Code => "code",
    Cart => "cart",
    Star => "star",
    HardDrive => "hard-drive",
    Cpu => "cpu",
    Network => "network",
    Router => "router",
    Wifi => "wifi",
    Laptop => "laptop",
    Smartphone => "smartphone",
    Printer => "printer",
    Mail => "mail",
    MessageCircle => "message-circle",
    Rss => "rss",
    Link => "link",
    Lock => "lock",
    Key => "key",
    Shield => "shield",
    GitBranch => "git-branch",
    Bug => "bug",
    Braces => "braces",
    Box => "box",
    Package => "package",
    Container => "container",
    Bot => "bot",
    FlaskConical => "flask-conical",
    Wrench => "wrench",
    Settings => "settings",
    Store => "store",
    Building => "building-2",
    Briefcase => "briefcase",
    CreditCard => "credit-card",
    Chart => "chart-column",
    Users => "users",
    GraduationCap => "graduation-cap",
    BookOpen => "book-open",
    Newspaper => "newspaper",
    Camera => "camera",
    Music => "music",
    Film => "film",
    Gamepad => "gamepad-2",
    Palette => "palette",
    Heart => "heart",
    Flag => "flag",
    Zap => "zap",
    Flame => "flame",
    Rocket => "rocket",
    Leaf => "leaf",
    Coffee => "coffee",
    Gem => "gem",
    Crown => "crown",
    PawPrint => "paw-print",
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_saved_under_its_own_name() {
        for (place, icon) in ServerIcon::ALL.into_iter().enumerate() {
            assert_eq!(icon as usize, place);
            let saved = serde_json::to_value(icon).unwrap();
            assert_eq!(saved, icon.key());
            assert_eq!(serde_json::from_value::<ServerIcon>(saved).unwrap(), icon);
        }
    }
}
