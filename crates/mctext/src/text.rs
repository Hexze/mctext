use std::fmt;
use std::ops::{Add, AddAssign};
use std::str::Chars;
use std::sync::Arc;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::color::{NamedColor, TextColor};
use crate::event::{ClickEvent, HoverEvent};
use crate::json::{self, ParseError};
use crate::object::{OBJECT_PLACEHOLDER, PlayerHead, Sprite, TextObject};
use crate::style::{RESET_CODE, Style, is_reset_code};

pub const FORMAT_SIGN: char = '\u{00A7}';

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LegacyError {
    RgbColor(TextColor),
    Object(Box<TextObject>),
}

impl fmt::Display for LegacyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LegacyError::RgbColor(color) => {
                write!(f, "{} has no legacy formatting code", color.to_hex())
            }
            LegacyError::Object(_) => write!(f, "inline objects cannot be written as legacy text"),
        }
    }
}

impl std::error::Error for LegacyError {}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
#[non_exhaustive]
pub struct Span {
    pub text: String,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub color: Option<TextColor>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub shadow_color: Option<u32>,
    pub style: Style,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub font: Option<String>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub click_event: Option<ClickEvent>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub hover_event: Option<Arc<HoverEvent>>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub insertion: Option<String>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub object: Option<TextObject>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Formatting {
    pub color: Option<TextColor>,
    pub style: Style,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct MCText {
    spans: Vec<Span>,
}

#[derive(Debug, Clone)]
pub struct SpanBuilder {
    mctext: MCText,
    span: Span,
}

pub(crate) struct LegacySpans<'a> {
    characters: Chars<'a>,
    template: &'a Span,
    current: Formatting,
}

impl Span {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    pub fn from_object(object: impl Into<TextObject>) -> Self {
        Self {
            object: Some(object.into()),
            ..Self::new(OBJECT_PLACEHOLDER)
        }
    }

    pub fn with_color(mut self, color: impl Into<TextColor>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn with_style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn formatting(&self) -> Formatting {
        Formatting {
            color: self.color,
            style: self.style,
        }
    }

    pub(crate) fn with_text(&self, text: impl Into<String>) -> Span {
        Span {
            text: text.into(),
            object: None,
            ..self.clone()
        }
    }
}

impl Formatting {
    pub fn after(self, text: &str) -> Formatting {
        let mut current = self;
        let mut chars = text.chars();
        while let Some(character) = chars.next() {
            if character == FORMAT_SIGN
                && let Some(code) = chars.next()
            {
                current = current.apply_code(code, self);
            }
        }
        current
    }

    fn apply_code(self, code: char, base: Formatting) -> Formatting {
        if is_reset_code(code) {
            base
        } else if let Some(named) = NamedColor::from_code(code) {
            Formatting {
                color: Some(TextColor::Named(named)),
                style: Style::default(),
            }
        } else if let Some(style) = Style::from_code(code) {
            Formatting {
                style: self.style.merge(&style),
                ..self
            }
        } else {
            self
        }
    }
}

impl MCText {
    pub fn new() -> Self {
        Self { spans: Vec::new() }
    }

    pub fn parse(text: &str) -> Self {
        Self::parse_with(text, Formatting::default())
    }

    pub fn parse_with(text: &str, base: Formatting) -> Self {
        let template = Span {
            color: base.color,
            style: base.style,
            ..Span::default()
        };
        Self {
            spans: parse_legacy(text, &template).collect(),
        }
    }

    pub fn spans(&self) -> &[Span] {
        &self.spans
    }

    pub fn into_spans(self) -> Vec<Span> {
        self.spans
    }

    pub(crate) fn push(&mut self, span: Span) {
        self.spans.push(span);
    }

    pub fn span(self, text: impl Into<String>) -> SpanBuilder {
        SpanBuilder {
            mctext: self,
            span: Span::new(text),
        }
    }

    pub fn sprite(self, sprite: Sprite) -> SpanBuilder {
        SpanBuilder {
            mctext: self,
            span: Span::from_object(sprite),
        }
    }

    pub fn player_head(self, head: PlayerHead) -> SpanBuilder {
        SpanBuilder {
            mctext: self,
            span: Span::from_object(head),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.spans.is_empty() || self.spans.iter().all(|s| s.is_empty())
    }

    pub fn parse_json(json: &str) -> Result<Self, ParseError> {
        json::parse(json)
    }

    pub fn to_json(&self) -> String {
        json::write(self)
    }

    pub fn plain_text(&self) -> String {
        self.spans.iter().map(|s| s.text.as_str()).collect()
    }

    pub fn to_legacy(&self) -> Result<String, LegacyError> {
        let mut result = String::new();
        let mut active_color: Option<NamedColor> = None;
        let mut active_style = Style::default();

        for span in self.spans.iter().filter(|span| !span.is_empty()) {
            if let Some(object) = &span.object {
                return Err(LegacyError::Object(Box::new(object.clone())));
            }
            let color = span.color.map(legacy_color).transpose()?;
            let loses_formatting = active_style.merge(&span.style) != span.style;

            if color != active_color || loses_formatting {
                push_code(&mut result, color.map_or(RESET_CODE, NamedColor::code));
                active_color = color;
                active_style = Style::default();
            }

            for code in span.style.codes() {
                if !active_style.contains(code) {
                    push_code(&mut result, code);
                }
            }
            active_style = span.style;
            result.push_str(&span.text);
        }

        Ok(result)
    }
}

impl SpanBuilder {
    pub fn color(mut self, color: impl Into<TextColor>) -> Self {
        self.span.color = Some(color.into());
        self
    }

