#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::json::{self, ParseError};
use crate::object::Uuid;
use crate::text::MCText;

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ClickEvent {
    OpenUrl(String),
    OpenFile(String),
    RunCommand(String),
    SuggestCommand(String),
    ChangePage(u32),
    CopyToClipboard(String),
    ShowDialog(Value),
    Custom { id: String, payload: Option<Value> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum HoverEvent {
    ShowText(MCText),
    ShowItem(ItemStack),
    ShowEntity(EntityTooltip),
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ItemStack {
    pub id: String,
    pub count: u32,
    pub components: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct EntityTooltip {
    pub entity_type: String,
    pub uuid: Uuid,
    pub name: Option<MCText>,
}

impl ClickEvent {
    pub fn parse_json(json: &str) -> Result<Self, ParseError> {
        json::parse_click_event(json)
    }

    pub fn to_json(&self) -> String {
        json::write_click_event(self)
    }
}

impl HoverEvent {
    pub fn parse_json(json: &str) -> Result<Self, ParseError> {
        json::parse_hover_event(json)
    }

    pub fn to_json(&self) -> String {
        json::write_hover_event(self)
    }
}

impl ItemStack {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            count: 1,
            components: None,
        }
    }
}
