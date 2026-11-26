use crate::color::TextColor;
use crate::object::{
    BLOCKS_ATLAS, PlayerHead, PlayerProfile, ProfileProperty, Sprite, TextObject, Uuid,
};
use crate::style::Style;
use crate::text::{MCText, Span};
use serde_json::{Map, Value};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    InvalidJson(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::InvalidJson(msg) => write!(f, "invalid JSON: {}", msg),
        }
    }
}

impl std::error::Error for ParseError {}

pub fn try_parse_json_component(json: &str) -> Result<MCText, ParseError> {
    let value =
        serde_json::from_str::<Value>(json).map_err(|e| ParseError::InvalidJson(e.to_string()))?;
    Ok(parse_value(&value))
}

fn parse_value(value: &Value) -> MCText {
    let mut text = MCText::new();
    extract_spans(value, None, Style::default(), &mut text);
    text
}

fn extract_color(obj: &Map<String, Value>, fallback: Option<TextColor>) -> Option<TextColor> {
    obj.get("color")
        .and_then(|v| v.as_str())
        .and_then(TextColor::parse)
        .or(fallback)
}

fn extract_style(obj: &Map<String, Value>, parent: &Style) -> Style {
    let get_bool = |key: &str, default: bool| -> bool {
        obj.get(key).and_then(|v| v.as_bool()).unwrap_or(default)
    };

    Style {
        bold: get_bool("bold", parent.bold),
        italic: get_bool("italic", parent.italic),
        underlined: get_bool("underlined", parent.underlined),
        strikethrough: get_bool("strikethrough", parent.strikethrough),
        obfuscated: get_bool("obfuscated", parent.obfuscated),
    }
}

fn push_text_with_inheritance(
    content: &str,
    color: Option<TextColor>,
    style: Style,
    text: &mut MCText,
) {
    for span in MCText::parse_with_base(content, color, style).into_spans() {
        text.push(span);
    }
}

fn extract_spans(
    value: &Value,
    parent_color: Option<TextColor>,
    parent_style: Style,
    text: &mut MCText,
) -> (Option<TextColor>, Style) {
    match value {
        Value::String(s) => {
            push_text_with_inheritance(s, parent_color, parent_style, text);
            (parent_color, parent_style)
        }
        Value::Object(obj) => {
            let color = extract_color(obj, parent_color);
            let style = extract_style(obj, &parent_style);

            push_contents(obj, color, style, text);

            if let Some(extra) = obj.get("extra").and_then(|v| v.as_array()) {
                for item in extra {
                    extract_spans(item, color, style, text);
                }
            }

            (color, style)
        }
        Value::Array(items) => extract_array(items, parent_color, parent_style, text),
        _ => (parent_color, parent_style),
    }
}

/// A component's own content, matched in the game's order: text, translation, then object.
fn push_contents(
    obj: &Map<String, Value>,
    color: Option<TextColor>,
    style: Style,
    text: &mut MCText,
) {
    let string = |key: &str| obj.get(key).and_then(Value::as_str);
    if let Some(content) = string("text") {
        push_text_with_inheritance(content, color, style, text);
    } else if let Some(key) = string("translate") {
        text.push(Span {
            color,
            style,
            ..Span::new(key)
        });
    } else if let Some(object) = text_object(obj) {
        text.push(Span {
            color,
            style,
            ..Span::from_object(object)
        });
    } else if let Some(fallback) = obj.get("fallback").filter(|_| is_object(obj)) {
        extract_spans(fallback, color, style, text);
    }
}

/// The object an `{"object": ...}` component draws. Without an `object` key the type comes
/// from the keys present, as in the game: `sprite` for an atlas sprite, `player` for a head.
fn text_object(obj: &Map<String, Value>) -> Option<TextObject> {
    let kind = match obj.get("object").and_then(Value::as_str) {
        Some(kind) => kind,
        None if obj.contains_key("sprite") => "atlas",
        None if obj.contains_key("player") => "player",
        None => return None,
    };
    match kind {
        "atlas" => atlas_sprite(obj).map(TextObject::Sprite),
        "player" => player_head(obj).map(TextObject::PlayerHead),
        _ => None,
    }
}

fn atlas_sprite(obj: &Map<String, Value>) -> Option<Sprite> {
    let sprite = obj.get("sprite").and_then(Value::as_str)?;
    let atlas = obj
        .get("atlas")
        .and_then(Value::as_str)
        .unwrap_or(BLOCKS_ATLAS);
    Some(Sprite::new(atlas, sprite))
}

