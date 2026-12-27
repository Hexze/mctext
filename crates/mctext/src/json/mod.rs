mod events;
mod read;
mod write;

use std::fmt;

pub(crate) use events::{parse_click_event, parse_hover_event};
pub(crate) use read::parse;
pub(crate) use write::{write, write_click_event, write_hover_event};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    InvalidJson(String),
    InvalidEvent,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::InvalidJson(message) => write!(f, "invalid JSON: {message}"),
            ParseError::InvalidEvent => write!(f, "not a click or hover event"),
        }
    }
}

impl std::error::Error for ParseError {}
