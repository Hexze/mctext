use std::fmt;
use std::ops::Range;

use super::Font;
use super::glyph::GlyphImage;
use super::layout::{LayoutOptions, PlacedGlyph, SPRITE_SIZE, TextAlign, TextLayout};
use super::skins::Skins;
use crate::color::TextColor;
use crate::object::TextObject;
use crate::text::MCText;

const RGBA: usize = 4;
const OPAQUE: u8 = u8::MAX;
const ITALIC_SHEAR_AT_TOP: f32 = 1.0;
const ITALIC_SHEAR_PER_UNIT: f32 = 0.25;
const AREA_SAMPLES_PER_AXIS: u32 = 4;
const OBJECT_TOP: f32 = -1.0;
const OBJECT_SHADOW_OFFSET: f32 = 1.0;
const PIXEL_CENTER: f32 = 0.5;
const MAX_IMAGE_PIXELS: f64 = (1u64 << 26) as f64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Sampling {
    #[default]
    Nearest,
    Area,
}

#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct DrawOptions<'a> {
    pub scale: f32,
    pub shadow: bool,
    pub sampling: Sampling,
    pub tick: u32,
    pub skins: Option<&'a Skins>,
}

#[derive(Clone, Default)]
#[non_exhaustive]
pub struct RenderOptions<'a> {
    pub layout: LayoutOptions,
    pub draw: DrawOptions<'a>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum RenderError {
    InvalidScale(f32),
    ImageTooLarge { width: f32, height: f32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

pub struct Canvas<'a> {
    pixels: &'a mut [u8],
    width: u32,
    height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

struct Quad<'a> {
    left: f32,
    top: f32,
    width: f32,
    height: f32,
    shear_top: f32,
    shear_bottom: f32,
    color: [u8; RGBA],
    image: Option<GlyphImage<'a>>,
}

#[derive(Clone, Copy)]
struct Origin {
    x: f32,
    y: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pass {
    Shadow { enabled: bool },
    Main,
}

impl Default for DrawOptions<'_> {
    fn default() -> Self {
        Self {
            scale: 1.0,
            shadow: true,
            sampling: Sampling::Nearest,
            tick: 0,
            skins: None,
        }
    }
}

impl<'a> DrawOptions<'a> {
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    pub fn shadow(mut self, shadow: bool) -> Self {
        self.shadow = shadow;
        self
    }

    pub fn sampling(mut self, sampling: Sampling) -> Self {
        self.sampling = sampling;
        self
    }

    pub fn tick(mut self, tick: u32) -> Self {
        self.tick = tick;
        self
    }

    pub fn skins(mut self, skins: impl Into<Option<&'a Skins>>) -> Self {
        self.skins = skins.into();
        self
    }
}

impl<'a> RenderOptions<'a> {
    pub fn scale(mut self, scale: f32) -> Self {
        self.draw.scale = scale;
        self
    }

    pub fn shadow(mut self, shadow: bool) -> Self {
        self.draw.shadow = shadow;
        self
    }

    pub fn max_width(mut self, max_width: impl Into<Option<f32>>) -> Self {
        self.layout.max_width = max_width.into();
        self
    }

    pub fn align(mut self, align: TextAlign) -> Self {
        self.layout.align = align;
        self
    }

    pub fn color(mut self, color: impl Into<TextColor>) -> Self {
        self.layout.color = color.into();
        self
    }

    pub fn sampling(mut self, sampling: Sampling) -> Self {
        self.draw.sampling = sampling;
        self
    }

    pub fn seed(mut self, seed: u64) -> Self {
        self.layout.seed = seed;
        self
    }

    pub fn tick(mut self, tick: u32) -> Self {
        self.draw.tick = tick;
        self
    }

    pub fn skins(mut self, skins: impl Into<Option<&'a Skins>>) -> Self {
        self.draw.skins = skins.into();
        self
    }
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RenderError::InvalidScale(scale) => {
                write!(f, "scale must be a positive number, not {scale}")
            }
            RenderError::ImageTooLarge { width, height } => {
                write!(f, "a {width}x{height} image is too large to render")
            }
        }
    }
}

impl std::error::Error for RenderError {}