fn player_head(obj: &Map<String, Value>) -> Option<PlayerHead> {
    let profile = match obj.get("player")? {
        Value::String(name) => PlayerProfile::named(name),
        Value::Object(profile) => player_profile(profile)?,
        _ => return None,
    };
    let hat = obj.get("hat").and_then(Value::as_bool).unwrap_or(true);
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

/// A UUID as the game's four signed integers, or as a string.
fn parse_uuid(value: &Value) -> Option<Uuid> {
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

fn is_object(obj: &Map<String, Value>) -> bool {
    ["object", "sprite", "player"]
        .iter()
        .any(|key| obj.contains_key(*key))
}

fn extract_array(
    items: &[Value],
    parent_color: Option<TextColor>,
    parent_style: Style,
    text: &mut MCText,
) -> (Option<TextColor>, Style) {
    let Some((first, rest)) = items.split_first() else {
        return (parent_color, parent_style);
    };
    let (color, style) = extract_spans(first, parent_color, parent_style, text);
    for item in rest {
        extract_spans(item, color, style, text);
    }
    (color, style)
}

pub fn to_json(text: &MCText) -> String {
    if text.spans().is_empty() {
        return r#"{"text":""}"#.to_string();
    }

    if text.spans().len() == 1 {
        let span = &text.spans()[0];
        return span_to_json(span);
    }

    let mut components: Vec<String> = Vec::new();
    components.push(r#"{"text":""}"#.to_string());

    for span in text.spans() {
        components.push(span_to_json(span));
    }

    format!("[{}]", components.join(","))
}

fn object_fields(object: &TextObject) -> Vec<String> {
    let field = |key: &str, value: Value| format!("{}:{value}", Value::from(key));
    match object {
        TextObject::Sprite(sprite) => vec![
            field("object", "atlas".into()),
            field("atlas", sprite.atlas.as_str().into()),
            field("sprite", sprite.sprite.as_str().into()),
        ],
        TextObject::PlayerHead(head) => {
            let mut fields = vec![
                field("object", "player".into()),
                field("player", profile_json(&head.profile)),
            ];
            if !head.hat {
                fields.push(field("hat", false.into()));
            }
            fields
        }
    }
}

/// A profile with only a name is written as that name, the form commands usually take.
fn profile_json(profile: &PlayerProfile) -> Value {
    let name_only = PlayerProfile {
        name: profile.name.clone(),
        ..PlayerProfile::default()
    };
    if let (true, Some(name)) = (*profile == name_only, &profile.name) {
        return name.as_str().into();
    }
    let mut map = Map::new();
    if let Some(name) = &profile.name {
        map.insert("name".into(), name.as_str().into());
    }
    if let Some(id) = profile.id {
        map.insert("id".into(), id.to_int_array().to_vec().into());
    }
    if !profile.properties.is_empty() {
        let properties = profile
            .properties
            .iter()
            .map(property_json)
            .collect::<Vec<_>>();
        map.insert("properties".into(), properties.into());
    }
    if let Some(texture) = &profile.texture {
        map.insert("texture".into(), texture.as_str().into());
    }
    Value::Object(map)
}

fn property_json(property: &ProfileProperty) -> Value {
    let mut map = Map::new();
    map.insert("name".into(), property.name.as_str().into());
    map.insert("value".into(), property.value.as_str().into());
    if let Some(signature) = &property.signature {
        map.insert("signature".into(), signature.as_str().into());
    }
    Value::Object(map)
}

fn span_to_json(span: &Span) -> String {
    let mut parts = Vec::new();

    match &span.object {
        Some(object) => parts.extend(object_fields(object)),
        None => parts.push(format!(r#""text":{}"#, Value::from(span.text.as_str()))),
    }

    if let Some(color) = span.color {
        let color_str = match color {
            TextColor::Named(named) => named.name().to_string(),
            TextColor::Rgb { r, g, b } => format!("#{:02x}{:02x}{:02x}", r, g, b),
        };
        parts.push(format!(r#""color":"{}""#, color_str));
    }

    if span.style.bold {
        parts.push(r#""bold":true"#.to_string());
    }
    if span.style.italic {
        parts.push(r#""italic":true"#.to_string());
    }
    if span.style.underlined {
        parts.push(r#""underlined":true"#.to_string());
    }
    if span.style.strikethrough {
        parts.push(r#""strikethrough":true"#.to_string());
    }
    if span.style.obfuscated {
        parts.push(r#""obfuscated":true"#.to_string());
    }

    format!("{{{}}}", parts.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NamedColor;

    #[test]
    fn test_parse_json() {
        let json = r#"{"text":"","extra":[{"text":"Hello ","color":"gold"},{"text":"World","color":"aqua"}]}"#;
        let text = try_parse_json_component(json).unwrap();
        assert_eq!(text.plain_text(), "Hello World");
        assert_eq!(text.spans().len(), 2);
    }

    #[test]
    fn test_to_json() {
        let mut text = MCText::new();
        text.push(Span::new("Hello").with_color(NamedColor::Gold));
        let json = to_json(&text);
        assert!(json.contains("gold") && json.contains("Hello"));
    }
}
