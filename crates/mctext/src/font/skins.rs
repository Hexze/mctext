use std::collections::HashMap;

use super::image::RgbaImage;
use crate::identifier;
use crate::object::{PlayerProfile, Uuid};
use crate::pack::{AssetError, Pack};

/// Skin width that face coordinates are given in; higher-resolution skins scale them up.
const SKIN_UNIT: u32 = 64;
const FACE_SIZE: u32 = 8;
const FACE_ORIGIN: (u32, u32) = (8, 8);
const HAT_ORIGIN: (u32, u32) = (40, 8);
const PLAYER_TEXTURES_FOLDER: &str = "textures/entity/player/";
/// Heights of the 64-wide skins the game downloads: current skins, and pre-1.8 ones.
const SKIN_HEIGHT: u32 = 64;
const LEGACY_SKIN_HEIGHT: u32 = 32;
/// Areas the game makes opaque, or clears, on a downloaded skin: x, y, width, height.
const OPAQUE_HEAD: (u32, u32, u32, u32) = (0, 0, 32, 16);
const LEGACY_HAT_AREA: (u32, u32, u32, u32) = (32, 0, 32, 32);
/// A legacy skin's hat area is cleared unless some pixel in it is below this alpha.
const SEE_THROUGH_ALPHA: u8 = 128;
const OFFLINE_PLAYER_PREFIX: &str = "OfflinePlayer:";

/// The skins the game picks from for a player whose own skin it does not have, in its order.
const DEFAULT_SKINS: [&str; 18] = [
    "minecraft:entity/player/slim/alex",
    "minecraft:entity/player/slim/ari",
    "minecraft:entity/player/slim/efe",
    "minecraft:entity/player/slim/kai",
    "minecraft:entity/player/slim/makena",
    "minecraft:entity/player/slim/noor",
    "minecraft:entity/player/slim/steve",
    "minecraft:entity/player/slim/sunny",
    "minecraft:entity/player/slim/zuri",
    "minecraft:entity/player/wide/alex",
    "minecraft:entity/player/wide/ari",
    "minecraft:entity/player/wide/efe",
    "minecraft:entity/player/wide/kai",
    "minecraft:entity/player/wide/makena",
    "minecraft:entity/player/wide/noor",
    "minecraft:entity/player/wide/steve",
    "minecraft:entity/player/wide/sunny",
    "minecraft:entity/player/wide/zuri",
];

/// Player skins a caller supplies for heads, by player name or UUID. mctext never fetches
/// skins itself.
#[derive(Default)]
pub struct Skins {
    by_name: HashMap<String, RgbaImage>,
    by_id: HashMap<Uuid, RgbaImage>,
}

/// Player textures a resource pack holds, the default skins among them.
#[derive(Default)]
pub(crate) struct PlayerTextures {
    by_id: HashMap<String, RgbaImage>,
}

/// The face and hat of a skin, as regions of its image.
pub(crate) struct HeadRegions<'a> {
    pub skin: &'a RgbaImage,
    pub face: (u32, u32, u32, u32),
    pub hat: (u32, u32, u32, u32),
}

impl Skins {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds the skin of the player called `name`; names match regardless of case, as in game.
    pub fn insert_name(&mut self, name: &str, png: &[u8]) -> Result<(), AssetError> {
        let skin = decode_downloaded_skin(png, name)?;
        self.by_name.insert(name.to_lowercase(), skin);
        Ok(())
    }

    pub fn insert_id(&mut self, id: Uuid, png: &[u8]) -> Result<(), AssetError> {
        let skin = decode_downloaded_skin(png, &id.to_string())?;
        self.by_id.insert(id, skin);
        Ok(())
    }

    fn find(&self, profile: &PlayerProfile) -> Option<&RgbaImage> {
        let by_id = profile.id.and_then(|id| self.by_id.get(&id));
        let by_name = || {
            let name = profile.name.as_deref()?.to_lowercase();
            self.by_name.get(&name)
        };
        by_id.or_else(by_name)
    }
}

impl PlayerTextures {
    pub fn load(pack: &Pack) -> Result<Self, AssetError> {
        let mut by_id = HashMap::new();
        for path in pack.paths() {
            if let Some(id) = player_texture_id(path) {
                by_id.insert(id, decode_skin(pack.read(path)?, path)?);
            }
        }
        Ok(Self { by_id })
    }

