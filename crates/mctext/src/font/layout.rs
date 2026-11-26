use super::Font;
use super::glyph::Glyph;
use super::obfuscation::Random;
use crate::color::TextColor;
use crate::object::TextObject;
use crate::style::Style;
use crate::text::MCText;

/// Height of one line of text, in text units.
pub const LINE_HEIGHT: f32 = 9.0;
/// Width and height of an inline object, in text units.
pub const SPRITE_SIZE: f32 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone)]
pub struct LayoutOptions {
    /// Wrap lines wider than this, in text units.
    pub max_width: Option<f32>,
    /// Alignment of each line within the widest one.
    pub align: TextAlign,
    /// Color of spans that set none.
    pub color: TextColor,
    /// Picks the characters obfuscated text turns into; change it to animate.
    pub obfuscation_seed: u64,
}

/// A character or inline object placed at `x`, with `y` at the top of its line.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedGlyph {
    pub character: char,
    pub object: Option<TextObject>,
    pub x: f32,
    pub y: f32,
    pub color: TextColor,
    pub bold: bool,
    pub italic: bool,
}

/// An underline or strikethrough segment.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedEffect {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub color: TextColor,
    pub shadow_offset: f32,
}

/// Text placed in text units, with the origin at the top left of the first line.
#[derive(Debug, Clone, Default)]
pub struct TextLayout {
    pub glyphs: Vec<PlacedGlyph>,
    pub effects: Vec<PlacedEffect>,
    /// Width of the widest line, as the game measures it.
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Copy)]
struct StyledChar<'a> {
    character: char,
    color: TextColor,
    style: Style,
    object: Option<&'a TextObject>,
}

impl Default for LayoutOptions {
    fn default() -> Self {
        Self {
            max_width: None,
            align: TextAlign::Left,
            color: TextColor::default(),
            obfuscation_seed: 0,
        }
    }
}

impl Font {
    pub fn layout(&self, text: &MCText, options: &LayoutOptions) -> TextLayout {
        let characters = self.styled_chars(text, options);
        let lines: Vec<&[StyledChar]> = characters
            .split(|c| c.character == '\n')
            .flat_map(|line| self.wrap(line, options.max_width))
            .collect();
        let widths: Vec<f32> = lines.iter().map(|line| self.line_width(line)).collect();
        let width = widths.iter().copied().fold(0.0, f32::max);

        let mut layout = TextLayout {
            width,
            height: lines.len() as f32 * LINE_HEIGHT,
            ..TextLayout::default()
        };
        for ((index, line), line_width) in lines.iter().enumerate().zip(widths) {
            let x = align_offset(options.align, width, line_width);
            self.place_line(line, x, index as f32 * LINE_HEIGHT, &mut layout);
        }
        layout
    }

    /// Width and height of `text` in text units, as the game measures it.
    pub fn measure(&self, text: &MCText) -> (f32, f32) {
        let layout = self.layout(text, &LayoutOptions::default());
        (layout.width, layout.height)
    }

    fn styled_chars<'a>(&self, text: &'a MCText, options: &LayoutOptions) -> Vec<StyledChar<'a>> {
        let mut random = Random::new(options.obfuscation_seed);
        text.spans()
            .iter()
            .flat_map(|span| span.text.chars().map(move |character| (span, character)))
            .filter(|&(_, character)| character == '\n' || !character.is_control())
            .map(|(span, character)| StyledChar {
                character: if span.style.obfuscated && span.object.is_none() {
                    self.obfuscate(character, &mut random)
                } else {
                    character
                },
                color: span.color.unwrap_or(options.color),
                style: span.style,
                object: span.object.as_ref(),
            })
            .collect()
    }

    /// The glyph laid out for `styled`; an inline object takes a fixed square drawn at render
    /// time.
    fn styled_glyph(&self, styled: &StyledChar) -> Glyph<'_> {
        match styled.object {
            Some(_) => Glyph::space(SPRITE_SIZE),
            None => self.glyph(styled.character),
        }
    }

    fn advance(&self, styled: &StyledChar) -> f32 {
        self.styled_glyph(styled)
            .styled_measured_advance(styled.style.bold)
    }

    fn line_width(&self, line: &[StyledChar]) -> f32 {
        line.iter().map(|styled| self.advance(styled)).sum()
    }

    /// Splits `line` at its last space before `max_width`, or mid-word when a word alone is
    /// too wide. The space a line breaks at is dropped.
    fn wrap<'a, 'text>(
        &self,
        mut line: &'a [StyledChar<'text>],
        max_width: Option<f32>,
    ) -> Vec<&'a [StyledChar<'text>]> {
        let Some(max_width) = max_width else {
            return vec![line];
        };
        let mut lines = Vec::new();
        while let Some(end) = self.overflow_index(line, max_width) {
            let space = line[..=end].iter().rposition(|c| c.character == ' ');
            let (taken, rest_start) = match space {
                Some(space) if space > 0 => (space, space + 1),
                _ => (end.max(1), end.max(1)),
            };
            lines.push(&line[..taken]);
            line = &line[rest_start..];
        }
        lines.push(line);
        lines
    }

    fn overflow_index(&self, line: &[StyledChar], max_width: f32) -> Option<usize> {
        let mut width = 0.0;
        line.iter().position(|styled| {
            width += self.advance(styled);
            width > max_width
        })
    }

    fn place_line(&self, line: &[StyledChar], x: f32, y: f32, layout: &mut TextLayout) {
        let rules = self.rules();
        let mut pen = x;
        for styled in line {
            let glyph = self.styled_glyph(styled);
            let advance = glyph.styled_advance(styled.style.bold);
            let shadow_offset = rules.effect_shadow_offset.unwrap_or(glyph.shadow_offset);
            let effect_lines = [
                (styled.style.strikethrough, &rules.strikethrough),
                (styled.style.underlined, &rules.underline),
            ];
            for (_, line) in effect_lines.into_iter().filter(|(enabled, _)| *enabled) {
                layout.effects.push(PlacedEffect {
                    left: pen - line.lead,
                    top: y + line.top,
                    right: pen + advance,
                    bottom: y + line.bottom,
                    color: styled.color,
                    shadow_offset,
                });
            }
            layout.glyphs.push(PlacedGlyph {
                character: styled.character,
                object: styled.object.cloned(),
                x: pen,
                y,
                color: styled.color,
                bold: styled.style.bold,
                italic: styled.style.italic,
            });
            pen += advance;
        }
    }
}

fn align_offset(align: TextAlign, width: f32, line_width: f32) -> f32 {
    match align {
        TextAlign::Left => 0.0,
        TextAlign::Center => ((width - line_width) / 2.0).floor(),
        TextAlign::Right => width - line_width,
    }
}
