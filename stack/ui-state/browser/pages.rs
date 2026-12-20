//! The same route definitions serve the browser and in-memory tests.

use super::Route;
use ui::element::Element;

#[derive(Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    Post(u32),
    NewTag,
    Tag(String),
}

impl Route for Page {
    fn from_segments(segments: &[&str]) -> Option<Self> {
        Some(match segments {
            [] => Self::Home,
            ["blog", id] => Self::Post(id.parse().ok()?),
            ["tags", "new"] => Self::NewTag,
            ["tags", name] => Self::Tag((*name).into()),
            _ => return None,
        })
    }

    fn segments(&self) -> Vec<String> {
        match self {
            Self::Home => vec![],
            Self::Post(id) => vec!["blog".into(), id.to_string()],
            Self::NewTag => vec!["tags".into(), "new".into()],
            Self::Tag(name) => vec!["tags".into(), name.clone()],
        }
    }

    fn view(&self) -> Element {
        match self {
            Self::Home => Element::text("Home"),
            Self::Post(id) => Element::text(&format!("Post {id}")),
            Self::NewTag => Element::text("New tag"),
            Self::Tag(name) => Element::text(&format!("Tag {name}")),
        }
    }

    fn not_found(path: &str) -> Element {
        Element::text(&format!("Missing {path}"))
    }
}
