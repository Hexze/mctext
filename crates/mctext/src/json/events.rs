use serde_json::{Map, Value};

use super::ParseError;
use super::read::{Reader, parse_uuid, parse_value};
use crate::event::{ClickEvent, EntityTooltip, HoverEvent, ItemStack, JsonData};

type Object = Map<String, Value>;

pub(crate) fn parse_click_event(json: &str) -> Result<ClickEvent, ParseError> {
    let value = parse_value(json)?;
    let event = value.as_object().ok_or(ParseError::InvalidEvent)?;
    modern_click_event(event)
        .or_else(|| legacy_click_event(event))
        .ok_or(ParseError::InvalidEvent)
}

pub(crate) fn parse_hover_event(json: &str) -> Result<HoverEvent, ParseError> {
    let value = parse_value(json)?;
    let event = value.as_object().ok_or(ParseError::InvalidEvent)?;
    let mut reader = Reader::new();
    let hover = modern_hover_event(event, &mut reader)
        .or_else(|| legacy_hover_event(event, &mut reader))
        .ok_or(ParseError::InvalidEvent)?;
    reader.finish(hover)
}

pub(super) fn read_click_event(component: &Object) -> Option<ClickEvent> {
    if let Some(event) = object_field(component, "click_event") {
        return modern_click_event(event);
    }
    legacy_click_event(object_field(component, "clickEvent")?)
}

pub(super) fn read_hover_event(component: &Object, reader: &mut Reader) -> Option<HoverEvent> {
    if let Some(event) = object_field(component, "hover_event") {
        return modern_hover_event(event, reader);
    }
    legacy_hover_event(object_field(component, "hoverEvent")?, reader)
}

fn modern_click_event(event: &Object) -> Option<ClickEvent> {
    let string = |key: &str| string_field(event, key);
    Some(match action(event)? {
        "open_url" => ClickEvent::OpenUrl(string("url")?),
        "open_file" => ClickEvent::OpenFile(string("path")?),
        "run_command" => ClickEvent::RunCommand(string("command")?),
        "suggest_command" => ClickEvent::SuggestCommand(string("command")?),
        "change_page" => ClickEvent::ChangePage(page_number(event.get("page")?)?),
        "copy_to_clipboard" => ClickEvent::CopyToClipboard(string("value")?),
        "show_dialog" => ClickEvent::ShowDialog(JsonData(event.get("dialog")?.clone())),
        "custom" => ClickEvent::Custom {
            id: string("id")?,
            payload: event.get("payload").cloned().map(JsonData),
        },
        _ => return None,
    })
}

fn legacy_click_event(event: &Object) -> Option<ClickEvent> {
    let value = event.get("value")?;
    let text = || value.as_str().map(str::to_string);
    Some(match action(event)? {
        "open_url" => ClickEvent::OpenUrl(text()?),
        "open_file" => ClickEvent::OpenFile(text()?),
        "run_command" => ClickEvent::RunCommand(text()?),
        "suggest_command" => ClickEvent::SuggestCommand(text()?),
        "change_page" => ClickEvent::ChangePage(page_number(value)?),
        "copy_to_clipboard" => ClickEvent::CopyToClipboard(text()?),
        _ => return None,
    })
}

fn modern_hover_event(event: &Object, reader: &mut Reader) -> Option<HoverEvent> {
    Some(match action(event)? {
        "show_text" => HoverEvent::ShowText(reader.text(event.get("value")?)),
        "show_item" => HoverEvent::ShowItem(item_stack(event, event.get("components"))?),
        "show_entity" => HoverEvent::ShowEntity(EntityTooltip {
            entity_type: string_field(event, "id")?,
            uuid: parse_uuid(event.get("uuid")?)?,
            name: event.get("name").map(|name| reader.text(name)),
        }),
        _ => return None,
    })
}

fn legacy_hover_event(event: &Object, reader: &mut Reader) -> Option<HoverEvent> {
    let contents = event.get("contents").or_else(|| event.get("value"))?;
    Some(match action(event)? {
        "show_text" => HoverEvent::ShowText(reader.text(contents)),
        "show_item" => HoverEvent::ShowItem(match contents {
            Value::String(id) => ItemStack::new(id),
            Value::Object(item) => item_stack(item, None)?,
            _ => return None,
        }),
        "show_entity" => {
            let entity = contents.as_object()?;
            HoverEvent::ShowEntity(EntityTooltip {
                entity_type: string_field(entity, "type")?,
                uuid: parse_uuid(entity.get("id")?)?,
                name: entity.get("name").map(|name| reader.text(name)),
            })
        }
        _ => return None,
    })
}

fn item_stack(item: &Object, components: Option<&Value>) -> Option<ItemStack> {
    let count = match item.get("count").or_else(|| item.get("Count")) {
        None => 1,
        Some(count) => u32::try_from(count.as_u64()?).ok()?,
    };
    Some(ItemStack {
        id: string_field(item, "id")?,
        count,
        components: components.cloned().map(JsonData),
    })
}

fn page_number(value: &Value) -> Option<u32> {
    match value {
        Value::Number(number) => u32::try_from(number.as_u64()?).ok(),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

fn action(event: &Object) -> Option<&str> {
    event.get("action").and_then(Value::as_str)
}

fn object_field<'a>(object: &'a Object, key: &str) -> Option<&'a Object> {
    object.get(key).and_then(Value::as_object)
}

fn string_field(object: &Object, key: &str) -> Option<String> {
    object.get(key).and_then(Value::as_str).map(str::to_string)
}
