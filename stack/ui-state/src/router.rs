//! Client-side routing. An app supplies the typed routes and components.
//! The browser owns web history. Other renderers can use [`History`].

use std::fmt::Write;
use ui::element::Element;

/// Implement this on an enum, matching patterns such as `["blog", id]` and
/// parsing each parameter into its field type. Segments are decoded text.
pub trait Route: Sized + Eq {
    fn from_segments(segments: &[&str]) -> Option<Self>;
    fn segments(&self) -> Vec<String>;
    fn view(&self) -> Element;
    fn not_found(path: &str) -> Element;
}

#[derive(Debug, PartialEq, Eq)]
pub enum Location<R> {
    Page(R),
    NotFound(String),
}

impl<R: Route> Location<R> {
    /// Accept a rooted path, ignoring any query or fragment. Split before
    /// decoding so a parameter containing an encoded slash stays one field.
    pub fn parse(url: &str) -> Self {
        let path = &url[..url.find(['?', '#']).unwrap_or(url.len())];
        match resolve(path) {
            Some(route) => Self::Page(route),
            None => Self::NotFound(path.to_owned()),
        }
    }

    pub fn view(&self) -> Element {
        match self {
            Self::Page(route) => route.view(),
            Self::NotFound(path) => R::not_found(path),
        }
    }
}

fn resolve<R: Route>(path: &str) -> Option<R> {
    let rest = path.strip_prefix('/')?;
    if rest.is_empty() {
        return R::from_segments(&[]);
    }
    let segments = rest.split('/').map(decode).collect::<Option<Vec<_>>>()?;
    let parts: Vec<_> = segments.iter().map(String::as_str).collect();
    R::from_segments(&parts)
}

fn decode(segment: &str) -> Option<String> {
    let mut bytes = segment.bytes();
    let mut out = Vec::with_capacity(segment.len());
    while let Some(b) = bytes.next() {
        match b {
            b'%' => {
                let hi = char::from(bytes.next()?).to_digit(16)?;
                let lo = char::from(bytes.next()?).to_digit(16)?;
                out.push((hi * 16 + lo) as u8);
            }
            b'\\' | 0..=31 | 127 => return None,
            _ => out.push(b),
        }
    }
    let text = String::from_utf8(out).ok()?;
    // Browsers collapse dot segments, even when the dots are escaped.
    match text.as_str() {
        "" | "." | ".." => None,
        _ => Some(text),
    }
}

/// The variant has no representable path or its path selects another route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadLink;

/// Build a rooted link, escaping each parameter separately. Check the
/// inverse mapping too: e.g. a post slug "new" might select the editor.
pub fn href<R: Route>(route: &R) -> Result<String, BadLink> {
    let mut path = String::from("/");
    for (i, part) in route.segments().iter().enumerate() {
        if part.is_empty() {
            return Err(BadLink);
        }
        if i != 0 {
            path.push('/');
        }
        for byte in part.bytes() {
            if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                path.push(char::from(byte));
            } else {
                write!(path, "%{byte:02X}").unwrap();
            }
        }
    }
    if resolve::<R>(&path).as_ref() != Some(route) {
        return Err(BadLink);
    }
    Ok(path)
}

/// History for renderers without browser history. Always has a current page.
pub struct History<R> {
    entries: Vec<Location<R>>,
    index: usize,
}

impl<R: Route> History<R> {
    pub fn new(url: &str) -> Self {
        Self {
            entries: vec![Location::parse(url)],
            index: 0,
        }
    }

    pub fn current(&self) -> &Location<R> {
        &self.entries[self.index]
    }

    /// A successful push after going back replaces the forward branch.
    pub fn push(&mut self, route: R) -> Result<(), BadLink> {
        href(&route)?;
        self.entries.truncate(self.index + 1);
        self.entries.push(Location::Page(route));
        self.index += 1;
        Ok(())
    }

    pub fn back(&mut self) -> bool {
        if self.index == 0 {
            return false;
        }
        self.index -= 1;
        true
    }

    pub fn forward(&mut self) -> bool {
        if self.index + 1 == self.entries.len() {
            return false;
        }
        self.index += 1;
        true
    }
}
