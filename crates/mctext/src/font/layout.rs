use super::Font;
use super::glyph::Glyph;
use super::obfuscation::Random;
use crate::color::TextColor;
use crate::object::TextObject;
use crate::style::Style;
use crate::text::MCText;

pub const LINE_HEIGHT: f32 = 9.0;
pub const SPRITE_SIZE: f32 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct LayoutOptions {
    pub max_width: Option<f32>,
    pub align: TextAlign,
    pub color: TextColor,
    pub obfuscation_seed: u64,
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PlacedGlyph {
    pub character: char,
    pub font: Option<String>,
    pub object: Option<TextObject>,
    pub x: f32,
    pub y: f32,
    pub color: TextColor,
    pub shadow_color: Option<u32>,
    pub bold: bool,
    pub italic: bool,
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PlacedEffect {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub color: TextColor,
    pub shadow_color: Option<u32>,
    pub shadow_offset: f32,
}

#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct TextLayout {
    pub glyphs: Vec<PlacedGlyph>,
    pub effects: Vec<PlacedEffect>,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Copy)]
struct StyledChar<'a> {
    character: char,
    font: Option<&'a str>,
    color: TextColor,
    shadow_color: Option<u32>,
    style: Style,
    object: Option<&'a TextObject>,
}

struct LineBreak {
    end: usize,
    next: usize,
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

impl LayoutOptions {
    pub fn max_width(mut self, max_width: impl Into<Option<f32>>) -> Self {
        self.max_width = max_width.into();
        self
    }

    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    pub fn color(mut self, color: impl Into<TextColor>) -> Self {
        self.color = color.into();
        self
    }

    pub fn obfuscation_seed(mut self, seed: u64) -> Self {
        self.obfuscation_seed = seed;
        self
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
            .map(|(span, character)| {
                let font = span.font.as_deref();
                StyledChar {
                    character: if span.style.obfuscated && span.object.is_none() {
                        self.obfuscate(font, character, &mut random)
                    } else {
                        character
                    },
                    font,
                    color: span.color.unwrap_or(options.color),
                    shadow_color: span.shadow_color,
                    style: span.style,
                    object: span.object.as_ref(),
                }
            })
            .collect()
    }

    fn styled_glyph(&self, styled: &StyledChar) -> Glyph<'_> {
        match styled.object {
            Some(_) => Glyph::space(SPRITE_SIZE),
            None => self.glyph_in(styled.font, styled.character),
        }
    }

    fn advance(&self, styled: &StyledChar) -> f32 {
        self.styled_glyph(styled)
            .styled_measured_advance(styled.style.bold)
    }

    fn line_width(&self, line: &[StyledChar]) -> f32 {
        line.iter().map(|styled| self.advance(styled)).sum()
    }

    fn wrap<'a, 'text>(
        &self,
        mut line: &'a [StyledChar<'text>],
        max_width: Option<f32>,
    ) -> Vec<&'a [StyledChar<'text>]> {
        let Some(max_width) = max_width else {
            return vec![line];
        };
        let mut lines = Vec::new();
        while let Some(LineBreak { end, next }) = self.line_break(line, max_width) {
            lines.push(&line[..end]);
            line = &line[next..];
        }
        lines.push(line);
        lines
    }

    fn line_break(&self, line: &[StyledChar], max_width: f32) -> Option<LineBreak> {
        let mut width = 0.0;
        let mut last_space = None;
        let mut had_visible_width = false;
        for (index, styled) in line.iter().enumerate() {
            if styled.character == ' ' {
                last_space = Some(index);
            }
            let advance = self.advance(styled);
            width += advance;
            if had_visible_width && width > max_width {
                return Some(match last_space {
                    Some(space) => LineBreak {
                        end: space,
                        next: space + 1,
                    },
                    None => LineBreak {
                        end: index,
                        next: index,
                    },
                });
            }
            had_visible_width |= advance != 0.0;
        }
        None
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
                    shadow_color: styled.shadow_color,
                    shadow_offset,
                });
            }
            layout.glyphs.push(PlacedGlyph {
                character: styled.character,
                font: styled.font.map(str::to_string),
                object: styled.object.cloned(),
                x: pen,
                y,
                color: styled.color,
                shadow_color: styled.shadow_color,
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
