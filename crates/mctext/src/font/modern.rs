use std::collections::{HashMap, HashSet};
use std::sync::{Arc, OnceLock};

use serde_json::{Map, Value};

use super::glyph::{Glyph, GlyphImage};
use super::image::RgbaImage;
use super::obfuscation::ObfuscationTable;
use super::unihex::{self, SizeOverride, UnihexGlyph};
use super::{DEFAULT_FONT, FontOptions};
use crate::identifier;
use crate::pack::{AssetError, Pack, resource_path};

const DEFAULT_BITMAP_HEIGHT: u32 = 8;
const BASELINE: f32 = 7.0;
const MAX_REFERENCE_DEPTH: usize = 64;

pub(crate) struct ModernFonts {
    fonts: HashMap<String, ModernFont>,
}

pub(crate) struct ModernFont {
    providers: Vec<Arc<Provider>>,
    obfuscation: OnceLock<ObfuscationTable>,
}

enum Provider {
    Space(HashMap<char, f32>),
    Bitmap(BitmapProvider),
    Unihex(HashMap<char, UnihexGlyph>),
}

struct BitmapProvider {
    sheet: RgbaImage,
    cell_width: u32,
    cell_height: u32,
    scale: f32,
    top: f32,
    cells: HashMap<char, BitmapCell>,
}

struct BitmapCell {
    x: u32,
    y: u32,
    advance: f32,
}

struct Loader<'a> {
    pack: &'a Pack,
    options: FontOptions,
    resolved: HashMap<String, Vec<Arc<Provider>>>,
    resolving: HashSet<String>,
}

impl ModernFonts {
    pub fn load(pack: &Pack, options: FontOptions) -> Result<Self, AssetError> {
        let mut loader = Loader {
            pack,
            options,
            resolved: HashMap::new(),
            resolving: HashSet::new(),
        };
        let ids: Vec<String> = pack.paths().filter_map(font_id).collect();
        let mut fonts = HashMap::with_capacity(ids.len());
        for id in ids {
            let providers = loader.providers(&id)?;
            fonts.insert(id, ModernFont::new(providers));
        }
        Ok(Self { fonts })
    }

    pub fn get(&self, id: Option<&str>) -> Option<&ModernFont> {
        self.fonts
            .get(&identifier::qualify(id.unwrap_or(DEFAULT_FONT)))
    }
}

impl ModernFont {
    fn new(providers: Vec<Arc<Provider>>) -> Self {
        Self {
            providers,
            obfuscation: OnceLock::new(),
        }
    }

    pub fn glyph(&self, character: char) -> Glyph<'_> {
        self.providers
            .iter()
            .find_map(|provider| provider.glyph(character))
            .unwrap_or_else(Glyph::missing)
    }

    pub fn obfuscation(&self) -> &ObfuscationTable {
        self.obfuscation
            .get_or_init(|| ObfuscationTable::new(self.characters()))
    }

    fn characters(&self) -> impl Iterator<Item = (char, f32)> + '_ {
        let mut seen = HashSet::new();
        self.providers
            .iter()
            .flat_map(|provider| provider.characters())
            .filter(move |&character| seen.insert(character))
            .map(|character| (character, self.glyph(character).advance))
    }
}

impl Provider {
    fn characters(&self) -> Box<dyn Iterator<Item = char> + '_> {
        match self {
            Provider::Space(advances) => Box::new(advances.keys().copied()),
            Provider::Bitmap(bitmap) => Box::new(bitmap.cells.keys().copied()),
            Provider::Unihex(glyphs) => Box::new(glyphs.keys().copied()),
        }
    }

    fn glyph(&self, character: char) -> Option<Glyph<'_>> {
        match self {
            Provider::Space(advances) => advances.get(&character).map(|&a| Glyph::space(a)),
            Provider::Bitmap(bitmap) => bitmap.glyph(character),
            Provider::Unihex(glyphs) => glyphs.get(&character).map(unihex_glyph),
        }
    }
}

impl BitmapProvider {
    fn glyph(&self, character: char) -> Option<Glyph<'_>> {
        let cell = self.cells.get(&character)?;
        let region = (cell.x, cell.y, self.cell_width, self.cell_height);
        let image = GlyphImage::from_sheet(&self.sheet, region, self.scale, self.top);
        Some(Glyph::drawn(cell.advance, image))
    }
}

