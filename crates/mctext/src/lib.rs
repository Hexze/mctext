mod color;
#[cfg(feature = "font")]
pub mod font;
mod identifier;
mod json;
mod object;
#[cfg(feature = "font")]
mod pack;
mod style;
mod text;

pub use color::{NamedColor, TextColor, shadow_color};
pub use json::{ParseError, to_json, try_parse_json_component};
pub use object::{
    BLOCKS_ATLAS, OBJECT_PLACEHOLDER, PlayerHead, PlayerProfile, ProfileProperty, Sprite,
    TextObject, Uuid,
};
pub use style::Style;
pub use text::{
    FORMAT_SIGN, LegacyError, MCText, Span, SpanBuilder, count_visible_chars, strip_codes,
};

#[cfg(feature = "font")]
pub use font::{
    Bounds, Canvas, Font, FontOptions, Glyph, GlyphImage, LINE_HEIGHT, LayoutOptions, PlacedEffect,
    PlacedGlyph, RenderOptions, Sampling, Skins, TextAlign, TextImage, TextLayout,
};
#[cfg(feature = "font")]
pub use pack::{AssetError, Pack};
