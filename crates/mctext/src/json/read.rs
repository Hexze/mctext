use std::borrow::Cow;
use std::sync::Arc;

use serde_json::{Map, Value};

use super::ParseError;
use super::events::{read_click_event, read_hover_event};
use super::write::size_without_hover;
use crate::color::TextColor;
use crate::event::HoverEvent;
use crate::object::{
    BLOCKS_ATLAS, OBJECT_PLACEHOLDER, PlayerHead, PlayerProfile, ProfileProperty, Sprite,
    TextObject, Uuid,
};
use crate::style::Style;
use crate::text::{MCText, Span, parse_legacy};
use crate::translate::{self, TemplatePart};

const MAX_EXPANDED_SIZE: usize = 8 * 1024 * 1024;

pub(super) struct Reader {
    remaining: usize,
    exceeded: bool,
    measured_hover: Option<(Arc<HoverEvent>, usize)>,
}

pub(crate) fn parse(json: &str) -> Result<MCText, ParseError> {
    let value = parse_value(json)?;
    let mut reader = Reader::new();
    let text = reader.text(&value);
    reader.finish(text)
}

pub(crate) fn parse_value(json: &str) -> Result<Value, ParseError> {
    serde_json::from_str(json).map_err(|error| ParseError::InvalidJson(error.to_string()))
}

pub(super) fn parse_uuid(value: &Value) -> Option<Uuid> {
    match value {
        Value::String(text) => Uuid::parse(text),
        Value::Array(parts) => {
            let parts: Vec<i32> = parts
                .iter()
                .map(|part| part.as_i64().and_then(|p| i32::try_from(p).ok()))
                .collect::<Option<_>>()?;
            Some(Uuid::from_int_array(parts.try_into().ok()?))
        }
        _ => None,
    }
}

impl Reader {
    pub fn new() -> Self {
        Self {
            remaining: MAX_EXPANDED_SIZE,
            exceeded: false,
            measured_hover: None,
        }
    }

    pub fn text(&mut self, value: &Value) -> MCText {
        let mut text = MCText::new();
        self.component(value, &Span::default(), &mut text);
        text
    }

    pub fn finish<T>(self, read: T) -> Result<T, ParseError> {
        if self.exceeded {
            return Err(ParseError::TooLarge);
        }
        Ok(read)
    }

    fn component<'a>(
        &mut self,
        value: &Value,
        parent: &'a Span,
        text: &mut MCText,
    ) -> Cow<'a, Span> {
        match value {
            Value::String(content) => {
                self.extend(text, parse_legacy(content, parent));
                Cow::Borrowed(parent)
            }
            Value::Array(items) => self.array(items, parent, text),
            Value::Object(component) if !self.exceeded => {
                let style = self.inherit_style(component, parent);
                self.charge(&style);
                self.contents(component, &style, text);
                let children = component.get("extra").and_then(Value::as_array);
                for child in children.into_iter().flatten() {
                    self.component(child, &style, text);
                }
                Cow::Owned(style)
            }
            _ => Cow::Borrowed(parent),
        }
    }

    fn array<'a>(&mut self, items: &[Value], parent: &'a Span, text: &mut MCText) -> Cow<'a, Span> {
        let Some((first, siblings)) = items.split_first() else {
            return Cow::Borrowed(parent);
        };
        let style = self.component(first, parent, text);
        for sibling in siblings {
            self.component(sibling, &style, text);
        }
        style
    }

    fn inherit_style(&mut self, component: &Map<String, Value>, parent: &Span) -> Span {
        let flag = |key: &str, inherited: bool| {
            component
                .get(key)
                .and_then(Value::as_bool)
                .unwrap_or(inherited)
        };
        let string = |key: &str| component.get(key).and_then(Value::as_str);
        Span {
            text: String::new(),
            color: string("color").and_then(TextColor::parse).or(parent.color),
            shadow_color: component
                .get("shadow_color")
                .and_then(read_argb)
                .or(parent.shadow_color),
            style: Style {
                bold: flag("bold", parent.style.bold),
                italic: flag("italic", parent.style.italic),
                underlined: flag("underlined", parent.style.underlined),
                strikethrough: flag("strikethrough", parent.style.strikethrough),
                obfuscated: flag("obfuscated", parent.style.obfuscated),
            },
            font: string("font")
                .map(str::to_string)
                .or_else(|| parent.font.clone()),
            click_event: read_click_event(component).or_else(|| parent.click_event.clone()),
            hover_event: read_hover_event(component, self)
                .map(Arc::new)
                .or_else(|| parent.hover_event.clone()),
            insertion: string("insertion")
                .map(str::to_string)
                .or_else(|| parent.insertion.clone()),
            object: None,
        }
    }

    fn contents(&mut self, component: &Map<String, Value>, style: &Span, text: &mut MCText) {
        let string = |key: &str| component.get(key).and_then(Value::as_str);
        if let Some(content) = string("text") {
            self.extend(text, parse_legacy(content, style));
        } else if let Some(key) = string("translate") {
            self.translation(component, key, style, text);
        } else if let Some(selector) = string("selector") {
            self.extend(text, parse_legacy(selector, style));
        } else if let Some(key) = string("keybind") {
            self.extend(text, parse_legacy(&translate::keybind(key), style));
        } else if let Some(object) = text_object(component) {
            let span = Span {
                object: Some(object),
                ..style.with_text(OBJECT_PLACEHOLDER)
            };
            self.extend(text, [span]);
        } else if let Some(fallback) = component.get("fallback").filter(|_| is_object(component)) {
            self.component(fallback, style, text);
        }
    }

    fn translation(
        &mut self,
        component: &Map<String, Value>,
        key: &str,
        style: &Span,
        text: &mut MCText,
    ) {
        let fallback = component.get("fallback").and_then(Value::as_str);
        let arguments = component
            .get("with")
            .and_then(Value::as_array)
            .map_or(&[][..], Vec::as_slice);
        let template = translate::lookup(key).or(fallback).unwrap_or(key);
        let Some(parts) = translate::decompose(template, arguments.len()) else {
            self.extend(text, parse_legacy(template, style));
            return;
        };
        let arguments: Vec<MCText> = arguments
            .iter()
            .map(|argument| self.argument(argument, style))
            .collect();
        for part in parts {
            match part {
                TemplatePart::Literal(literal) => self.extend(text, parse_legacy(literal, style)),
                TemplatePart::Argument(index) => {
                    self.extend(text, arguments[index].spans().iter().cloned());
                }
            }
        }
    }

    fn argument(&mut self, argument: &Value, style: &Span) -> MCText {
        let mut text = MCText::new();
        match argument {
            Value::Number(_) | Value::Bool(_) => {
                self.extend(&mut text, parse_legacy(&argument.to_string(), style));
            }
            component => {
                self.component(component, style, &mut text);
            }
        }
        text
    }

    fn extend(&mut self, text: &mut MCText, spans: impl IntoIterator<Item = Span>) {
        let mut spans = spans.into_iter();
        while !self.exceeded
            && let Some(span) = spans.next()
        {
            self.charge(&span);
            text.push(span);
        }
    }

    fn charge(&mut self, span: &Span) {
        let hover_size = span
            .hover_event
            .as_ref()
            .map_or(0, |hover| self.hover_size(hover));
        let size = size_without_hover(span).saturating_add(hover_size);
        match self.remaining.checked_sub(size) {
            Some(remaining) => self.remaining = remaining,
            None => self.exceeded = true,
        }
    }

    fn hover_size(&mut self, hover: &Arc<HoverEvent>) -> usize {
        match &self.measured_hover {
            Some((measured, size)) if Arc::ptr_eq(measured, hover) => *size,
            _ => {
                let size = hover.to_json().len();
                self.measured_hover = Some((hover.clone(), size));
                size
            }
        }
    }
}

