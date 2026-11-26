#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::identifier::qualify;

/// The character an inline object occupies in text, as in the game.
pub const OBJECT_PLACEHOLDER: char = '\u{FFFC}';
pub const BLOCKS_ATLAS: &str = "minecraft:blocks";

/// A texture drawn inline in text, from an `{"object": "atlas"}` component.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Sprite {
    pub atlas: String,
    pub sprite: String,
}

impl Sprite {
    pub fn new(atlas: &str, sprite: &str) -> Self {
        Self {
            atlas: qualify(atlas),
            sprite: qualify(sprite),
        }
    }

    /// A sprite from the blocks atlas, the one the game uses when none is named.
    pub fn block(sprite: &str) -> Self {
        Self::new(BLOCKS_ATLAS, sprite)
    }
}
