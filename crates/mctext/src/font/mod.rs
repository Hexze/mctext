mod glyph;
mod image;
#[cfg(feature = "legacy")]
mod legacy;
mod modern;
mod unihex;

pub use glyph::{Glyph, GlyphImage};

#[cfg(feature = "legacy")]
use legacy::LegacyFont;
use modern::ModernFont;

use crate::pack::{AssetError, Pack};

pub const DEFAULT_FONT: &str = "minecraft:default";
pub const UNIFORM_FONT: &str = "minecraft:uniform";
pub const ALT_FONT: &str = "minecraft:alt";
pub const ILLAGER_ALT_FONT: &str = "minecraft:illageralt";

#[cfg(feature = "modern")]
const MODERN_PACK: &[u8] = include_bytes!("../../assets/modern.zip");
#[cfg(feature = "legacy")]
const LEGACY_PACK: &[u8] = include_bytes!("../../assets/legacy.zip");

/// The game's font options that switch providers on and off.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FontOptions {
    /// "Force Uniform": draw everything with GNU Unifont.
    pub uniform: bool,
    /// "Japanese Glyph Variants".
    pub japanese_variants: bool,
}

pub struct Font {
    source: FontSource,
}

enum FontSource {
    Modern(ModernFont),
    #[cfg(feature = "legacy")]
    Legacy(Box<LegacyFont>),
}

impl Font {
    /// A font from the bundled assets of the latest Minecraft release, such as [`DEFAULT_FONT`].
    #[cfg(feature = "modern")]
    pub fn modern(id: &str, options: FontOptions) -> Result<Self, AssetError> {
        Self::from_pack(&Pack::from_zip(MODERN_PACK)?, id, options)
    }

    /// Minecraft 1.8.9's font, from the bundled assets.
    #[cfg(feature = "legacy")]
    pub fn legacy() -> Result<Self, AssetError> {
        let font = LegacyFont::load(&Pack::from_zip(LEGACY_PACK)?)?;
        Ok(Self {
            source: FontSource::Legacy(Box::new(font)),
        })
    }

    /// A font defined by a resource pack, read the way current Minecraft versions read it.
    pub fn from_pack(pack: &Pack, id: &str, options: FontOptions) -> Result<Self, AssetError> {
        let font = ModernFont::load(pack, id, options)?;
        Ok(Self {
            source: FontSource::Modern(font),
        })
    }

    pub fn glyph(&self, character: char) -> Glyph<'_> {
        match &self.source {
            FontSource::Modern(font) => font.glyph(character),
            #[cfg(feature = "legacy")]
            FontSource::Legacy(font) => font.glyph(character),
        }
    }
}
