//! What the tabs of the editor are called. Equal names are told apart by their folder, and
//! where that says nothing, by their server.

/// One file of the editor, as far as its tab needs to know it.
#[derive(Debug, Clone, Copy)]
pub struct TabFile<'a> {
    /// The name of the file.
    pub name: &'a str,
    /// The folder it lies in, with `/` or `\` between its parts.
    pub folder: &'a str,
    /// The server it is on.
    pub server: &'a str,
}

/// The titles of the tabs, in the order of `files`.
#[must_use]
pub fn tab_names(files: &[TabFile]) -> Vec<String> {
    let title = |(at, file): (usize, &TabFile)| {
        let others = files.iter().enumerate();
        let equal: Vec<&TabFile> = others
            .filter(|&(other, one)| other != at && one.name == file.name)
            .map(|(_, one)| one)
            .collect();
        if equal.is_empty() {
            return file.name.to_owned();
        }
        format!("{}, {}", file.name, apart(file, &equal))
    };
    let short: Vec<String> = files.iter().enumerate().map(title).collect();
    let once = |word: &String| short.iter().filter(|other| *other == word).count() == 1;
    let full = |(word, file): (&String, &TabFile)| {
        if once(word) {
            word.clone()
        } else {
            // Two that still look alike are told apart by everything there is.
            format!("{}, {}, {}", file.name, file.server, file.folder)
        }
    };
    short.iter().zip(files).map(full).collect()
}

/// The shortest word that sets `file` apart from the others of its name.
fn apart<'a>(file: &TabFile<'a>, equal: &[&TabFile]) -> &'a str {
    let folder = last_part(file.folder);
    let mut alike = equal.iter().filter(|one| last_part(one.folder) == folder);
    if alike.clone().next().is_none() {
        folder
    } else if alike.all(|one| one.server != file.server) {
        file.server
    } else {
        // Same server and the folders end alike, so only the whole path tells them apart.
        file.folder
    }
}

/// The name of the folder itself; a root is its own name.
fn last_part(folder: &str) -> &str {
    let mut parts = folder.rsplit(['/', '\\']);
    parts.find(|part| !part.is_empty()).unwrap_or(folder)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file<'a>(name: &'a str, folder: &'a str, server: &'a str) -> TabFile<'a> {
        TabFile {
            name,
            folder,
            server,
        }
    }

    #[test]
    fn a_name_of_its_own_stays_as_it_is() {
        let files = [
            file("index.php", "/var/www/shop", "Test"),
            file("style.css", "/var/www/shop", "Test"),
        ];
        assert_eq!(tab_names(&files), ["index.php", "style.css"]);
    }

    #[test]
    fn equal_names_are_told_apart_by_the_folder() {
        let files = [
            file("index.php", "/var/www/shop", "Test"),
            file("index.php", "/var/www/admin", "Test"),
        ];
        assert_eq!(tab_names(&files), ["index.php, shop", "index.php, admin"]);
    }

    #[test]
    fn then_by_the_server() {
        let files = [
            file("index.php", "/var/www/shop", "Test"),
            file("index.php", "/srv/shop", "Shop"),
            file("index.php", "/var/www/admin", "Test"),
        ];
        assert_eq!(
            tab_names(&files),
            ["index.php, Test", "index.php, Shop", "index.php, admin"]
        );
    }

    #[test]
    fn and_at_last_by_the_whole_folder() {
        let files = [
            file("a.txt", "/one/conf", "Test"),
            file("a.txt", "/two/conf", "Test"),
        ];
        assert_eq!(tab_names(&files), ["a.txt, /one/conf", "a.txt, /two/conf"]);
    }

    #[test]
    fn two_that_would_still_look_alike_say_everything() {
        let files = [
            file("a.txt", "/a/shop", "Test"),
            file("a.txt", "/b/shop", "Shop"),
            file("a.txt", "/c/web", "Test"),
            file("a.txt", "/d/web", "Shop"),
        ];
        assert_eq!(
            tab_names(&files),
            [
                "a.txt, Test, /a/shop",
                "a.txt, Shop, /b/shop",
                "a.txt, Test, /c/web",
                "a.txt, Shop, /d/web",
            ]
        );
    }

    #[test]
    fn folders_of_windows_and_the_root_have_a_name_too() {
        let files = [
            file("a.txt", r"S:\Projekte\shop", "Dieser PC"),
            file("a.txt", "/", "Test"),
        ];
        assert_eq!(tab_names(&files), ["a.txt, shop", "a.txt, /"]);
    }
}
