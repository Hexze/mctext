use std::fmt;
use std::ops::{Add, AddAssign};

use crate::color::{NamedColor, TextColor};
use crate::json::{self, ParseError};
use crate::object::{OBJECT_PLACEHOLDER, PlayerHead, Sprite, TextObject};
use crate::style::{RESET_CODE, Style, is_reset_code};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub const FORMAT_SIGN: char = '\u{00A7}';

#[derive(Debug, Clone, PartialEq, Eq)]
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

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Span {
    /// The span's text; [`OBJECT_PLACEHOLDER`] for an inline object.
    pub text: String,
    pub color: Option<TextColor>,
    pub style: Style,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub object: Option<TextObject>,
}

impl Span {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            color: None,
            style: Style::default(),
            object: None,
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
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct MCText {
    spans: Vec<Span>,
}

/// Builds text one span at a time; styling methods apply to the span being built.
pub struct SpanBuilder {
    mctext: MCText,
    span: Span,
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

impl MCText {
    pub fn new() -> Self {
        Self { spans: Vec::new() }
    }

    pub fn parse(text: &str) -> Self {
        Self::parse_with_base(text, None, Style::default())
    }

    pub(crate) fn parse_with_base(
        text: &str,
        base_color: Option<TextColor>,
        base_style: Style,
    ) -> Self {
        let mut spans = Vec::new();
        let mut current_text = String::new();
        let mut current_color = base_color;
        let mut current_style = base_style;
        let mut chars = text.chars().peekable();

        while let Some(ch) = chars.next() {
            let code = match chars.peek() {
                Some(&code) if ch == FORMAT_SIGN => code,
                _ => {
                    current_text.push(ch);
                    continue;
                }
            };
            chars.next();

            if !current_text.is_empty() {
                spans.push(Span {
                    color: current_color,
                    style: current_style,
                    ..Span::new(std::mem::take(&mut current_text))
                });
            }

            if is_reset_code(code) {
                current_color = base_color;
                current_style = base_style;
            } else if let Some(named) = NamedColor::from_code(code) {
                current_color = Some(TextColor::Named(named));
                current_style = Style::default();
            } else if let Some(style) = Style::from_code(code) {
                current_style = current_style.merge(&style);
            }
        }

        if !current_text.is_empty() {
            spans.push(Span {
                color: current_color,
                style: current_style,
                ..Span::new(current_text)
            });
        }

        Self { spans }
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

    /// Parses a JSON text component, as chat, signs and books store text.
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

pub fn strip_codes(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == FORMAT_SIGN {
            chars.next();
        } else {
            result.push(ch);
        }
    }

    result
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let text = MCText::parse("§6Hello §bWorld");
        assert_eq!(text.spans().len(), 2);
        assert_eq!(text.plain_text(), "Hello World");
    }

    #[test]
    fn test_builder() {
        let text = MCText::new()
            .span("Hello ")
            .color(NamedColor::Red)
            .then("World")
            .color(NamedColor::Blue)
            .build();

        assert_eq!(text.spans().len(), 2);
        assert_eq!(text.plain_text(), "Hello World");
    }

    #[test]
    fn test_from_spans() {
        let spans = vec![
            Span::new("Hello ").with_color(NamedColor::Red),
            Span::new("World"),
        ];
        let collected: MCText = spans.clone().into_iter().collect();
        assert_eq!(collected, MCText::from(spans));
        assert_eq!(collected.plain_text(), "Hello World");
    }

    #[test]
    fn test_add() {
        let a = MCText::new().span("Hello ").color(NamedColor::Red).build();
        let b = MCText::new().span("World").color(NamedColor::Blue).build();

        assert_eq!((a + b).plain_text(), "Hello World");
    }
}
