use std::collections::HashMap;
use std::sync::OnceLock;

use serde_json::{Map, Value};

use super::image::RgbaImage;
use crate::identifier;
use crate::pack::{AssetError, Pack};
use crate::sprite::Sprite;

const DEFAULT_FRAME_TIME: u32 = 1;

/// Every sprite the pack's atlases stitch, with textures decoded on first use.
#[derive(Default)]
pub(crate) struct SpriteAtlases {
    sprites: HashMap<Sprite, SpriteEntry>,
}

struct SpriteEntry {
    png: Vec<u8>,
    path: String,
    animation: Animation,
    texture: OnceLock<RgbaImage>,
}

/// How a texture is cut into frames and which frame shows when, as its `.mcmeta` describes.
struct Animation {
    frame_width: u32,
    frame_height: u32,
    frames_per_row: u32,
    frames: Vec<Frame>,
    interpolate: bool,
}

#[derive(Clone, Copy)]
struct Frame {
    index: u32,
    time: u32,
}

/// One moment of a sprite: the frame showing, and the next one it is blending into.
#[derive(Clone, Copy)]
pub(crate) struct SpriteFrame<'a> {
    pub image: &'a RgbaImage,
    pub width: u32,
    pub height: u32,
    pub current: (u32, u32),
    pub blend: Option<((u32, u32), f32)>,
}

impl SpriteAtlases {
    pub fn load(pack: &Pack) -> Result<Self, AssetError> {
        let mut sprites = HashMap::new();
        let atlas_paths: Vec<&str> = pack
            .paths()
            .filter(|path| atlas_id(path).is_some())
            .collect();
        for path in atlas_paths {
            let atlas = atlas_id(path).expect("filtered to atlas definitions");
            for (sprite, texture_path) in atlas_sources(pack, path)? {
                let entry = SpriteEntry::read(pack, &texture_path)?;
                sprites.insert(Sprite::new(&atlas, &sprite), entry);
            }
        }
        Ok(Self { sprites })
    }

    pub fn sprites(&self) -> impl Iterator<Item = &Sprite> {
        self.sprites.keys()
    }

    pub fn frame(&self, sprite: &Sprite, tick: u32) -> Option<SpriteFrame<'_>> {
        self.sprites.get(sprite).map(|entry| entry.frame(tick))
    }

    /// Ticks before `sprite`'s animation repeats; 1 for a still texture.
    pub fn period(&self, sprite: &Sprite) -> u32 {
        self.sprites
            .get(sprite)
            .map_or(1, |entry| entry.animation.period())
    }
}

impl SpriteEntry {
    fn read(pack: &Pack, path: &str) -> Result<Self, AssetError> {
        let png = pack.read(path)?.to_vec();
        let (width, height) = RgbaImage::dimensions(&png, path)?;
        let metadata_path = format!("{path}.mcmeta");
        let metadata = match pack.read(&metadata_path) {
            Ok(bytes) => Some(parse_object(bytes, &metadata_path)?),
            Err(AssetError::MissingFile(_)) => None,
            Err(error) => return Err(error),
        };
        let animation = Animation::parse(metadata.as_ref(), width, height, &metadata_path)?;
        Ok(Self {
            png,
            path: path.to_string(),
            animation,
            texture: OnceLock::new(),
        })
    }

    fn frame(&self, tick: u32) -> SpriteFrame<'_> {
        let image = self.texture.get_or_init(|| {
            RgbaImage::decode(&self.png, &self.path).expect("sprite header checked when loaded")
        });
        let animation = &self.animation;
        let (current, blend) = animation.frame_at(tick);
        SpriteFrame {
            image,
            width: animation.frame_width,
            height: animation.frame_height,
            current: animation.origin(current),
            blend: blend.map(|(next, progress)| (animation.origin(next), progress)),
        }
    }
}