impl Loader<'_> {
    fn providers(&mut self, id: &str) -> Result<Vec<Arc<Provider>>, AssetError> {
        let id = identifier::qualify(id);
        if let Some(providers) = self.resolved.get(&id) {
            return Ok(providers.clone());
        }
        if !self.resolving.insert(id.clone()) {
            return Ok(Vec::new());
        }
        if self.resolving.len() > MAX_REFERENCE_DEPTH {
            return Err(invalid_definition(
                &id,
                "font references are nested too deeply",
            ));
        }
        let providers = self.load_definitions(&id)?;
        self.resolving.remove(&id);
        self.resolved.insert(id, providers.clone());
        Ok(providers)
    }

    fn load_definitions(&mut self, id: &str) -> Result<Vec<Arc<Provider>>, AssetError> {
        let path = resource_path(id, "font", ".json");
        self.pack.read(&path)?;
        let pack = self.pack;
        let mut providers: Vec<Arc<Provider>> = Vec::new();
        for definition in pack.versions(&path) {
            for provider in self.load_definition(definition, &path)? {
                if !providers.iter().any(|known| Arc::ptr_eq(known, &provider)) {
                    providers.push(provider);
                }
            }
        }
        Ok(providers)
    }

    fn load_definition(
        &mut self,
        definition: &[u8],
        path: &str,
    ) -> Result<Vec<Arc<Provider>>, AssetError> {
        let definition = parse_json(definition, path)?;
        let entries = definition
            .get("providers")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid_definition(path, "missing providers list"))?;
        let mut providers: Vec<Arc<Provider>> = Vec::new();
        for entry in entries {
            let entry = entry
                .as_object()
                .ok_or_else(|| invalid_definition(path, "provider is not an object"))?;
            if self.is_enabled(entry) {
                for provider in self.load_provider(entry, path)? {
                    if !providers.iter().any(|known| Arc::ptr_eq(known, &provider)) {
                        providers.push(provider);
                    }
                }
            }
        }
        Ok(providers)
    }

    fn is_enabled(&self, provider: &Map<String, Value>) -> bool {
        let Some(filter) = provider.get("filter").and_then(Value::as_object) else {
            return true;
        };
        let matches = |key: &str, enabled: bool| {
            filter
                .get(key)
                .and_then(Value::as_bool)
                .is_none_or(|v| v == enabled)
        };
        matches("uniform", self.options.uniform) && matches("jp", self.options.japanese_variants)
    }

    fn load_provider(
        &mut self,
        provider: &Map<String, Value>,
        path: &str,
    ) -> Result<Vec<Arc<Provider>>, AssetError> {
        let loaded = match string_field(provider, "type", path)? {
            "reference" => return self.providers(string_field(provider, "id", path)?),
            "space" => Provider::Space(load_space(provider, path)?),
            "bitmap" => Provider::Bitmap(load_bitmap(self.pack, provider, path)?),
            "unihex" => Provider::Unihex(load_unihex(self.pack, provider, path)?),
            other => return Err(AssetError::UnsupportedProvider(other.to_string())),
        };
        Ok(vec![Arc::new(loaded)])
    }
}

fn font_id(path: &str) -> Option<String> {
    let rest = path.strip_prefix("assets/")?;
    let (namespace, rest) = rest.split_once('/')?;
    let name = rest.strip_prefix("font/")?.strip_suffix(".json")?;
    Some(format!("{namespace}:{name}"))
}

fn unihex_glyph(glyph: &UnihexGlyph) -> Glyph<'_> {
    Glyph {
        bold_offset: UnihexGlyph::OFFSET,
        bold_advance: UnihexGlyph::OFFSET,
        shadow_offset: UnihexGlyph::OFFSET,
        ..Glyph::drawn(glyph.advance(), GlyphImage::from_unihex(glyph))
    }
}

fn load_space(provider: &Map<String, Value>, path: &str) -> Result<HashMap<char, f32>, AssetError> {
    let advances = provider
        .get("advances")
        .and_then(Value::as_object)
        .ok_or_else(|| invalid_definition(path, "space provider without advances"))?;
    advances
        .iter()
        .map(|(key, value)| {
            let character = single_char(key).ok_or_else(|| {
                invalid_definition(path, "space advance key is not one character")
            })?;
            let advance = value
                .as_f64()
                .ok_or_else(|| invalid_definition(path, "space advance is not a number"))?;
            Ok((character, advance as f32))
        })
        .collect()
}

