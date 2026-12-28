#![doc = include_str!("../README.md")]

#[cfg(any(feature = "font", feature = "lang"))]
mod archive;
mod color;
mod event;
#[cfg(feature = "font")]
mod font;
mod identifier;
mod json;
mod object;
#[cfg(feature = "font")]
mod pack;
mod style;
mod text;
mod translate;

pub use color::{NamedColor, TextColor};
pub use event::{ClickEvent, EntityTooltip, HoverEvent, ItemStack, JsonData};
pub use json::ParseError;
pub use object::{
    BLOCKS_ATLAS, OBJECT_PLACEHOLDER, PlayerHead, PlayerProfile, ProfileProperty, Sprite,
    TextObject, Uuid,
};
pub use style::Style;
pub use text::{FORMAT_SIGN, Formatting, LegacyError, MCText, Span, SpanBuilder, strip_codes};

#[cfg(feature = "font")]
pub use font::{
    ALT_FONT, Bounds, Canvas, DEFAULT_FONT, DrawOptions, Font, FontOptions, Glyph, GlyphImage,
    ILLAGER_ALT_FONT, LINE_HEIGHT, LayoutOptions, PlacedEffect, PlacedGlyph, RenderError,
    RenderOptions, Sampling, Skins, TextAlign, TextImage, TextLayout, UNIFORM_FONT,
};
#[cfg(feature = "font")]
pub use pack::{AssetError, Pack};
