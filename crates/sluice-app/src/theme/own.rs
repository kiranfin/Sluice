//! The user's own color schemes: one JSON file each in `themes` below the data folder. A file
//! names the built-in scheme it starts from and the colors that differ.

use crate::strings;
use std::{
    fs::{self, OpenOptions},
    io::{self, Write as _},
    path::{Path, PathBuf},
};

use serde_json::{Map, Value};
use sluice_core::{Accent, Appearance, ColorScheme};

use super::palette::{BUILT_IN, Palette};

/// The folder of the files, below the data folder.
const FOLDER: &str = "themes";

/// Why a file is not a color scheme.
#[derive(Debug, thiserror::Error)]
enum Broken {
    #[error("it cannot be read: {0}")]
    Read(#[from] io::Error),
    #[error("it is not a color scheme: {0}")]
    Format(#[from] serde_json::Error),
    #[error("there is no built-in scheme \"{0}\" to start from")]
    Base(String),
    #[error("there is no color \"{0}\"")]
    Token(String),
}

/// The color schemes found in the data folder.
#[derive(Default)]
pub struct OwnSchemes {
    /// By name, with the text of the file and the colors that come from it.
    schemes: Vec<(String, String, Palette)>,
}

impl OwnSchemes {
    /// Reads the folder below `data`. Also returns the names of the files that could not
    /// be used, so that the user can be told.
    #[must_use]
    pub fn read(data: &Path) -> (Self, Vec<String>) {
        let folder = data.join(FOLDER);
        let entries = match fs::read_dir(&folder) {
            Ok(entries) => entries,
            // Most people have no schemes of their own.
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Default::default(),
            Err(error) => {
                tracing::warn!(%error, "the color schemes cannot be listed");
                return (Self::default(), vec![FOLDER.into()]);
            }
        };
        let mut schemes = Vec::new();
        let mut broken = Vec::new();
        for path in entries.filter_map(|entry| Some(entry.ok()?.path())) {
            let Some(name) = scheme_name(&path) else {
                continue;
            };
            match load(&path) {
                Ok((text, palette)) => schemes.push((name, text, palette)),
                Err(error) => {
                    tracing::warn!(%error, scheme = %name, "a color scheme is not used");
                    broken.push(name);
                }
            }
        }
        schemes.sort_by_key(|(name, ..)| name.to_lowercase());
        broken.sort();
        (Self { schemes }, broken)
    }

    /// The names, in alphabetical order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.schemes.iter().map(|(name, ..)| name.as_str())
    }

    /// Whether the chosen scheme is there. The built-in ones always are.
    #[must_use]
    pub fn has(&self, scheme: &ColorScheme) -> bool {
        match scheme {
            ColorScheme::Own(name) => self.find(name).is_some(),
            _ => true,
        }
    }

    fn find(&self, name: &str) -> Option<&(String, String, Palette)> {
        self.schemes.iter().find(|(known, ..)| known == name)
    }

    /// The colors of the chosen look. A scheme whose file is gone looks like Graphit.
    #[must_use]
    pub fn palette(&self, appearance: &Appearance) -> Palette {
        let own = match &appearance.scheme {
            ColorScheme::Own(name) => self.find(name),
            _ => None,
        };
        match own {
            Some((.., palette)) => palette.clone().with(appearance.accent),
            None => Palette::load(&appearance.scheme, appearance.accent),
        }
    }

    /// Writes a new file with all colors of `scheme`, to be changed. An existing file is
    /// never replaced.
    ///
    /// # Errors
    ///
    /// Fails if the folder or the file cannot be written.
    pub fn create(&self, data: &Path, scheme: &ColorScheme) -> io::Result<(String, PathBuf)> {
        let text = self.template(scheme);
        let folder = data.join(FOLDER);
        fs::create_dir_all(&folder)?;
        // With a number behind it if the name is taken.
        let new_name = strings::OWN_SCHEME_NAME.get();
        let mut number = 1;
        loop {
            let name = match number {
                1 => new_name.to_owned(),
                number => format!("{new_name}-{number}"),
            };
            let path = folder.join(format!("{name}.json"));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut file) => {
                    file.write_all(text.as_bytes())?;
                    return Ok((name, path));
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => number += 1,
                Err(error) => return Err(error),
            }
        }
    }

    /// The content of a new file that looks like `scheme`.
    fn template(&self, scheme: &ColorScheme) -> String {
        if let ColorScheme::Own(name) = scheme
            && let Some((_, text, _)) = self.find(name)
        {
            return text.clone();
        }
        let (base, source) = BUILT_IN
            .iter()
            .find(|(_, built_in, _)| built_in == scheme)
            .map_or((BUILT_IN[0].0, BUILT_IN[0].2), |(base, _, source)| {
                (*base, *source)
            });
        source.replacen('{', &format!("{{\n  \"base\": \"{base}\","), 1)
    }
}

/// The name of the scheme in `path`, if it is a file for one.
fn scheme_name(path: &Path) -> Option<String> {
    let is_json = path.extension()?.eq_ignore_ascii_case("json");
    let name = path.file_stem()?.to_str()?;
    (is_json && path.is_file()).then(|| name.to_owned())
}

fn load(path: &Path) -> Result<(String, Palette), Broken> {
    let text = fs::read_to_string(path)?;
    let palette = parse(&text)?;
    Ok((text, palette))
}

/// The colors of a file: those of its base scheme with its own laid over them.
fn parse(text: &str) -> Result<Palette, Broken> {
    let mut own: Map<String, Value> = serde_json::from_str(text)?;
    let base = match own.remove("base") {
        Some(Value::String(base)) => base,
        Some(other) => return Err(Broken::Base(other.to_string())),
        None => BUILT_IN[0].0.to_owned(),
    };
    let source = BUILT_IN
        .iter()
        .find(|(name, ..)| *name == base)
        .ok_or(Broken::Base(base))?
        .2;
    let mut colors: Map<String, Value> = serde_json::from_str(source)?;
    overlay(&mut colors, own)?;
    Ok(serde_json::from_value(Value::Object(colors))?)
}

/// Puts the values of `own` into `colors`, which has to know every one of them.
fn overlay(colors: &mut Map<String, Value>, own: Map<String, Value>) -> Result<(), Broken> {
    for (token, value) in own {
        let Some(known) = colors.get_mut(&token) else {
            return Err(Broken::Token(token));
        };
        match (known, value) {
            (Value::Object(known), Value::Object(value)) => overlay(known, value)?,
            (known, value) => *known = value,
        }
    }
    Ok(())
}

impl Palette {
    /// The same colors with `accent` laid over them.
    fn with(mut self, accent: Accent) -> Self {
        self.apply(accent);
        self
    }
}

#[cfg(test)]
mod tests;