    pub fn bold(mut self) -> Self {
        self.span.style.bold = true;
        self
    }

    pub fn italic(mut self) -> Self {
        self.span.style.italic = true;
        self
    }

    pub fn underlined(mut self) -> Self {
        self.span.style.underlined = true;
        self
    }

    pub fn strikethrough(mut self) -> Self {
        self.span.style.strikethrough = true;
        self
    }

    pub fn obfuscated(mut self) -> Self {
        self.span.style.obfuscated = true;
        self
    }

    pub fn shadow_color(mut self, argb: u32) -> Self {
        self.span.shadow_color = Some(argb);
        self
    }

    pub fn font(mut self, id: impl Into<String>) -> Self {
        self.span.font = Some(id.into());
        self
    }

    pub fn click_event(mut self, event: ClickEvent) -> Self {
        self.span.click_event = Some(event);
        self
    }

    pub fn hover_event(mut self, event: HoverEvent) -> Self {
        self.span.hover_event = Some(Arc::new(event));
        self
    }

    pub fn insertion(mut self, text: impl Into<String>) -> Self {
        self.span.insertion = Some(text.into());
        self
    }

    pub fn then(self, text: impl Into<String>) -> SpanBuilder {
        self.then_span(Span::new(text))
    }

    pub fn then_sprite(self, sprite: Sprite) -> SpanBuilder {
        self.then_span(Span::from_object(sprite))
    }

    pub fn then_player_head(self, head: PlayerHead) -> SpanBuilder {
        self.then_span(Span::from_object(head))
    }

    pub fn build(mut self) -> MCText {
        self.mctext.spans.push(self.span);
        self.mctext
    }

    fn then_span(mut self, next: Span) -> SpanBuilder {
        self.mctext.spans.push(self.span);
        SpanBuilder {
            mctext: self.mctext,
            span: next,
        }
    }
}

impl Iterator for LegacySpans<'_> {
    type Item = Span;

    fn next(&mut self) -> Option<Span> {
        let mut text = String::new();
        while let Some(character) = self.characters.next() {
            if character != FORMAT_SIGN {
                text.push(character);
                continue;
            }
            let Some(code) = self.characters.next() else {
                break;
            };
            let formatting = self.current;
            self.current = formatting.apply_code(code, self.template.formatting());
            if !text.is_empty() {
                return Some(formatted_span(self.template, formatting, text));
            }
        }
        (!text.is_empty()).then(|| formatted_span(self.template, self.current, text))
    }
}

impl<'a> IntoIterator for &'a MCText {
    type Item = &'a Span;
    type IntoIter = std::slice::Iter<'a, Span>;

    fn into_iter(self) -> Self::IntoIter {
        self.spans.iter()
    }
}

impl FromIterator<Span> for MCText {
    fn from_iter<I: IntoIterator<Item = Span>>(spans: I) -> Self {
        Self {
            spans: spans.into_iter().collect(),
        }
    }
}

impl From<Vec<Span>> for MCText {
    fn from(spans: Vec<Span>) -> Self {
        Self { spans }
    }
}

impl Add for MCText {
    type Output = MCText;

    fn add(mut self, other: MCText) -> MCText {
        self += other;
        self
    }
}

impl AddAssign for MCText {
    fn add_assign(&mut self, other: MCText) {
        self.spans.extend(other.spans);
    }
}

impl IntoIterator for MCText {
    type Item = Span;
    type IntoIter = std::vec::IntoIter<Span>;

    fn into_iter(self) -> Self::IntoIter {
        self.spans.into_iter()
    }
}

pub fn strip_codes(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        if ch == FORMAT_SIGN {
            chars.next();
        } else {
            result.push(ch);
        }
    }
    result
}

pub(crate) fn parse_legacy<'a>(text: &'a str, template: &'a Span) -> LegacySpans<'a> {
    LegacySpans {
        characters: text.chars(),
        template,
        current: template.formatting(),
    }
}

fn formatted_span(template: &Span, formatting: Formatting, text: String) -> Span {
    Span {
        color: formatting.color,
        style: formatting.style,
        ..template.with_text(text)
    }
}

fn legacy_color(color: TextColor) -> Result<NamedColor, LegacyError> {
    match color {
        TextColor::Named(named) => Ok(named),
        TextColor::Rgb { .. } => Err(LegacyError::RgbColor(color)),
    }
}

fn push_code(result: &mut String, code: char) {
    result.push(FORMAT_SIGN);
    result.push(code);
}