    /// The skin a head shows: the component's own texture, else the caller's skin for the
    /// player, else the game's default skin for their UUID.
    pub fn head<'a>(
        &'a self,
        profile: &PlayerProfile,
        skins: Option<&'a Skins>,
    ) -> Option<HeadRegions<'a>> {
        let own_texture = profile
            .texture
            .as_deref()
            .and_then(|texture| self.by_id.get(&identifier::qualify(texture)));
        let skin = own_texture
            .or_else(|| skins.and_then(|skins| skins.find(profile)))
            .or_else(|| self.by_id.get(default_skin(profile)))?;
        Some(HeadRegions::of(skin))
    }
}

impl<'a> HeadRegions<'a> {
    fn of(skin: &'a RgbaImage) -> Self {
        let scale = skin.width / SKIN_UNIT;
        let region =
            |(x, y): (u32, u32)| (x * scale, y * scale, FACE_SIZE * scale, FACE_SIZE * scale);
        Self {
            skin,
            face: region(FACE_ORIGIN),
            hat: region(HAT_ORIGIN),
        }
    }
}

impl Uuid {
    /// The UUID the game gives a player known only by name: version 3, from
    /// `OfflinePlayer:<name>`.
    pub fn offline_player(name: &str) -> Self {
        let mut digest = md5::compute(format!("{OFFLINE_PLAYER_PREFIX}{name}")).0;
        digest[6] = (digest[6] & 0x0f) | 0x30;
        digest[8] = (digest[8] & 0x3f) | 0x80;
        Uuid(u128::from_be_bytes(digest))
    }

    /// Java's `UUID.hashCode`, which the game uses to pick a default skin.
    fn java_hash_code(self) -> i32 {
        let folded = (self.0 >> 64) as u64 ^ self.0 as u64;
        (folded >> 32) as i32 ^ folded as i32
    }
}

/// The default skin the game shows for `profile`, picked by its UUID; a profile with only a
/// name uses that name's offline UUID.
fn default_skin(profile: &PlayerProfile) -> &'static str {
    let id = profile
        .id
        .or_else(|| profile.name.as_deref().map(Uuid::offline_player))
        .unwrap_or(Uuid(0));
    DEFAULT_SKINS[id.java_hash_code().rem_euclid(DEFAULT_SKINS.len() as i32) as usize]
}

/// `minecraft:entity/player/wide/steve` for `assets/minecraft/textures/entity/player/wide/steve.png`.
fn player_texture_id(path: &str) -> Option<String> {
    let rest = path.strip_prefix("assets/")?;
    let (namespace, rest) = rest.split_once('/')?;
    let texture = rest.strip_prefix("textures/")?.strip_suffix(".png")?;
    rest.starts_with(PLAYER_TEXTURES_FOLDER)
        .then(|| format!("{namespace}:{texture}"))
}

/// A skin as the game prepares one it downloads: exactly 64×64 or 64×32, with the head made
/// opaque, and on a 64×32 skin a hat area with no see-through pixel cleared, since such skins
/// predate the hat layer.
fn decode_downloaded_skin(png: &[u8], source: &str) -> Result<RgbaImage, AssetError> {
    let mut skin = RgbaImage::decode(png, source)?;
    if skin.width != SKIN_UNIT || ![SKIN_HEIGHT, LEGACY_SKIN_HEIGHT].contains(&skin.height) {
        return Err(not_a_skin(&skin, source));
    }
    for_each_pixel(OPAQUE_HEAD, |x, y| skin.set_alpha(x, y, u8::MAX));
    if skin.height == LEGACY_SKIN_HEIGHT {
        let mut solid = true;
        for_each_pixel(LEGACY_HAT_AREA, |x, y| {
            solid &= skin.alpha(x, y) >= SEE_THROUGH_ALPHA
        });
        if solid {
            for_each_pixel(LEGACY_HAT_AREA, |x, y| skin.set_alpha(x, y, 0));
        }
    }
    Ok(skin)
}

fn for_each_pixel(
    (left, top, width, height): (u32, u32, u32, u32),
    mut visit: impl FnMut(u32, u32),
) {
    for y in top..top + height {
        for x in left..left + width {
            visit(x, y);
        }
    }
}

fn not_a_skin(image: &RgbaImage, source: &str) -> AssetError {
    AssetError::InvalidImage {
        path: source.to_string(),
        message: format!("{}x{} is not a skin size", image.width, image.height),
    }
}

/// A skin from a resource pack, which may be drawn at a multiple of the usual 64 wide.
fn decode_skin(png: &[u8], source: &str) -> Result<RgbaImage, AssetError> {
    let skin = RgbaImage::decode(png, source)?;
    let square = skin.height == skin.width;
    let legacy = skin.height * 2 == skin.width;
    if skin.width < SKIN_UNIT || skin.width % SKIN_UNIT != 0 || !(square || legacy) {
        return Err(not_a_skin(&skin, source));
    }
    Ok(skin)
}
