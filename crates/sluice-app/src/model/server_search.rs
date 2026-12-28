//! What a search on the server has found so far, as the rows the list shows.

use sluice_core::{RemotePath, SearchHit};

/// One row of the result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FoundRow {
    /// Above the lines of one file, which is the hit at this place.
    File {
        /// Its first line.
        first: usize,
        /// How many of its lines follow.
        lines: usize,
    },
    /// The hit at this place.
    Hit(usize),
}

/// The hits of one search in the order they came.
#[derive(Debug, Default)]
pub(crate) struct Findings {
    hits: Vec<SearchHit>,
    rows: Vec<FoundRow>,
    /// The row above the lines of the last file.
    header: Option<usize>,
    files: usize,
}

impl Findings {
    /// Takes in one hit. The lines of a file come one after the other, so they follow one
    /// row that names it.
    pub(crate) fn add(&mut self, hit: SearchHit) {
        let at = self.hits.len();
        if matches!(hit, SearchHit::Line { .. }) {
            let same = self
                .hits
                .last()
                .is_some_and(|last| last.path() == hit.path());
            let open = self.header.filter(|_| same);
            let header = open.and_then(|header| self.rows.get_mut(header));
            if let Some(FoundRow::File { lines, .. }) = header {
                *lines += 1;
            } else {
                self.header = Some(self.rows.len());
                self.rows.push(FoundRow::File {
                    first: at,
                    lines: 1,
                });
                self.files += 1;
            }
        }
        self.rows.push(FoundRow::Hit(at));
        self.hits.push(hit);
    }

    pub(crate) fn rows(&self) -> &[FoundRow] {
        &self.rows
    }

    pub(crate) fn hit(&self, at: usize) -> Option<&SearchHit> {
        self.hits.get(at)
    }

    pub(crate) fn count(&self) -> usize {
        self.hits.len()
    }

    /// How many files the lines come from.
    pub(crate) fn files(&self) -> usize {
        self.files
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.hits.is_empty()
    }

    /// The row the arrow keys go to from `row`, skipping the names of files.
    pub(crate) fn step(&self, row: Option<usize>, down: bool) -> Option<usize> {
        let is_hit = |index: &usize| matches!(self.rows.get(*index), Some(FoundRow::Hit(_)));
        let next = match row {
            None => (0..self.rows.len()).find(is_hit),
            Some(row) if down => (row + 1..self.rows.len()).find(is_hit),
            Some(row) => (0..row).rev().find(is_hit),
        };
        next.or(row)
    }
}

/// Where `path` is below `folder`, which is how a hit is written.
pub(crate) fn below<'a>(folder: &RemotePath, path: &'a RemotePath) -> &'a str {
    let rest = path.as_str().strip_prefix(folder.as_str());
    rest.map_or(path.as_str(), |rest| rest.trim_start_matches('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(path: &str, number: u64) -> SearchHit {
        SearchHit::Line {
            path: RemotePath::parse(path),
            number,
            line: String::new(),
        }
    }

    #[test]
    fn the_lines_of_a_file_follow_its_name() {
        let mut found = Findings::default();
        found.add(line("/a", 1));
        found.add(line("/a", 4));
        found.add(line("/b", 2));
        let header = |first, lines| FoundRow::File { first, lines };
        assert_eq!(
            found.rows(),
            [
                header(0, 2),
                FoundRow::Hit(0),
                FoundRow::Hit(1),
                header(2, 1),
                FoundRow::Hit(2),
            ]
        );
        assert_eq!((found.count(), found.files()), (3, 2));
    }

    #[test]
    fn the_arrows_pass_over_the_names_of_files() {
        let mut found = Findings::default();
        found.add(line("/a", 1));
        found.add(line("/b", 2));
        assert_eq!(found.step(None, true), Some(1));
        assert_eq!(found.step(Some(1), true), Some(3));
        assert_eq!(found.step(Some(3), true), Some(3));
        assert_eq!(found.step(Some(3), false), Some(1));
        assert_eq!(found.step(Some(1), false), Some(1));
        assert_eq!(Findings::default().step(None, true), None);
    }

    #[test]
    fn hits_are_written_from_the_searched_folder_on() {
        let path = RemotePath::parse("/var/www/a/b.txt");
        assert_eq!(below(&RemotePath::parse("/var/www"), &path), "a/b.txt");
        assert_eq!(below(&RemotePath::root(), &path), "var/www/a/b.txt");
    }
}
