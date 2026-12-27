use std::fmt;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::json::{self, ParseError};
use crate::object::Uuid;
use crate::text::MCText;

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum ClickEvent {
    OpenUrl(String),
    OpenFile(String),
    RunCommand(String),
    SuggestCommand(String),
    ChangePage(u32),
    CopyToClipboard(String),
    ShowDialog(JsonData),
    Custom {
        id: String,
        payload: Option<JsonData>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum HoverEvent {
    ShowText(MCText),
    ShowItem(ItemStack),
    ShowEntity(EntityTooltip),
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub struct ItemStack {
    pub id: String,
    pub count: u32,
    pub components: Option<JsonData>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub struct EntityTooltip {
    pub entity_type: String,
    pub uuid: Uuid,
    pub name: Option<MCText>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct JsonData(pub(crate) Value);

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

    pub fn with_count(mut self, count: u32) -> Self {
        self.count = count;
        self
    }

    pub fn with_components(mut self, components: JsonData) -> Self {
        self.components = Some(components);
        self
    }
}

impl EntityTooltip {
    pub fn new(entity_type: impl Into<String>, uuid: Uuid) -> Self {
        Self {
            entity_type: entity_type.into(),
            uuid,
            name: None,
        }
    }

    pub fn with_name(mut self, name: MCText) -> Self {
        self.name = Some(name);
        self
    }
}

impl JsonData {
    pub fn parse(json: &str) -> Result<Self, ParseError> {
        json::parse_value(json).map(Self)
    }
}

impl fmt::Display for JsonData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