fn load_bitmap(
    pack: &Pack,
    provider: &Map<String, Value>,
    path: &str,
) -> Result<BitmapProvider, AssetError> {
    let file = resource_path(string_field(provider, "file", path)?, "textures", "");
    let sheet = RgbaImage::decode(pack.read(&file)?, &file)?;
    let rows = char_rows(provider, path)?;
    let height = int_field(provider, "height", path)?.unwrap_or(DEFAULT_BITMAP_HEIGHT as i64);
    let ascent = int_field(provider, "ascent", path)?
        .ok_or_else(|| invalid_definition(path, "bitmap provider without ascent"))?;

    let columns = rows[0].len() as u32;
    let cell_width = sheet.width / columns;
    let cell_height = sheet.height / rows.len() as u32;
    if cell_width == 0 || cell_height == 0 {
        return Err(invalid_definition(
            path,
            "bitmap is smaller than its chars grid",
        ));
    }
    let scale = height as f32 / cell_height as f32;

    let mut cells = HashMap::new();
    for (row, characters) in (0u32..).zip(&rows) {
        for (column, &character) in (0u32..).zip(characters) {
            if character == '\0' {
                continue;
            }
            let (x, y) = (column * cell_width, row * cell_height);
            let drawn = sheet.drawn_width(x, y, cell_width, cell_height);
            let advance = ((0.5 + f64::from(drawn as f32 * scale)) as i32).saturating_add(1);
            cells.insert(
                character,
                BitmapCell {
                    x,
                    y,
                    advance: advance as f32,
                },
            );
        }
    }

    Ok(BitmapProvider {
        sheet,
        cell_width,
        cell_height,
        scale,
        top: BASELINE - ascent as f32,
        cells,
    })
}

fn char_rows(provider: &Map<String, Value>, path: &str) -> Result<Vec<Vec<char>>, AssetError> {
    let rows: Vec<Vec<char>> = provider
        .get("chars")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid_definition(path, "bitmap provider without chars"))?
        .iter()
        .map(|row| row.as_str().map(|r| r.chars().collect()))
        .collect::<Option<_>>()
        .ok_or_else(|| invalid_definition(path, "bitmap chars row is not a string"))?;
    let columns = rows.first().map_or(0, Vec::len);
    if columns == 0 || rows.iter().any(|row| row.len() != columns) {
        return Err(invalid_definition(
            path,
            "bitmap chars rows must be non-empty and equal length",
        ));
    }
    Ok(rows)
}

fn load_unihex(
    pack: &Pack,
    provider: &Map<String, Value>,
    path: &str,
) -> Result<HashMap<char, UnihexGlyph>, AssetError> {
    let hex_id = string_field(provider, "hex_file", path)?;
    let (namespace, file) = identifier::split(hex_id);
    let hex_path = format!("assets/{namespace}/{file}");
    let overrides = size_overrides(provider, path)?;
    unihex::load(pack.read(&hex_path)?, &hex_path, &overrides)
}

fn size_overrides(
    provider: &Map<String, Value>,
    path: &str,
) -> Result<Vec<SizeOverride>, AssetError> {
    let Some(entries) = provider.get("size_overrides").and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    entries
        .iter()
        .map(|entry| {
            let entry = entry
                .as_object()
                .ok_or_else(|| invalid_definition(path, "size override is not an object"))?;
            let bound = |key| {
                single_char(string_field(entry, key, path)?).ok_or_else(|| {
                    invalid_definition(path, "size override bound is not one character")
                })
            };
            let column = |key| {
                int_field(entry, key, path)?
                    .and_then(|v| u32::try_from(v).ok())
                    .ok_or_else(|| invalid_definition(path, "size override column is not a number"))
            };
            let (left, right) = (column("left")?, column("right")?);
            if left > right || right >= unihex::ROW_BITS {
                return Err(invalid_definition(
                    path,
                    "size override columns are out of range",
                ));
            }
            Ok(SizeOverride {
                range: bound("from")?..=bound("to")?,
                left,
                right,
            })
        })
        .collect()
}

fn parse_json(bytes: &[u8], path: &str) -> Result<Map<String, Value>, AssetError> {
    match serde_json::from_slice(bytes) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(_) => Err(invalid_definition(path, "font definition is not an object")),
        Err(error) => Err(invalid_definition(path, &error.to_string())),
    }
}

fn string_field<'a>(
    object: &'a Map<String, Value>,
    key: &str,
    path: &str,
) -> Result<&'a str, AssetError> {
    object
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| invalid_definition(path, &format!("missing string field {key:?}")))
}

fn int_field(
    object: &Map<String, Value>,
    key: &str,
    path: &str,
) -> Result<Option<i64>, AssetError> {
    match object.get(key) {
        None => Ok(None),
        Some(value) => value
            .as_i64()
            .map(Some)
            .ok_or_else(|| invalid_definition(path, &format!("field {key:?} is not an integer"))),
    }
}

fn single_char(text: &str) -> Option<char> {
    let mut characters = text.chars();
    let character = characters.next()?;
    characters.next().is_none().then_some(character)
}

fn invalid_definition(path: &str, message: &str) -> AssetError {
    AssetError::InvalidDefinition {
        path: path.to_string(),
        message: message.to_string(),
    }
}
