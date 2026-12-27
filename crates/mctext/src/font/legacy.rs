use std::collections::HashMap;
use std::sync::OnceLock;

use super::glyph::{Glyph, GlyphImage};
use super::image::RgbaImage;
use super::obfuscation::ObfuscationTable;
use super::unihex::{self, UnihexGlyph};
use crate::pack::{AssetError, Pack};

const ASCII_PAGE: &str = "\u{00c0}\u{00c1}\u{00c2}\u{00c8}\u{00ca}\u{00cb}\u{00cd}\u{00d3}\u{00d4}\u{00d5}\u{00da}\u{00df}\u{00e3}\u{00f5}\u{011f}\u{0130}\u{0131}\u{0152}\u{0153}\u{015e}\u{015f}\u{0174}\u{0175}\u{017e}\u{0207}\u{0000}\u{0000}\u{0000}\u{0000}\u{0000}\u{0000}\u{0000} !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~\u{0000}\u{00c7}\u{00fc}\u{00e9}\u{00e2}\u{00e4}\u{00e0}\u{00e5}\u{00e7}\u{00ea}\u{00eb}\u{00e8}\u{00ef}\u{00ee}\u{00ec}\u{00c4}\u{00c5}\u{00c9}\u{00e6}\u{00c6}\u{00f4}\u{00f6}\u{00f2}\u{00fb}\u{00f9}\u{00ff}\u{00d6}\u{00dc}\u{00f8}\u{00a3}\u{00d8}\u{00d7}\u{0192}\u{00e1}\u{00ed}\u{00f3}\u{00fa}\u{00f1}\u{00d1}\u{00aa}\u{00ba}\u{00bf}\u{00ae}\u{00ac}\u{00bd}\u{00bc}\u{00a1}\u{00ab}\u{00bb}\u{2591}\u{2592}\u{2593}\u{2502}\u{2524}\u{2561}\u{2562}\u{2556}\u{2555}\u{2563}\u{2551}\u{2557}\u{255d}\u{255c}\u{255b}\u{2510}\u{2514}\u{2534}\u{252c}\u{251c}\u{2500}\u{253c}\u{255e}\u{255f}\u{255a}\u{2554}\u{2569}\u{2566}\u{2560}\u{2550}\u{256c}\u{2567}\u{2568}\u{2564}\u{2565}\u{2559}\u{2558}\u{2552}\u{2553}\u{256b}\u{256a}\u{2518}\u{250c}\u{2588}\u{2584}\u{258c}\u{2590}\u{2580}\u{03b1}\u{03b2}\u{0393}\u{03c0}\u{03a3}\u{03c3}\u{03bc}\u{03c4}\u{03a6}\u{0398}\u{03a9}\u{03b4}\u{221e}\u{2205}\u{2208}\u{2229}\u{2261}\u{00b1}\u{2265}\u{2264}\u{2320}\u{2321}\u{00f7}\u{2248}\u{00b0}\u{2219}\u{00b7}\u{221a}\u{207f}\u{00b2}\u{25a0}\u{0000}";
const ASCII_PATH: &str = "assets/minecraft/textures/font/ascii.png";
const GLYPH_SIZES_PATH: &str = "assets/minecraft/font/glyph_sizes.bin";
const UNIFONT_PATH: &str = "assets/minecraft/font/unifont.zip";
const GRID: u32 = 16;
const UNIT_CELL: f32 = 8.0;
const SPACE_ADVANCE: f32 = 4.0;
const ASCII_PAGE_LEN: usize = (GRID * GRID) as usize;
const PAGE_COUNT: usize = 256;
const WIDE_GLYPH_LAST_COLUMN: u8 = 7;
const FULL_CELL_LAST_COLUMN: u8 = 15;
const UNICODE_SHADOW_OFFSET: f32 = 0.0;

pub(crate) struct LegacyFont {
    ascii: RgbaImage,
    ascii_advances: [f32; ASCII_PAGE_LEN],
    glyph_sizes: Vec<u8>,
    pages: Vec<UnicodePage>,
    unifont: Unifont,
    obfuscation: OnceLock<ObfuscationTable>,
}

struct Unifont {
    archive: Vec<u8>,
    glyphs: OnceLock<HashMap<char, UnihexGlyph>>,
}

struct UnicodePage {
    png: Option<Vec<u8>>,
    path: String,
    image: OnceLock<RgbaImage>,
}

#[derive(Clone, Copy)]
struct GlyphSpan {
    first: u8,
    last: u8,
}