impl Animation {
    fn parse(
        metadata: Option<&Map<String, Value>>,
        width: u32,
        height: u32,
        path: &str,
    ) -> Result<Self, AssetError> {
        let Some(section) = metadata
            .and_then(|m| m.get("animation"))
            .and_then(Value::as_object)
        else {
            return Ok(Self::still(width, height));
        };
        let field = |key: &str| section.get(key).and_then(Value::as_u64).map(|v| v as u32);
        let (frame_width, frame_height) = match (field("width"), field("height")) {
            (Some(w), Some(h)) => (w, h),
            (Some(w), None) => (w, height),
            (None, Some(h)) => (width, h),
            (None, None) => (width.min(height), width.min(height)),
        };
        if frame_width == 0
            || frame_height == 0
            || width % frame_width != 0
            || height % frame_height != 0
        {
            return Err(invalid(path, "frame size does not divide the texture"));
        }
        let frames_per_row = width / frame_width;
        let frame_count = frames_per_row * (height / frame_height);
        let default_time = field("frametime").unwrap_or(DEFAULT_FRAME_TIME);
        let frames = match section.get("frames").and_then(Value::as_array) {
            Some(listed) => listed
                .iter()
                .map(|entry| parse_frame(entry, default_time))
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| invalid(path, "invalid animation frame"))?,
            None => (0..frame_count)
                .map(|index| Frame {
                    index,
                    time: default_time,
                })
                .collect(),
        };
        if frames.is_empty() || frames.iter().any(|f| f.index >= frame_count || f.time == 0) {
            return Err(invalid(path, "animation frame out of range"));
        }
        Ok(Self {
            frame_width,
            frame_height,
            frames_per_row,
            frames,
            interpolate: section
                .get("interpolate")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        })
    }

    fn still(width: u32, height: u32) -> Self {
        Self {
            frame_width: width,
            frame_height: height,
            frames_per_row: 1,
            frames: vec![Frame {
                index: 0,
                time: DEFAULT_FRAME_TIME,
            }],
            interpolate: false,
        }
    }

    fn period(&self) -> u32 {
        self.frames.iter().map(|frame| frame.time).sum()
    }

    /// The frame showing at `tick`, and when interpolating, the next frame with how far the
    /// blend into it has gone.
    fn frame_at(&self, tick: u32) -> (u32, Option<(u32, f32)>) {
        let mut elapsed = tick % self.period();
        for (position, frame) in self.frames.iter().enumerate() {
            if elapsed < frame.time {
                let next = self.frames[(position + 1) % self.frames.len()];
                let blend = (self.interpolate && next.index != frame.index)
                    .then(|| (next.index, elapsed as f32 / frame.time as f32));
                return (frame.index, blend);
            }
            elapsed -= frame.time;
        }
        unreachable!("elapsed is less than the period, the sum of frame times")
    }

    fn origin(&self, index: u32) -> (u32, u32) {
        (
            (index % self.frames_per_row) * self.frame_width,
            (index / self.frames_per_row) * self.frame_height,
        )
    }
}

fn parse_frame(entry: &Value, default_time: u32) -> Option<Frame> {
    match entry {
        Value::Number(index) => Some(Frame {
            index: index.as_u64()? as u32,
            time: default_time,
        }),
        Value::Object(frame) => Some(Frame {
            index: frame.get("index")?.as_u64()? as u32,
            time: frame
                .get("time")
                .and_then(Value::as_u64)
                .map_or(default_time, |t| t as u32),
        }),
        _ => None,
    }
}

/// `minecraft:blocks` for `assets/minecraft/atlases/blocks.json`.
fn atlas_id(path: &str) -> Option<String> {
    let rest = path.strip_prefix("assets/")?;
    let (namespace, rest) = rest.split_once('/')?;
    let name = rest.strip_prefix("atlases/")?.strip_suffix(".json")?;
    (!name.contains('/')).then(|| format!("{namespace}:{name}"))
}

/// Sprite ids and texture paths from an atlas's `directory` and `single` sources. Sources that
/// generate textures, such as armor trim palettes, add nothing.
fn atlas_sources(pack: &Pack, path: &str) -> Result<Vec<(String, String)>, AssetError> {
    let definition = parse_object(pack.read(path)?, path)?;
    let sources = definition
        .get("sources")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid(path, "atlas without sources"))?;
    let mut sprites = Vec::new();
    for source in sources.iter().filter_map(Value::as_object) {
        let string = |key: &str| source.get(key).and_then(Value::as_str);
        match string("type").map(|kind| kind.trim_start_matches("minecraft:")) {
            Some("directory") => {
                let folder =
                    string("source").ok_or_else(|| invalid(path, "directory without source"))?;
                let prefix = string("prefix").unwrap_or("");
                sprites.extend(directory_sprites(pack, folder, prefix));
            }
            Some("single") => {
                let resource =
                    string("resource").ok_or_else(|| invalid(path, "single without resource"))?;
                let sprite = string("sprite").unwrap_or(resource);
                let (namespace, file) = identifier::split(resource);
                sprites.push((
                    sprite.to_string(),
                    format!("assets/{namespace}/textures/{file}.png"),
                ));
            }
            _ => {}
        }
    }
    Ok(sprites)
}

fn directory_sprites(pack: &Pack, folder: &str, prefix: &str) -> Vec<(String, String)> {
    pack.paths()
        .filter_map(|path| {
            let rest = path.strip_prefix("assets/")?;
            let (namespace, rest) = rest.split_once('/')?;
            let name = rest
                .strip_prefix("textures/")?
                .strip_prefix(folder)?
                .strip_prefix('/')?
                .strip_suffix(".png")?;
            Some((format!("{namespace}:{prefix}{name}"), path.to_string()))
        })
        .collect()
}

fn parse_object(bytes: &[u8], path: &str) -> Result<Map<String, Value>, AssetError> {
    match serde_json::from_slice(bytes) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(_) => Err(invalid(path, "not a JSON object")),
        Err(error) => Err(invalid(path, &error.to_string())),
    }
}

fn invalid(path: &str, message: &str) -> AssetError {
    AssetError::InvalidDefinition {
        path: path.to_string(),
        message: message.to_string(),
    }
}