impl<'a> Canvas<'a> {
    pub fn new(pixels: &'a mut [u8], width: u32, height: u32) -> Self {
        assert_eq!(
            pixels.len() as u128,
            u128::from(width) * u128::from(height) * RGBA as u128,
            "canvas buffer must hold width * height RGBA pixels"
        );
        Self {
            pixels,
            width,
            height,
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    fn blend(&mut self, x: u32, y: u32, color: [u8; 3], alpha: f32) {
        let index = (y as usize * self.width as usize + x as usize) * RGBA;
        let pixel = &mut self.pixels[index..index + RGBA];
        if alpha >= 1.0 {
            pixel.copy_from_slice(&[color[0], color[1], color[2], OPAQUE]);
            return;
        }
        let destination_alpha = f32::from(pixel[3]) / 255.0;
        let out_alpha = alpha + destination_alpha * (1.0 - alpha);
        if out_alpha <= 0.0 {
            return;
        }
        for channel in 0..3 {
            let source = f32::from(color[channel]) * alpha;
            let destination = f32::from(pixel[channel]) * destination_alpha * (1.0 - alpha);
            pixel[channel] = ((source + destination) / out_alpha).round() as u8;
        }
        pixel[3] = (out_alpha * 255.0).round() as u8;
    }
}

impl Font {
    pub fn render(&self, text: &MCText, options: &RenderOptions) -> Result<TextImage, RenderError> {
        let layout = self.layout(text, &options.layout);
        let options = &options.draw;
        if !(options.scale.is_finite() && options.scale > 0.0) {
            return Err(RenderError::InvalidScale(options.scale));
        }
        let line_box = Bounds {
            left: 0.0,
            top: 0.0,
            right: layout.width,
            bottom: layout.height,
        };
        let area = self
            .bounds(&layout, options.shadow)
            .map_or(line_box, |drawn| drawn.union(line_box));
        let width = ((area.right - area.left) * options.scale).ceil();
        let height = ((area.bottom - area.top) * options.scale).ceil();
        let fits = f64::from(width) * f64::from(height) <= MAX_IMAGE_PIXELS
            && f64::from(width.max(height)) <= MAX_IMAGE_PIXELS;
        if !fits {
            return Err(RenderError::ImageTooLarge { width, height });
        }
        let (width, height) = (width as u32, height as u32);
        let mut pixels = vec![0; width as usize * height as usize * RGBA];
        let mut canvas = Canvas::new(&mut pixels, width, height);
        let (x, y) = (-area.left * options.scale, -area.top * options.scale);
        self.draw(&layout, &mut canvas, x, y, options);
        Ok(TextImage {
            width,
            height,
            pixels,
        })
    }

    pub fn draw(
        &self,
        layout: &TextLayout,
        canvas: &mut Canvas,
        x: f32,
        y: f32,
        options: &DrawOptions,
    ) {
        let origin = Origin { x, y };
        for quad in self.quads(layout, options.shadow, options.tick, options.skins) {
            draw_quad(canvas, &quad, origin, options);
        }
    }

    pub fn bounds(&self, layout: &TextLayout, shadow: bool) -> Option<Bounds> {
        self.quads(layout, shadow, 0, None)
            .iter()
            .map(Quad::bounds)
            .reduce(Bounds::union)
    }

    pub fn animation_period(&self, text: &MCText) -> u32 {
        text.spans()
            .iter()
            .filter_map(|span| span.object.as_ref()?.sprite())
            .map(|sprite| u64::from(self.sprite_period(sprite)))
            .fold(1, least_common_multiple)
            .min(u64::from(u32::MAX)) as u32
    }

    fn quads<'a>(
        &'a self,
        layout: &TextLayout,
        shadow: bool,
        tick: u32,
        skins: Option<&'a Skins>,
    ) -> Vec<Quad<'a>> {
        let mut quads = Vec::new();
        for pass in [Pass::Shadow { enabled: shadow }, Pass::Main] {
            for effect in &layout.effects {
                let Some(color) = pass.color(effect.color, effect.shadow_color) else {
                    continue;
                };
                let offset = pass.offset(effect.shadow_offset);
                quads.push(Quad {
                    left: effect.left + offset,
                    top: effect.top + offset,
                    width: effect.right - effect.left,
                    height: effect.bottom - effect.top,
                    shear_top: 0.0,
                    shear_bottom: 0.0,
                    color,
                    image: None,
                });
            }
            for placed in &layout.glyphs {
                let Some(color) = pass.color(placed.color, placed.shadow_color) else {
                    continue;
                };
                match &placed.object {
                    Some(object) => {
                        for image in self.object_images(object, tick, skins) {
                            quads.push(object_quad(placed, pass, color, image));
                        }
                    }
                    None => self.push_glyph_quads(placed, pass, color, &mut quads),
                }
            }
        }
        quads
    }