impl LegacyFont {
    pub fn load(pack: &Pack) -> Result<Self, AssetError> {
        let ascii = RgbaImage::decode(pack.read(ASCII_PATH)?, ASCII_PATH)?;
        let ascii_advances = ascii_advances(&ascii);
        let glyph_sizes = pack.read(GLYPH_SIZES_PATH)?.to_vec();
        let pages = (0..PAGE_COUNT)
            .map(|page| UnicodePage::read(pack, page))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            ascii,
            ascii_advances,
            glyph_sizes,
            pages,
            unifont: Unifont {
                archive: pack.read(UNIFONT_PATH)?.to_vec(),
                glyphs: OnceLock::new(),
            },
            obfuscation: OnceLock::new(),
        })
    }

    pub fn obfuscation(&self) -> &ObfuscationTable {
        self.obfuscation.get_or_init(|| {
            ObfuscationTable::new(
                ASCII_PAGE
                    .chars()
                    .filter(|&character| character != '\0')
                    .map(|character| (character, self.glyph(character).measured_advance)),
            )
        })
    }

    pub fn is_obfuscatable(&self, character: char) -> bool {
        character != ' ' && ascii_cell(character).is_some()
    }

    pub fn glyph(&self, character: char) -> Glyph<'_> {
        if character == ' ' {
            return Glyph::space(SPACE_ADVANCE);
        }
        if let Some(cell) = ascii_cell(character) {
            return self.ascii_glyph(cell);
        }
        self.unicode_glyph(character)
            .or_else(|| self.unifont_glyph(character))
            .unwrap_or_else(|| Glyph::space(0.0))
    }

    fn ascii_glyph(&self, cell: usize) -> Glyph<'_> {
        let (cell_width, cell_height) = (self.ascii.width / GRID, self.ascii.height / GRID);
        let (column, row) = (cell as u32 % GRID, cell as u32 / GRID);
        let region = (
            column * cell_width,
            row * cell_height,
            cell_width,
            cell_height,
        );
        let scale = UNIT_CELL / cell_width as f32;
        let image = GlyphImage::from_sheet(&self.ascii, region, scale, 0.0);
        Glyph::drawn(self.ascii_advances[cell], image)
    }

    fn unicode_glyph(&self, character: char) -> Option<Glyph<'_>> {
        let codepoint = u32::from(character);
        let span = self.span(codepoint)?;
        let page = self.pages.get((codepoint >> 8) as usize)?.image()?;
        let cell = page.width / GRID;
        let index = codepoint & 0xff;
        let column_scale = cell as f32 / GRID as f32;
        let left = (f32::from(span.first) * column_scale) as u32;
        let right = ((f32::from(span.last) + 1.0) * column_scale) as u32;
        let region = (
            (index % GRID) * cell + left,
            (index / GRID) * cell,
            right - left,
            cell,
        );
        let image = GlyphImage::from_sheet(page, region, UNIT_CELL / cell as f32, 0.0);
        Some(Glyph {
            measured_advance: span.measured_advance(),
            shadow_offset: UNICODE_SHADOW_OFFSET,
            ..Glyph::drawn(span.drawn_advance(), image)
        })
    }

    fn unifont_glyph(&self, character: char) -> Option<Glyph<'_>> {
        let glyph = self.unifont.glyphs().get(&character)?;
        let span = GlyphSpan {
            first: u8::try_from(glyph.left()).ok()?,
            last: u8::try_from(glyph.right()).ok()?,
        };
        Some(Glyph {
            measured_advance: span.measured_advance(),
            shadow_offset: UNICODE_SHADOW_OFFSET,
            ..Glyph::drawn(span.drawn_advance(), GlyphImage::from_unihex(glyph))
        })
    }

    fn span(&self, codepoint: u32) -> Option<GlyphSpan> {
        let byte = *self.glyph_sizes.get(codepoint as usize)?;
        (byte != 0).then_some(GlyphSpan {
            first: byte >> 4,
            last: byte & 0x0f,
        })
    }
}

impl UnicodePage {
    fn read(pack: &Pack, page: usize) -> Result<Self, AssetError> {
        let path = format!("assets/minecraft/textures/font/unicode_page_{page:02x}.png");
        let png = match pack.read(&path) {
            Ok(bytes) => {
                RgbaImage::decode(bytes, &path)?;
                Some(bytes.to_vec())
            }
            Err(AssetError::MissingFile(_)) => None,
            Err(error) => return Err(error),
        };
        Ok(Self {
            png,
            path,
            image: OnceLock::new(),
        })
    }

    fn image(&self) -> Option<&RgbaImage> {
        let png = self.png.as_deref()?;
        Some(self.image.get_or_init(|| {
            RgbaImage::decode(png, &self.path).expect("page decoded when the font was loaded")
        }))
    }
}

impl Unifont {
    fn glyphs(&self) -> &HashMap<char, UnihexGlyph> {
        self.glyphs.get_or_init(|| {
            unihex::load(&self.archive, UNIFONT_PATH, &[]).expect("bundled unifont is valid")
        })
    }
}

impl GlyphSpan {
    fn drawn_advance(self) -> f32 {
        (f32::from(self.last) + 1.0 - f32::from(self.first)) / 2.0 + 1.0
    }

    fn measured_advance(self) -> f32 {
        let (first, last) = if self.last > WIDE_GLYPH_LAST_COLUMN {
            (0, FULL_CELL_LAST_COLUMN)
        } else {
            (self.first, self.last)
        };
        ((i32::from(last) + 1 - i32::from(first)) / 2 + 1) as f32
    }
}

fn ascii_cell(character: char) -> Option<usize> {
    if character == '\0' {
        return None;
    }
    ASCII_PAGE.chars().position(|cell| cell == character)
}

fn ascii_advances(ascii: &RgbaImage) -> [f32; ASCII_PAGE_LEN] {
    let (cell_width, cell_height) = (ascii.width / GRID, ascii.height / GRID);
    let scale = UNIT_CELL / cell_width as f32;
    std::array::from_fn(|cell| {
        let (x, y) = (
            (cell as u32 % GRID) * cell_width,
            (cell as u32 / GRID) * cell_height,
        );
        let drawn = ascii.drawn_width(x, y, cell_width, cell_height);
        ((0.5 + f64::from(drawn as f32 * scale)) as i32 + 1) as f32
    })
}
