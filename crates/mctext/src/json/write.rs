use serde::Serialize;
use serde_json::Value;

use crate::color::TextColor;
use crate::event::{ClickEvent, EntityTooltip, HoverEvent, ItemStack};
use crate::object::{PlayerHead, PlayerProfile, ProfileProperty, Sprite, TextObject};
use crate::text::{MCText, Span};

const DEFAULT_ITEM_COUNT: u32 = 1;

#[derive(Serialize)]
struct Component<'a> {
    #[serde(flatten)]
    content: Content<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    shadow_color: Option<i32>,
    #[serde(skip_serializing_if = "is_false")]
    bold: bool,
    #[serde(skip_serializing_if = "is_false")]
    italic: bool,
    #[serde(skip_serializing_if = "is_false")]
    underlined: bool,
    #[serde(skip_serializing_if = "is_false")]
    strikethrough: bool,
    #[serde(skip_serializing_if = "is_false")]
    obfuscated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    font: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    click_event: Option<ClickEventJson<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hover_event: Option<HoverEventJson<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    insertion: Option<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    extra: Vec<Component<'a>>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Content<'a> {
    Text {
        text: &'a str,
    },
    Sprite {
        object: &'static str,
        atlas: &'a str,
        sprite: &'a str,
    },
    PlayerHead {
        object: &'static str,
        player: ProfileJson<'a>,
        #[serde(skip_serializing_if = "is_true")]
        hat: bool,
    },
}

#[derive(Serialize)]
#[serde(untagged)]
enum ProfileJson<'a> {
    Name(&'a str),
    Full {
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<&'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        id: Option<[i32; 4]>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        properties: Vec<PropertyJson<'a>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        texture: Option<&'a str>,
    },
}

#[derive(Serialize)]
struct PropertyJson<'a> {
    name: &'a str,
    value: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    signature: Option<&'a str>,
}

#[derive(Serialize)]
#[serde(tag = "action", rename_all = "snake_case")]
enum ClickEventJson<'a> {
    OpenUrl {
        url: &'a str,
    },
    OpenFile {
        path: &'a str,
    },
    RunCommand {
        command: &'a str,
    },
    SuggestCommand {
        command: &'a str,
    },
    ChangePage {
        page: u32,
    },
    CopyToClipboard {
        value: &'a str,
    },
    ShowDialog {
        dialog: &'a Value,
    },
    Custom {
        id: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        payload: Option<&'a Value>,
    },
}

#[derive(Serialize)]
#[serde(tag = "action")]
enum HoverEventJson<'a> {
    #[serde(rename = "show_text")]
    Text { value: Box<Component<'a>> },
    #[serde(rename = "show_item")]
    Item {
        id: &'a str,
        #[serde(skip_serializing_if = "is_default_count")]
        count: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        components: Option<&'a Value>,
    },
    #[serde(rename = "show_entity")]
    Entity {
        id: &'a str,
        uuid: [i32; 4],
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<Box<Component<'a>>>,
    },
}

pub(crate) fn write(text: &MCText) -> String {
    to_json_string(&text_component(text))
}

pub(crate) fn write_click_event(event: &ClickEvent) -> String {
    to_json_string(&click_event(event))
}

pub(crate) fn write_hover_event(event: &HoverEvent) -> String {
    to_json_string(&hover_event(event))
}

pub(super) fn size_without_hover(span: &Span) -> usize {
    to_json_string(&component_without_hover(span)).len()
}

fn to_json_string(value: &impl Serialize) -> String {
    serde_json::to_string(value).expect("text components always serialize")
}

fn text_component(text: &MCText) -> Component<'_> {
    match text.spans() {
        [span] => span_component(span),
        spans => Component {
            extra: spans.iter().map(span_component).collect(),
            ..unstyled(Content::Text { text: "" })
        },
    }
}

fn span_component(span: &Span) -> Component<'_> {
    Component {
        hover_event: span.hover_event.as_deref().map(hover_event),
        ..component_without_hover(span)
    }
}