fn read_argb(value: &Value) -> Option<u32> {
    if let Some(packed) = value.as_i64() {
        return i32::try_from(packed).ok().map(|argb| argb as u32);
    }
    let channels: Vec<f64> = value
        .as_array()?
        .iter()
        .map(Value::as_f64)
        .collect::<Option<_>>()?;
    let [red, green, blue, alpha] = channels.try_into().ok()?;
    let byte = |channel: f64| (channel.clamp(0.0, 1.0) as f32 * 255.0).floor() as u32;
    Some(byte(alpha) << 24 | byte(red) << 16 | byte(green) << 8 | byte(blue))
}

fn is_object(component: &Map<String, Value>) -> bool {
    ["object", "sprite", "player"]
        .iter()
        .any(|key| component.contains_key(*key))
}

fn text_object(component: &Map<String, Value>) -> Option<TextObject> {
    let kind = match component.get("object").and_then(Value::as_str) {
        Some(kind) => kind,
        None if component.contains_key("sprite") => "atlas",
        None if component.contains_key("player") => "player",
        None => return None,
    };
    match kind {
        "atlas" => atlas_sprite(component).map(TextObject::Sprite),
        "player" => player_head(component).map(TextObject::PlayerHead),
        _ => None,
    }
}

fn atlas_sprite(component: &Map<String, Value>) -> Option<Sprite> {
    let sprite = component.get("sprite").and_then(Value::as_str)?;
    let atlas = component
        .get("atlas")
        .and_then(Value::as_str)
        .unwrap_or(BLOCKS_ATLAS);
    Some(Sprite::new(atlas, sprite))
}

fn player_head(component: &Map<String, Value>) -> Option<PlayerHead> {
    let profile = match component.get("player")? {
        Value::String(name) => PlayerProfile::named(name),
        Value::Object(profile) => player_profile(profile)?,
        _ => return None,
    };
    let hat = component
        .get("hat")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    Some(PlayerHead { profile, hat })
}

fn player_profile(profile: &Map<String, Value>) -> Option<PlayerProfile> {
    let string = |key: &str| profile.get(key).and_then(Value::as_str).map(str::to_string);
    let id = match profile.get("id") {
        None => None,
        Some(id) => Some(parse_uuid(id)?),
    };
    let properties = match profile.get("properties") {
        None => Vec::new(),
        Some(properties) => parse_properties(properties)?,
    };
    Some(PlayerProfile {
        name: string("name"),
        id,
        properties,
        texture: string("texture"),
    })
}

fn parse_properties(value: &Value) -> Option<Vec<ProfileProperty>> {
    value
        .as_array()?
        .iter()
        .map(|property| {
            let string = |key: &str| {
                property
                    .get(key)
                    .and_then(Value::as_str)
                    .map(str::to_string)
            };
            Some(ProfileProperty {
                name: string("name")?,
                value: string("value")?,
                signature: string("signature"),
            })
        })
        .collect()
}
