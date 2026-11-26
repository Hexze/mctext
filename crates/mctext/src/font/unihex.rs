use std::collections::HashMap;
use std::ops::RangeInclusive;

use crate::pack::{AssetError, read_zip};

const ROW_BITS: u32 = 32;
const HEX_DIGITS_PER_COLUMN: usize = 4;
const VALID_DIGIT_COUNTS: [usize; 4] = [32, 64, 96, 128];

/// A GNU Unifont glyph: sixteen rows left-aligned in the high bits of each `u32`, and the
/// columns it spans when laid out.
pub(crate) struct UnihexGlyph {
    rows: [u32; Self::HEIGHT as usize],
    left: u32,
    right: u32,
}

pub(crate) struct SizeOverride {
    pub range: RangeInclusive<char>,
    pub left: u32,
    pub right: u32,
}

impl UnihexGlyph {
    pub const HEIGHT: u32 = 16;
    pub const SCALE: f32 = 0.5;
    pub const OFFSET: f32 = 0.5;

    pub fn width(&self) -> u32 {
        self.right + 1 - self.left
    }

    pub fn advance(&self) -> f32 {
        (self.width() / 2 + 1) as f32
    }

    pub fn is_drawn(&self, x: u32, y: u32) -> bool {
        let column = self.left + x;
        column < ROW_BITS && self.rows[y as usize] & (1 << (ROW_BITS - 1 - column)) != 0
    }
}

/// Every glyph in the `.hex` files at the root of a unifont zip.
pub(crate) fn load(
    archive: &[u8],
    path: &str,
    overrides: &[SizeOverride],
) -> Result<HashMap<char, UnihexGlyph>, AssetError> {
    let mut glyphs = HashMap::new();
    for (name, contents) in read_zip(archive)? {
        if name.contains('/') || !name.ends_with(".hex") {
            continue;
        }
        let hex_path = format!("{path}/{name}");
        let text = std::str::from_utf8(&contents).map_err(|_| AssetError::InvalidHex {
            path: hex_path.clone(),
            line: 0,
        })?;
        for (index, line) in text.lines().enumerate().filter(|(_, l)| !l.is_empty()) {
            let invalid = || AssetError::InvalidHex {
                path: hex_path.clone(),
                line: index + 1,
            };
            let (character, glyph) = parse_line(line, overrides).ok_or_else(invalid)?;
            glyphs.insert(character, glyph);
        }
    }
    Ok(glyphs)
}

fn parse_line(line: &str, overrides: &[SizeOverride]) -> Option<(char, UnihexGlyph)> {
    let (codepoint, data) = line.split_once(':')?;
    let character = char::from_u32(u32::from_str_radix(codepoint, 16).ok()?)?;
    if !VALID_DIGIT_COUNTS.contains(&data.len()) || !data.is_ascii() {
        return None;
    }
    let bit_width = (data.len() / HEX_DIGITS_PER_COLUMN) as u32;
    let digits_per_row = data.len() / UnihexGlyph::HEIGHT as usize;

    let mut rows = [0; UnihexGlyph::HEIGHT as usize];
    for (row, digits) in rows.iter_mut().zip(data.as_bytes().chunks(digits_per_row)) {
        let bits = u32::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok()?;
        *row = bits << (ROW_BITS - bit_width);
    }

    let (left, right) = overrides
        .iter()
        .find(|o| o.range.contains(&character))
        .map_or_else(|| drawn_columns(&rows, bit_width), |o| (o.left, o.right));
    Some((character, UnihexGlyph { rows, left, right }))
}

/// The leftmost and rightmost columns with any pixel, or the full width plus one for an empty
/// glyph, as the game measures it.
fn drawn_columns(rows: &[u32], bit_width: u32) -> (u32, u32) {
    let mask = rows.iter().fold(0, |mask, row| mask | row);
    if mask == 0 {
        return (0, bit_width);
    }
    (mask.leading_zeros(), ROW_BITS - 1 - mask.trailing_zeros())
}
