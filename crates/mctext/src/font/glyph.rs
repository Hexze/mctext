use super::image::RgbaImage;
use super::unihex::UnihexGlyph;

const MISSING_WIDTH: u32 = 5;
const MISSING_HEIGHT: u32 = 8;
const MISSING_ADVANCE: f32 = 6.0;
const DEFAULT_OFFSET: f32 = 1.0;

/// How a character is laid out, in text units: one unit is one pixel of the game's 8-unit-tall
/// font at GUI scale 1.
#[derive(Clone, Copy)]
pub struct Glyph<'a> {
    /// How far the pen moves after drawing the character.
    pub advance: f32,
    /// The width the game reports when measuring text. Only 1.8.9 lets it differ from `advance`.
    pub measured_advance: f32,
    /// How far right bold text draws its second copy of the glyph.
    pub bold_offset: f32,
    /// How much further bold text moves the pen.
    pub bold_advance: f32,
    /// How far right and down the shadow is drawn.
    pub shadow_offset: f32,
    pub image: Option<GlyphImage<'a>>,
}

/// A glyph's pixels and where they sit relative to the pen, which is at the top of the line.
#[derive(Clone, Copy)]
pub struct GlyphImage<'a> {
    pub left: f32,
    pub top: f32,
    /// Text units per image pixel.
    pub scale: f32,
    pub width: u32,
    pub height: u32,
    pixels: Pixels<'a>,
}

#[derive(Clone, Copy)]
enum Pixels<'a> {
    Sheet {
        image: &'a RgbaImage,
        x: u32,
        y: u32,
    },
    Unihex {
        glyph: &'a UnihexGlyph,
    },
    Missing,
}

impl<'a> Glyph<'a> {
    pub(crate) fn space(advance: f32) -> Self {
        Self {
            advance,
            measured_advance: advance,
            bold_offset: DEFAULT_OFFSET,
            bold_advance: DEFAULT_OFFSET,
            shadow_offset: DEFAULT_OFFSET,
            image: None,
        }
    }

    pub(crate) fn drawn(advance: f32, image: GlyphImage<'a>) -> Self {
        Self {
            image: Some(image),
            ..Self::space(advance)
        }
    }

    /// Advance including the extra width bold adds.
    pub fn styled_advance(&self, bold: bool) -> f32 {
        self.advance + if bold { self.bold_advance } else { 0.0 }
    }

    /// Measured width including the extra width bold adds.
    pub fn styled_measured_advance(&self, bold: bool) -> f32 {
        self.measured_advance + if bold { self.bold_advance } else { 0.0 }
    }

    pub(crate) fn missing() -> Self {
        let image = GlyphImage {
            left: 0.0,
            top: 0.0,
            scale: 1.0,
            width: MISSING_WIDTH,
            height: MISSING_HEIGHT,
            pixels: Pixels::Missing,
        };
        Self::drawn(MISSING_ADVANCE, image)
    }
}

impl<'a> GlyphImage<'a> {
    pub(crate) fn from_sheet(
        image: &'a RgbaImage,
        (x, y, width, height): (u32, u32, u32, u32),
        scale: f32,
        top: f32,
    ) -> Self {
        Self {
            left: 0.0,
            top,
            scale,
            width,
            height,
            pixels: Pixels::Sheet { image, x, y },
        }
    }

    pub(crate) fn from_unihex(glyph: &'a UnihexGlyph) -> Self {
        Self {
            left: 0.0,
            top: 0.0,
            scale: UnihexGlyph::SCALE,
            width: glyph.width(),
            height: UnihexGlyph::HEIGHT,
            pixels: Pixels::Unihex { glyph },
        }
    }

    /// The RGBA color of the pixel at (`x`, `y`), counted from the image's top left. Text color
    /// multiplies it when drawn.
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        const CLEAR: [u8; 4] = [0; 4];
        const WHITE: [u8; 4] = [u8::MAX; 4];
        if x >= self.width || y >= self.height {
            return CLEAR;
        }
        let drawn = match self.pixels {
            Pixels::Sheet {
                image,
                x: left,
                y: top,
            } => return image.pixel(left + x, top + y),
            Pixels::Unihex { glyph } => glyph.is_drawn(x, y),
            Pixels::Missing => is_missing_box_edge(x, y),
        };
        if drawn { WHITE } else { CLEAR }
    }
}

fn is_missing_box_edge(x: u32, y: u32) -> bool {
    x == 0 || y == 0 || x == MISSING_WIDTH - 1 || y == MISSING_HEIGHT - 1
}