    fn object_images<'a>(
        &'a self,
        object: &TextObject,
        tick: u32,
        skins: Option<&'a Skins>,
    ) -> Vec<GlyphImage<'a>> {
        match object {
            TextObject::Sprite(sprite) => vec![self.sprite_image(sprite, tick)],
            TextObject::PlayerHead(head) => {
                let Some(regions) = self.player_textures.head(&head.profile, skins) else {
                    return vec![GlyphImage::missing_texture()];
                };
                let region = |area| GlyphImage::from_sheet(regions.skin, area, 1.0, 0.0);
                let mut images = vec![region(regions.face)];
                if head.hat {
                    images.push(region(regions.hat));
                }
                images
            }
        }
    }

    fn push_glyph_quads<'a>(
        &'a self,
        placed: &PlacedGlyph,
        pass: Pass,
        color: [u8; RGBA],
        quads: &mut Vec<Quad<'a>>,
    ) {
        let glyph = self.glyph_in(placed.font.as_deref(), placed.character);
        let Some(image) = glyph.image else {
            return;
        };
        let height = image.height as f32 * image.scale;
        let (shear_top, shear_bottom) = if placed.italic {
            (italic_shear(image.top), italic_shear(image.top + height))
        } else {
            (0.0, 0.0)
        };
        let thickening = if placed.bold {
            self.rules().bold_thickening
        } else {
            0.0
        };
        let offset = pass.offset(glyph.shadow_offset);
        let base = Quad {
            left: placed.x + image.left - thickening + offset,
            top: placed.y + image.top - thickening + offset,
            width: image.width as f32 * image.scale + 2.0 * thickening,
            height: height + 2.0 * thickening,
            shear_top,
            shear_bottom,
            color,
            image: Some(image),
        };
        if placed.bold {
            quads.push(Quad {
                left: base.left + glyph.bold_offset,
                ..base
            });
        }
        quads.push(base);
    }
}

impl Bounds {
    pub fn union(self, other: Bounds) -> Bounds {
        Bounds {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }
}

impl Pass {
    fn offset(self, shadow_offset: f32) -> f32 {
        match self {
            Pass::Shadow { .. } => shadow_offset,
            Pass::Main => 0.0,
        }
    }

    fn color(self, color: TextColor, shadow_color: Option<u32>) -> Option<[u8; RGBA]> {
        let opaque = |(r, g, b): (u8, u8, u8)| [r, g, b, OPAQUE];
        match (self, shadow_color) {
            (Pass::Main, _) => Some(opaque(color.rgb())),
            (Pass::Shadow { .. }, Some(argb)) => {
                let [alpha, r, g, b] = argb.to_be_bytes();
                (alpha > 0).then_some([r, g, b, alpha])
            }
            (Pass::Shadow { enabled }, None) => enabled.then(|| opaque(color.shadow_rgb())),
        }
    }
}

impl Quad<'_> {
    fn bounds(&self) -> Bounds {
        Bounds {
            left: self.left + self.shear_top.min(self.shear_bottom),
            top: self.top,
            right: self.left + self.width + self.shear_top.max(self.shear_bottom),
            bottom: self.top + self.height,
        }
    }

    fn sample(&self, x: f32, y: f32) -> Option<[u8; 4]> {
        let down = (y - self.top) / self.height;
        if !(0.0..1.0).contains(&down) {
            return None;
        }
        let across = (x - self.left - self.shear_at(down)) / self.width;
        (0.0..1.0)
            .contains(&across)
            .then(|| self.texel(across, down))
    }

    fn shear_at(&self, down: f32) -> f32 {
        self.shear_top + down * (self.shear_bottom - self.shear_top)
    }

    fn texel(&self, across: f32, down: f32) -> [u8; 4] {
        let texel = match &self.image {
            Some(image) => image.pixel(
                (across * image.width as f32) as u32,
                (down * image.height as f32) as u32,
            ),
            None => [OPAQUE; 4],
        };
        let tint = |channel: u8, texel: u8| (u16::from(channel) * u16::from(texel) / 255) as u8;
        std::array::from_fn(|channel| tint(self.color[channel], texel[channel]))
    }
}

fn object_quad<'a>(
    placed: &PlacedGlyph,
    pass: Pass,
    color: [u8; RGBA],
    image: GlyphImage<'a>,
) -> Quad<'a> {
    let offset = pass.offset(OBJECT_SHADOW_OFFSET);
    Quad {
        left: placed.x + offset,
        top: placed.y + OBJECT_TOP + offset,
        width: SPRITE_SIZE,
        height: SPRITE_SIZE,
        shear_top: 0.0,
        shear_bottom: 0.0,
        color,
        image: Some(image),
    }
}

