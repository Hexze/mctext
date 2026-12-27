use std::fmt;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::identifier::qualify;

pub const OBJECT_PLACEHOLDER: char = '\u{FFFC}';
pub const BLOCKS_ATLAS: &str = "minecraft:blocks";

const UUID_HEX_DIGITS: usize = 32;
const UUID_GROUPS: [usize; 5] = [8, 4, 4, 4, 12];

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum TextObject {
    Sprite(Sprite),
    PlayerHead(PlayerHead),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Sprite {
    pub atlas: String,
    pub sprite: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub struct PlayerHead {
    pub profile: PlayerProfile,
    pub hat: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub struct PlayerProfile {
    pub name: Option<String>,
    pub id: Option<Uuid>,
    pub properties: Vec<ProfileProperty>,
    pub texture: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ProfileProperty {
    pub name: String,
    pub value: String,
    pub signature: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Uuid(pub u128);

impl TextObject {
    pub fn sprite(&self) -> Option<&Sprite> {
        match self {
            TextObject::Sprite(sprite) => Some(sprite),
            TextObject::PlayerHead(_) => None,
        }
    }

    pub fn player_head(&self) -> Option<&PlayerHead> {
        match self {
            TextObject::PlayerHead(head) => Some(head),
            TextObject::Sprite(_) => None,
        }
    }
}

impl From<Sprite> for TextObject {
    fn from(sprite: Sprite) -> Self {
        TextObject::Sprite(sprite)
    }
}

impl From<PlayerHead> for TextObject {
    fn from(head: PlayerHead) -> Self {
        TextObject::PlayerHead(head)
    }
}

impl Sprite {
    pub fn new(atlas: &str, sprite: &str) -> Self {
        Self {
            atlas: qualify(atlas),
            sprite: qualify(sprite),
        }
    }

    pub fn block(sprite: &str) -> Self {
        Self::new(BLOCKS_ATLAS, sprite)
    }
}

impl PlayerHead {
    pub fn new(profile: PlayerProfile) -> Self {
        Self { profile, hat: true }
    }

    pub fn named(name: &str) -> Self {
        Self::new(PlayerProfile::named(name))
    }

    pub fn with_hat(mut self, hat: bool) -> Self {
        self.hat = hat;
        self
    }
}

impl PlayerProfile {
    pub fn named(name: &str) -> Self {
        Self {
            name: Some(name.to_string()),
            ..Self::default()
        }
    }

    pub fn from_name_or_id(player: &str) -> Self {
        match Uuid::parse(player) {
            Some(id) => Self {
                id: Some(id),
                ..Self::default()
            },
            None => Self::named(player),
        }
    }

    pub fn with_id(mut self, id: Uuid) -> Self {
        self.id = Some(id);
        self
    }

    pub fn with_properties(mut self, properties: Vec<ProfileProperty>) -> Self {
        self.properties = properties;
        self
    }

    pub fn with_texture(mut self, texture: impl Into<String>) -> Self {
        self.texture = Some(texture.into());
        self
    }
}

impl Uuid {
    pub fn parse(text: &str) -> Option<Self> {
        let digits: String = if text.contains('-') {
            let groups: Vec<&str> = text.split('-').collect();
            let lengths: Vec<usize> = groups.iter().map(|group| group.len()).collect();
            (lengths == UUID_GROUPS).then(|| groups.concat())?
        } else {
            text.to_string()
        };
        if digits.len() != UUID_HEX_DIGITS || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        u128::from_str_radix(&digits, 16).ok().map(Uuid)
    }

    pub fn to_int_array(self) -> [i32; 4] {
        std::array::from_fn(|index| (self.0 >> (96 - 32 * index)) as u32 as i32)
    }

    pub fn from_int_array(parts: [i32; 4]) -> Self {
        Uuid(
            parts
                .iter()
                .fold(0, |uuid, &part| (uuid << 32) | u128::from(part as u32)),
        )
    }
}

impl fmt::Display for Uuid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hex = format!("{:032x}", self.0);
        let mut start = 0;
        for (index, length) in UUID_GROUPS.iter().enumerate() {
            if index > 0 {
                f.write_str("-")?;
            }
            f.write_str(&hex[start..start + length])?;
            start += length;
        }
        Ok(())
    }
}
