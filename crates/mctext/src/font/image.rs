use png::{ColorType, Decoder, Transformations};

use crate::pack::AssetError;

const RGBA: usize = 4;

pub(crate) struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pixels: Vec<u8>,
    has_alpha: bool,
}

impl RgbaImage {
    /// Width and height from the PNG header, without decoding pixels.
    pub fn dimensions(bytes: &[u8], path: &str) -> Result<(u32, u32), AssetError> {
        let info = Decoder::new(bytes)
            .read_info()
            .map_err(|e| AssetError::InvalidImage {
                path: path.to_string(),
                message: e.to_string(),
            })?;
        let header = info.info();
        Ok((header.width, header.height))
    }

    pub fn decode(bytes: &[u8], path: &str) -> Result<Self, AssetError> {
        let invalid = |message: String| AssetError::InvalidImage {
            path: path.to_string(),
            message,
        };
        let mut decoder = Decoder::new(bytes);
        decoder.set_transformations(Transformations::EXPAND | Transformations::STRIP_16);
        let mut reader = decoder.read_info().map_err(|e| invalid(e.to_string()))?;
        let mut buffer = vec![0; reader.output_buffer_size()];
        let frame = reader
            .next_frame(&mut buffer)
            .map_err(|e| invalid(e.to_string()))?;
        buffer.truncate(frame.buffer_size());

        let (pixels, has_alpha) = match frame.color_type {
            ColorType::Rgba => (buffer, true),
            ColorType::Rgb => (expand(&buffer, 3, |p| [p[0], p[1], p[2], u8::MAX]), false),
            ColorType::GrayscaleAlpha => (expand(&buffer, 2, |p| [p[0], p[0], p[0], p[1]]), true),
            ColorType::Grayscale => (expand(&buffer, 1, |p| [p[0], p[0], p[0], u8::MAX]), false),
            ColorType::Indexed => return Err(invalid("unexpanded palette".to_string())),
        };
        Ok(Self {
            width: frame.width,
            height: frame.height,
            pixels,
            has_alpha,
        })
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let start = (y as usize * self.width as usize + x as usize) * RGBA;
        let mut pixel = [0; RGBA];
        pixel.copy_from_slice(&self.pixels[start..start + RGBA]);
        pixel
    }

    pub fn alpha(&self, x: u32, y: u32) -> u8 {
        self.pixel(x, y)[3]
    }

    pub fn set_alpha(&mut self, x: u32, y: u32, alpha: u8) {
        let index = (y as usize * self.width as usize + x as usize) * RGBA + 3;
        self.pixels[index] = alpha;
    }

    /// Whether the pixel counts as drawn when the game measures glyph widths: its alpha, or its
    /// luminance for images without an alpha channel.
    pub fn is_drawn(&self, x: u32, y: u32) -> bool {
        let [luminance, _, _, alpha] = self.pixel(x, y);
        if self.has_alpha {
            alpha != 0
        } else {
            luminance != 0
        }
    }

    /// One past the rightmost drawn column of the `width` × `height` cell at (`x`, `y`), or 0
    /// when the cell is empty.
    pub fn drawn_width(&self, x: u32, y: u32, width: u32, height: u32) -> u32 {
        (0..width)
            .rev()
            .find(|&column| (0..height).any(|row| self.is_drawn(x + column, y + row)))
            .map_or(0, |column| column + 1)
    }
}

fn expand(buffer: &[u8], channels: usize, to_rgba: impl Fn(&[u8]) -> [u8; 4]) -> Vec<u8> {
    buffer.chunks_exact(channels).flat_map(to_rgba).collect()
}