fn component_without_hover(span: &Span) -> Component<'_> {
    Component {
        color: span.color.map(color_name),
        shadow_color: span.shadow_color.map(|argb| argb as i32),
        bold: span.style.bold,
        italic: span.style.italic,
        underlined: span.style.underlined,
        strikethrough: span.style.strikethrough,
        obfuscated: span.style.obfuscated,
        font: span.font.as_deref(),
        click_event: span.click_event.as_ref().map(click_event),
        insertion: span.insertion.as_deref(),
        ..unstyled(content(span))
    }
}

fn unstyled(content: Content<'_>) -> Component<'_> {
    Component {
        content,
        color: None,
        shadow_color: None,
        bold: false,
        italic: false,
        underlined: false,
        strikethrough: false,
        obfuscated: false,
        font: None,
        click_event: None,
        hover_event: None,
        insertion: None,
        extra: Vec::new(),
    }
}

fn content(span: &Span) -> Content<'_> {
    match &span.object {
        None => Content::Text { text: &span.text },
        Some(TextObject::Sprite(Sprite { atlas, sprite })) => Content::Sprite {
            object: "atlas",
            atlas,
            sprite,
        },
        Some(TextObject::PlayerHead(PlayerHead { profile, hat })) => Content::PlayerHead {
            object: "player",
            player: profile_json(profile),
            hat: *hat,
        },
    }
}

fn profile_json(profile: &PlayerProfile) -> ProfileJson<'_> {
    let is_name_only =
        profile.id.is_none() && profile.properties.is_empty() && profile.texture.is_none();
    match (&profile.name, is_name_only) {
        (Some(name), true) => ProfileJson::Name(name),
        _ => ProfileJson::Full {
            name: profile.name.as_deref(),
            id: profile.id.map(|id| id.to_int_array()),
            properties: profile.properties.iter().map(property_json).collect(),
            texture: profile.texture.as_deref(),
        },
    }
}

fn property_json(property: &ProfileProperty) -> PropertyJson<'_> {
    PropertyJson {
        name: &property.name,
        value: &property.value,
        signature: property.signature.as_deref(),
    }
}

fn click_event(event: &ClickEvent) -> ClickEventJson<'_> {
    match event {
        ClickEvent::OpenUrl(url) => ClickEventJson::OpenUrl { url },
        ClickEvent::OpenFile(path) => ClickEventJson::OpenFile { path },
        ClickEvent::RunCommand(command) => ClickEventJson::RunCommand { command },
        ClickEvent::SuggestCommand(command) => ClickEventJson::SuggestCommand { command },
        ClickEvent::ChangePage(page) => ClickEventJson::ChangePage { page: *page },
        ClickEvent::CopyToClipboard(value) => ClickEventJson::CopyToClipboard { value },
        ClickEvent::ShowDialog(dialog) => ClickEventJson::ShowDialog { dialog: &dialog.0 },
        ClickEvent::Custom { id, payload } => ClickEventJson::Custom {
            id,
            payload: payload.as_ref().map(|payload| &payload.0),
        },
    }
}

fn hover_event(event: &HoverEvent) -> HoverEventJson<'_> {
    match event {
        HoverEvent::ShowText(text) => HoverEventJson::Text {
            value: Box::new(text_component(text)),
        },
        HoverEvent::ShowItem(ItemStack {
            id,
            count,
            components,
        }) => HoverEventJson::Item {
            id,
            count: *count,
            components: components.as_ref().map(|components| &components.0),
        },
        HoverEvent::ShowEntity(EntityTooltip {
            entity_type,
            uuid,
            name,
        }) => HoverEventJson::Entity {
            id: entity_type,
            uuid: uuid.to_int_array(),
            name: name.as_ref().map(|name| Box::new(text_component(name))),
        },
    }
}

fn color_name(color: TextColor) -> String {
    match color {
        TextColor::Named(named) => named.name().to_string(),
        TextColor::Rgb { .. } => color.to_hex(),
    }
}

fn is_false(flag: &bool) -> bool {
    !flag
}

fn is_true(flag: &bool) -> bool {
    *flag
}

fn is_default_count(count: &u32) -> bool {
    *count == DEFAULT_ITEM_COUNT
}
