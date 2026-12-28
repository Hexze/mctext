use std::collections::HashMap;

use serde_json::{Map, Value};

use super::image::RgbaImage;
use crate::identifier;
use crate::object::Sprite;
use crate::pack::{AssetError, Pack};

const DEFAULT_FRAME_TIME: u32 = 1;

#[derive(Default)]
pub(crate) struct SpriteAtlases {
    sprites: HashMap<Sprite, SpriteEntry>,
}

struct SpriteEntry {
    texture: RgbaImage,
    animation: Animation,
}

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

    pub fn period(&self, sprite: &Sprite) -> u32 {
        self.sprites
            .get(sprite)
            .map_or(1, |entry| entry.animation.period())
    }
}

impl SpriteEntry {
    fn read(pack: &Pack, path: &str) -> Result<Self, AssetError> {
        let texture = RgbaImage::decode(pack.read(path)?, path)?;
        let metadata_path = format!("{path}.mcmeta");
        let metadata = pack
            .read_metadata(path, &metadata_path)
            .map(|bytes| parse_object(bytes, &metadata_path))
            .transpose()?;
        let animation = Animation::parse(
            metadata.as_ref(),
            texture.width,
            texture.height,
            &metadata_path,
        )?;
        Ok(Self { texture, animation })
    }

    fn frame(&self, tick: u32) -> SpriteFrame<'_> {
        let animation = &self.animation;
        let (current, blend) = animation.frame_at(tick);
        SpriteFrame {
            image: &self.texture,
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
        let (frame_width, frame_height) = frame_size(section, width, height, path)?;
        let frames_per_row = width / frame_width;
        let frame_count = frames_per_row * (height / frame_height);
        let frames = listed_frames(section, frame_count, path)?;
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

    fn frame_at(&self, tick: u32) -> (u32, Option<(u32, f32)>) {
        let mut elapsed = tick % self.period();
        for (position, frame) in self.frames.iter().enumerate() {
            if elapsed < frame.time {
                let next = self.frames[(position + 1) % self.frames.len()];
                let blend = (self.interpolate && next.index != frame.index)
                    .then_some((next.index, elapsed as f32 / frame.time as f32));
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

fn u32_field(section: &Map<String, Value>, key: &str) -> Option<u32> {
    section
        .get(key)
        .and_then(Value::as_u64)
        .and_then(|value| u32::try_from(value).ok())
}

fn frame_size(
    section: &Map<String, Value>,
    width: u32,
    height: u32,
    path: &str,
) -> Result<(u32, u32), AssetError> {
    let (frame_width, frame_height) =
        match (u32_field(section, "width"), u32_field(section, "height")) {
            (Some(w), Some(h)) => (w, h),
            (Some(w), None) => (w, height),
            (None, Some(h)) => (width, h),
            (None, None) => (width.min(height), width.min(height)),
        };
    let divides = |size: u32, frame: u32| frame != 0 && size.is_multiple_of(frame);
    if !divides(width, frame_width) || !divides(height, frame_height) {
        return Err(invalid(path, "frame size does not divide the texture"));
    }
    Ok((frame_width, frame_height))
}

fn listed_frames(
    section: &Map<String, Value>,
    frame_count: u32,
    path: &str,
) -> Result<Vec<Frame>, AssetError> {
    let default_time = u32_field(section, "frametime").unwrap_or(DEFAULT_FRAME_TIME);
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
    let out_of_range = |frame: &Frame| frame.index >= frame_count || frame.time == 0;
    if frames.is_empty() || frames.iter().any(out_of_range) {
        return Err(invalid(path, "animation frame out of range"));
    }
    let period = frames
        .iter()
        .try_fold(0u32, |total, frame| total.checked_add(frame.time));
    if period.is_none() {
        return Err(invalid(path, "animation is too long"));
    }
    Ok(frames)
}

fn parse_frame(entry: &Value, default_time: u32) -> Option<Frame> {
    match entry {
        Value::Number(index) => Some(Frame {
            index: u32::try_from(index.as_u64()?).ok()?,
            time: default_time,
        }),
        Value::Object(frame) => Some(Frame {
            index: u32_field(frame, "index")?,
            time: match frame.get("time") {
                None => default_time,
                Some(_) => u32_field(frame, "time")?,
            },
        }),
        _ => None,
    }
}

fn atlas_id(path: &str) -> Option<String> {
    let rest = path.strip_prefix("assets/")?;
    let (namespace, rest) = rest.split_once('/')?;
    let name = rest.strip_prefix("atlases/")?.strip_suffix(".json")?;
    (!name.contains('/')).then(|| format!("{namespace}:{name}"))
}

fn atlas_sources(pack: &Pack, path: &str) -> Result<Vec<(String, String)>, AssetError> {
    let mut sprites = Vec::new();
    for definition in pack.versions(path).rev() {
        sprites.extend(definition_sources(pack, definition, path)?);
    }
    Ok(sprites)
}

fn definition_sources(
    pack: &Pack,
    definition: &[u8],
    path: &str,
) -> Result<Vec<(String, String)>, AssetError> {
    let definition = parse_object(definition, path)?;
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