fn italic_shear(y: f32) -> f32 {
    ITALIC_SHEAR_AT_TOP - ITALIC_SHEAR_PER_UNIT * y
}

fn draw_quad(canvas: &mut Canvas, quad: &Quad, origin: Origin, options: &DrawOptions) {
    let bounds = quad.bounds();
    let to_pixels = |start: f32, units: f32| start + units * options.scale;
    let columns = pixel_range(
        to_pixels(origin.x, bounds.left),
        to_pixels(origin.x, bounds.right),
        canvas.width,
    );
    let rows = pixel_range(
        to_pixels(origin.y, bounds.top),
        to_pixels(origin.y, bounds.bottom),
        canvas.height,
    );
    match options.sampling {
        Sampling::Nearest => draw_nearest(canvas, quad, origin, options.scale, columns, rows),
        Sampling::Area => draw_area(canvas, quad, origin, options.scale, columns, rows),
    }
}

fn draw_nearest(
    canvas: &mut Canvas,
    quad: &Quad,
    origin: Origin,
    scale: f32,
    columns: Range<u32>,
    rows: Range<u32>,
) {
    let units_per_pixel = 1.0 / scale;
    let (inverse_width, inverse_height) = (1.0 / quad.width, 1.0 / quad.height);
    for py in rows {
        let y = (py as f32 + PIXEL_CENTER - origin.y) * units_per_pixel;
        let down = (y - quad.top) * inverse_height;
        if !(0.0..1.0).contains(&down) {
            continue;
        }
        let row_left = quad.left + quad.shear_at(down);
        for px in columns.clone() {
            let x = (px as f32 + PIXEL_CENTER - origin.x) * units_per_pixel;
            let across = (x - row_left) * inverse_width;
            if !(0.0..1.0).contains(&across) {
                continue;
            }
            let [r, g, b, a] = quad.texel(across, down);
            if a != 0 {
                canvas.blend(px, py, [r, g, b], f32::from(a) / 255.0);
            }
        }
    }
}

fn draw_area(
    canvas: &mut Canvas,
    quad: &Quad,
    origin: Origin,
    scale: f32,
    columns: Range<u32>,
    rows: Range<u32>,
) {
    let samples = area_sample_offsets();
    let to_units = |pixel: u32, offset: f32, origin: f32| (pixel as f32 + offset - origin) / scale;
    for py in rows {
        for px in columns.clone() {
            let covered = samples.iter().filter_map(|&(sx, sy)| {
                quad.sample(to_units(px, sx, origin.x), to_units(py, sy, origin.y))
            });
            if let Some((color, alpha)) = average(covered, samples.len()) {
                canvas.blend(px, py, color, alpha);
            }
        }
    }
}

fn pixel_range(start: f32, end: f32, limit: u32) -> Range<u32> {
    let clamp = |value: f32| value.clamp(0.0, limit as f32) as u32;
    clamp(start.floor())..clamp(end.ceil())
}

fn area_sample_offsets() -> Vec<(f32, f32)> {
    let offset = |index: u32| (index as f32 + PIXEL_CENTER) / AREA_SAMPLES_PER_AXIS as f32;
    (0..AREA_SAMPLES_PER_AXIS)
        .flat_map(|row| (0..AREA_SAMPLES_PER_AXIS).map(move |column| (offset(column), offset(row))))
        .collect()
}

fn average(samples: impl Iterator<Item = [u8; 4]>, total: usize) -> Option<([u8; 3], f32)> {
    let mut premultiplied = [0.0f32; 3];
    let mut alpha_sum = 0.0;
    for [r, g, b, a] in samples {
        let alpha = f32::from(a);
        for (sum, channel) in premultiplied.iter_mut().zip([r, g, b]) {
            *sum += f32::from(channel) * alpha;
        }
        alpha_sum += alpha;
    }
    if alpha_sum == 0.0 {
        return None;
    }
    let color = premultiplied.map(|sum| (sum / alpha_sum).round() as u8);
    Some((color, alpha_sum / (255.0 * total as f32)))
}

fn least_common_multiple(a: u64, b: u64) -> u64 {
    let greatest_common_divisor = |mut a: u64, mut b: u64| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    (a / greatest_common_divisor(a, b)).saturating_mul(b)
}
