use std::fmt;
use std::ops::{Add, AddAssign};

use crate::color::{NamedColor, TextColor};
use crate::style::{RESET_CODE, Style, is_reset_code};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub const FORMAT_SIGN: char = '\u{00A7}';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegacyError {
    RgbColor(TextColor),
}

impl fmt::Display for LegacyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LegacyError::RgbColor(color) => {
                write!(f, "{} has no legacy formatting code", color.to_hex())
            }
        }
    }
}

impl std::error::Error for LegacyError {}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Span {
    pub text: String,
    pub color: Option<TextColor>,
    pub style: Style,
}

impl Span {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            color: None,
            style: Style::default(),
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

pub struct SpanBuilder {
    mctext: MCText,
    text: String,
    color: Option<TextColor>,
    style: Style,
}

impl SpanBuilder {
    pub fn color(mut self, color: impl Into<TextColor>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn bold(mut self) -> Self {
        self.style.bold = true;
        self
    }

    pub fn italic(mut self) -> Self {
        self.style.italic = true;
        self
    }

    pub fn underlined(mut self) -> Self {
        self.style.underlined = true;
        self
    }

    pub fn strikethrough(mut self) -> Self {
        self.style.strikethrough = true;
        self
    }

    pub fn obfuscated(mut self) -> Self {
        self.style.obfuscated = true;
        self
    }

    pub fn then(mut self, text: impl Into<String>) -> SpanBuilder {
        self.mctext.spans.push(Span {
            text: self.text,
            color: self.color,
            style: self.style,
        });
        SpanBuilder {
            mctext: self.mctext,
            text: text.into(),
            color: None,
            style: Style::default(),
        }
    }

    pub fn build(mut self) -> MCText {
        self.mctext.spans.push(Span {
            text: self.text,
            color: self.color,
            style: self.style,
        });
        self.mctext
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
                    text: std::mem::take(&mut current_text),
                    color: current_color,
                    style: current_style,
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
                text: current_text,
                color: current_color,
                style: current_style,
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
            text: text.into(),
            color: None,
            style: Style::default(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.spans.is_empty() || self.spans.iter().all(|s| s.is_empty())
    }

    pub fn append(&mut self, other: MCText) {
        self.spans.extend(other.spans);
    }

    pub fn concat(mut self, other: MCText) -> Self {
        self.spans.extend(other.spans);
        self
    }

    pub fn plain_text(&self) -> String {
        self.spans.iter().map(|s| s.text.as_str()).collect()
    }

    pub fn to_legacy(&self) -> Result<String, LegacyError> {
        let mut result = String::new();
        let mut active_color: Option<NamedColor> = None;
        let mut active_style = Style::default();

        for span in self.spans.iter().filter(|span| !span.is_empty()) {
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

pub fn count_visible_chars(text: &str) -> usize {
    let mut count = 0;
    let mut chars = text.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == FORMAT_SIGN {
            chars.next();
        } else {
            count += 1;
        }
    }

    count
}

impl<'a> IntoIterator for &'a MCText {
    type Item = &'a Span;
    type IntoIter = std::slice::Iter<'a, Span>;

    fn into_iter(self) -> Self::IntoIter {
        self.spans.iter()
    }
}

impl Add for MCText {
    type Output = MCText;

    fn add(self, other: MCText) -> MCText {
        self.concat(other)
    }
}

impl AddAssign for MCText {
    fn add_assign(&mut self, other: MCText) {
        self.append(other);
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
    fn test_concat() {
        let a = MCText::new().span("Hello ").color(NamedColor::Red).build();
        let b = MCText::new().span("World").color(NamedColor::Blue).build();

        assert_eq!((a + b).plain_text(), "Hello World");
    }
}
