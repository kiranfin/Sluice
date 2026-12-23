//! Pulls the `<Server>` elements out of the XML.

use std::collections::HashMap;

use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};

use super::ImportError;

/// The child elements of one server.
#[derive(Default)]
pub(super) struct Fields {
    values: HashMap<String, String>,
    /// How the password is written.
    pub(super) pass_encoding: String,
    /// Text directly inside the server element, the name in older files.
    pub(super) text: String,
}

impl Fields {
    /// The content of a child element, empty if there is none.
    pub(super) fn get(&self, name: &str) -> &str {
        self.values.get(name).map_or("", String::as_str)
    }
}

fn broken(error: impl std::fmt::Display) -> ImportError {
    ImportError(error.to_string())
}

/// All server elements of the document, wherever they are.
pub(super) fn servers(text: &str) -> Result<Vec<Fields>, ImportError> {
    let mut reader = Reader::from_str(text);
    let mut found = Vec::new();
    let mut is_filezilla = false;
    loop {
        match reader.read_event().map_err(broken)? {
            Event::Start(start) => match start.name().as_ref() {
                b"FileZilla3" => is_filezilla = true,
                b"Server" => found.push(server(&mut reader)?),
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
    }
    if is_filezilla {
        Ok(found)
    } else {
        Err(broken("the FileZilla3 element is missing"))
    }
}

fn server(reader: &mut Reader<&[u8]>) -> Result<Fields, ImportError> {
    let mut fields = Fields::default();
    loop {
        match reader.read_event().map_err(broken)? {
            Event::Start(start) => {
                let name = String::from_utf8_lossy(start.name().as_ref()).into_owned();
                if name == "Pass" {
                    fields.pass_encoding = encoding(&start)?;
                }
                let value = content(reader)?;
                fields.values.insert(name, value);
            }
            Event::End(_) => return Ok(fields),
            Event::Eof => return Err(broken("a server entry is cut off")),
            other => append(&mut fields.text, &other)?,
        }
    }
}

fn encoding(start: &BytesStart<'_>) -> Result<String, ImportError> {
    let attribute = start.try_get_attribute("encoding").map_err(broken)?;
    Ok(attribute.map_or_else(String::new, |found| {
        String::from_utf8_lossy(&found.value).into_owned()
    }))
}

/// The text of the current element, skipping elements inside it.
fn content(reader: &mut Reader<&[u8]>) -> Result<String, ImportError> {
    let mut text = String::new();
    let mut depth = 0_u32;
    loop {
        match reader.read_event().map_err(broken)? {
            Event::Start(_) => depth += 1,
            Event::End(_) if depth == 0 => return Ok(text),
            Event::End(_) => depth -= 1,
            Event::Eof => return Err(broken("an element is cut off")),
            other if depth == 0 => append(&mut text, &other)?,
            _ => {}
        }
    }
}

/// Adds what a text, CDATA or entity event stands for.
fn append(text: &mut String, event: &Event<'_>) -> Result<(), ImportError> {
    match event {
        Event::Text(part) => text.push_str(&part.decode().map_err(broken)?),
        Event::CData(part) => text.push_str(&part.decode().map_err(broken)?),
        Event::GeneralRef(entity) => {
            if let Some(character) = entity.resolve_char_ref().map_err(broken)? {
                text.push(character);
            } else {
                let name = entity.decode().map_err(broken)?;
                let value = quick_xml::escape::resolve_predefined_entity(&name)
                    .ok_or_else(|| broken(format!("unknown entity {name}")))?;
                text.push_str(value);
            }
        }
        _ => {}
    }
    Ok(())
}
