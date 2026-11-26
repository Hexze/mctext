mod atlas;
mod glyph;
mod image;
mod layout;
#[cfg(feature = "legacy")]
mod legacy;
mod modern;
mod obfuscation;
mod render;
mod skins;
mod unihex;

use std::sync::OnceLock;

pub use glyph::{Glyph, GlyphImage};
pub use layout::{LINE_HEIGHT, LayoutOptions, PlacedEffect, PlacedGlyph, TextAlign, TextLayout};
pub use render::{Bounds, Canvas, RenderOptions, Sampling, TextImage};
pub use skins::Skins;

use atlas::SpriteAtlases;
#[cfg(feature = "legacy")]
use legacy::LegacyFont;
use modern::ModernFont;
use obfuscation::{ObfuscationTable, Random};
use skins::PlayerTextures;

use crate::object::Sprite;
use crate::pack::{AssetError, Pack};

pub const DEFAULT_FONT: &str = "minecraft:default";
pub const UNIFORM_FONT: &str = "minecraft:uniform";
pub const ALT_FONT: &str = "minecraft:alt";
pub const ILLAGER_ALT_FONT: &str = "minecraft:illageralt";

#[cfg(feature = "modern")]
const MODERN_PACK: &[u8] = include_bytes!("../../assets/modern.zip");
#[cfg(feature = "legacy")]
const LEGACY_PACK: &[u8] = include_bytes!("../../assets/legacy.zip");
#[cfg(feature = "sprites")]
const SPRITES_PACK: &[u8] = include_bytes!("../../assets/sprites.zip");

const MODERN_RULES: DrawRules = DrawRules {
    bold_thickening: 0.1,
    strikethrough: EffectLine {
        top: 3.5,
        bottom: 4.5,
        lead: 1.0,
    },
    underline: EffectLine {
        top: 8.0,
        bottom: 9.0,
        lead: 1.0,
    },
    effect_shadow_offset: None,
};

#[cfg(feature = "legacy")]
const LEGACY_RULES: DrawRules = DrawRules {
    bold_thickening: 0.0,
    strikethrough: EffectLine {
        top: 3.0,
        bottom: 4.0,
        lead: 0.0,
    },
    underline: EffectLine {
        top: 8.0,
        bottom: 9.0,
        lead: 1.0,
    },
    effect_shadow_offset: Some(1.0),
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FontOptions {
    pub uniform: bool,
    pub japanese_variants: bool,
}

pub struct Font {
    source: FontSource,
    sprites: SpriteAtlases,
    player_textures: PlayerTextures,
    obfuscation: OnceLock<ObfuscationTable>,
}

pub(crate) struct DrawRules {
    pub bold_thickening: f32,
    pub strikethrough: EffectLine,
    pub underline: EffectLine,
    pub effect_shadow_offset: Option<f32>,
}

pub(crate) struct EffectLine {
    pub top: f32,
    pub bottom: f32,
    pub lead: f32,
}

enum FontSource {
    Modern(ModernFont),
    #[cfg(feature = "legacy")]
    Legacy(Box<LegacyFont>),
}

impl Font {
    #[cfg(feature = "modern")]
    pub fn modern() -> Result<Self, AssetError> {
        Self::modern_with(DEFAULT_FONT, FontOptions::default())
    }

    #[cfg(feature = "modern")]
    pub fn modern_with(id: &str, options: FontOptions) -> Result<Self, AssetError> {
        let pack = Pack::from_zip(MODERN_PACK)?;
        #[cfg(feature = "sprites")]
        let pack = pack.with_layer(Pack::from_zip(SPRITES_PACK)?);
        Self::from_pack(&pack, id, options)
    }

    #[cfg(feature = "legacy")]
    pub fn legacy() -> Result<Self, AssetError> {
        let font = LegacyFont::load(&Pack::from_zip(LEGACY_PACK)?)?;
        Ok(Self::with_source(
            FontSource::Legacy(Box::new(font)),
            SpriteAtlases::default(),
            PlayerTextures::default(),
        ))
    }

    pub fn from_pack(pack: &Pack, id: &str, options: FontOptions) -> Result<Self, AssetError> {
        let font = ModernFont::load(pack, id, options)?;
        Ok(Self::with_source(
            FontSource::Modern(font),
            SpriteAtlases::load(pack)?,
            PlayerTextures::load(pack)?,
        ))
    }

    fn with_source(
        source: FontSource,
        sprites: SpriteAtlases,
        player_textures: PlayerTextures,
    ) -> Self {
        Self {
            source,
            sprites,
            player_textures,
            obfuscation: OnceLock::new(),
        }
    }

    pub fn sprites(&self) -> impl Iterator<Item = &Sprite> {
        self.sprites.sprites()
    }

    pub fn sprite_image(&self, sprite: &Sprite, tick: u32) -> GlyphImage<'_> {
        self.sprites
            .frame(sprite, tick)
            .map_or_else(GlyphImage::missing_texture, GlyphImage::from_sprite)
    }

    pub fn sprite_period(&self, sprite: &Sprite) -> u32 {
        self.sprites.period(sprite)
    }

    pub fn glyph(&self, character: char) -> Glyph<'_> {
        match &self.source {
            FontSource::Modern(font) => font.glyph(character),
            #[cfg(feature = "legacy")]
            FontSource::Legacy(font) => font.glyph(character),
        }
    }

    pub(crate) fn rules(&self) -> &'static DrawRules {
        match &self.source {
            FontSource::Modern(_) => &MODERN_RULES,
            #[cfg(feature = "legacy")]
            FontSource::Legacy(_) => &LEGACY_RULES,
        }
    }

    pub(crate) fn obfuscate(&self, character: char, random: &mut Random) -> char {
        if !self.is_obfuscatable(character) {
            return character;
        }
        let table = self.obfuscation.get_or_init(|| self.obfuscation_table());
        let advance = self.glyph(character).measured_advance;
        table.substitute(advance, random).unwrap_or(character)
    }

    fn is_obfuscatable(&self, character: char) -> bool {
        match &self.source {
            FontSource::Modern(_) => character != ' ',
            #[cfg(feature = "legacy")]
            FontSource::Legacy(font) => font.is_obfuscatable(character),
        }
    }

    fn obfuscation_table(&self) -> ObfuscationTable {
        match &self.source {
            FontSource::Modern(font) => ObfuscationTable::new(font.characters()),
            #[cfg(feature = "legacy")]
            FontSource::Legacy(font) => ObfuscationTable::new(font.obfuscation_characters()),
        }
    }
}
