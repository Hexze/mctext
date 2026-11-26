use super::atlas::SpriteFrame;
use super::image::RgbaImage;
use super::unihex::UnihexGlyph;

const MISSING_WIDTH: u32 = 5;
const MISSING_HEIGHT: u32 = 8;
const MISSING_ADVANCE: f32 = 6.0;
const DEFAULT_OFFSET: f32 = 1.0;
const MISSING_TEXTURE_SIZE: u32 = 16;
const MISSING_TEXTURE_MAGENTA: [u8; 4] = [0xF8, 0x00, 0xF8, 0xFF];
const MISSING_TEXTURE_BLACK: [u8; 4] = [0x00, 0x00, 0x00, 0xFF];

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
    Sprite(SpriteFrame<'a>),
    Missing,
    MissingTexture,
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

    pub(crate) fn from_sprite(frame: SpriteFrame<'a>) -> Self {
        Self {
            left: 0.0,
            top: 0.0,
            scale: 1.0,
            width: frame.width,
            height: frame.height,
            pixels: Pixels::Sprite(frame),
        }
    }

    /// The game's magenta and black checkerboard, shown for sprites no atlas has.
    pub(crate) fn missing_texture() -> Self {
        Self {
            left: 0.0,
            top: 0.0,
            scale: 1.0,
            width: MISSING_TEXTURE_SIZE,
            height: MISSING_TEXTURE_SIZE,
            pixels: Pixels::MissingTexture,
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
            Pixels::Sprite(frame) => return sprite_pixel(&frame, x, y),
            Pixels::MissingTexture => return missing_texture_pixel(x, y),
            Pixels::Unihex { glyph } => glyph.is_drawn(x, y),
            Pixels::Missing => is_missing_box_edge(x, y),
        };
        if drawn { WHITE } else { CLEAR }
    }
}

fn is_missing_box_edge(x: u32, y: u32) -> bool {
    x == 0 || y == 0 || x == MISSING_WIDTH - 1 || y == MISSING_HEIGHT - 1
}

fn sprite_pixel(frame: &SpriteFrame, x: u32, y: u32) -> [u8; 4] {
    let (left, top) = frame.current;
    let current = frame.image.pixel(left + x, top + y);
    let Some(((next_left, next_top), progress)) = frame.blend else {
        return current;
    };
    let next = frame.image.pixel(next_left + x, next_top + y);
    std::array::from_fn(|channel| {
        let (from, to) = (f32::from(current[channel]), f32::from(next[channel]));
        (from + (to - from) * progress).round() as u8
    })
}

fn missing_texture_pixel(x: u32, y: u32) -> [u8; 4] {
    let half = MISSING_TEXTURE_SIZE / 2;
    if (x < half) != (y < half) {
        MISSING_TEXTURE_MAGENTA
    } else {
        MISSING_TEXTURE_BLACK
    }
}
