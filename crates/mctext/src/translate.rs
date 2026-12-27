#[cfg(feature = "lang")]
use std::collections::HashMap;
#[cfg(feature = "lang")]
use std::sync::OnceLock;

#[cfg(feature = "lang")]
use crate::archive::read_zip;

#[cfg(feature = "lang")]
const LANG_PACK: &[u8] = include_bytes!("../assets/lang.zip");
#[cfg(feature = "lang")]
const ENGLISH_PATH: &str = "assets/minecraft/lang/en_us.json";

const DEFAULT_KEYBINDS: &[(&str, &str)] = &[
    ("key.forward", "W"),
    ("key.left", "A"),
    ("key.back", "S"),
    ("key.right", "D"),
    ("key.jump", "Space"),
    ("key.sneak", "Left Shift"),
    ("key.sprint", "Left Control"),
    ("key.inventory", "E"),
    ("key.swapOffhand", "F"),
    ("key.drop", "Q"),
    ("key.use", "Right Button"),
    ("key.attack", "Left Button"),
    ("key.pickItem", "Middle Button"),
    ("key.chat", "T"),
    ("key.playerlist", "Tab"),
    ("key.command", "/"),
    ("key.friends", "O"),
    ("key.socialInteractions", "P"),
    ("key.screenshot", "F2"),
    ("key.togglePerspective", "F5"),
    ("key.smoothCamera", "Not Bound"),
    ("key.fullscreen", "F11"),
    ("key.advancements", "L"),
    ("key.quickActions", "G"),
    ("key.toggleGui", "F1"),
    ("key.toggleSpectatorShaderEffects", "F4"),
    ("key.hotbar.1", "1"),
    ("key.hotbar.2", "2"),
    ("key.hotbar.3", "3"),
    ("key.hotbar.4", "4"),
    ("key.hotbar.5", "5"),
    ("key.hotbar.6", "6"),
    ("key.hotbar.7", "7"),
    ("key.hotbar.8", "8"),
    ("key.hotbar.9", "9"),
    ("key.saveToolbarActivator", "C"),
    ("key.loadToolbarActivator", "X"),
    ("key.spectatorOutlines", "Not Bound"),
    ("key.spectatorHotbar", "Middle Button"),
    ("key.debug.overlay", "F3"),
    ("key.debug.modifier", "F3"),
    ("key.debug.crash", "C"),
    ("key.debug.reloadChunk", "A"),
    ("key.debug.showHitboxes", "B"),
    ("key.debug.clearChat", "D"),
    ("key.debug.showChunkBorders", "G"),
    ("key.debug.showAdvancedTooltips", "H"),
    ("key.debug.copyRecreateCommand", "I"),
    ("key.debug.spectate", "N"),
    ("key.debug.switchGameMode", "F4"),
    ("key.debug.debugOptions", "F6"),
    ("key.debug.focusPause", "P"),
    ("key.debug.dumpDynamicTextures", "S"),
    ("key.debug.reloadResourcePacks", "T"),
    ("key.debug.profiling", "L"),
    ("key.debug.copyLocation", "C"),
    ("key.debug.dumpVersion", "V"),
    ("key.debug.profilingChart", "1"),
    ("key.debug.fpsCharts", "2"),
    ("key.debug.networkCharts", "3"),
    ("key.debug.lightmapTexture", "4"),
    ("key.debug.improvedTransparency", "X"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TemplatePart<'a> {
    Literal(&'a str),
    Argument(usize),
}

enum Placeholder {
    Percent,
    Argument(Option<usize>),
}

#[cfg(feature = "lang")]
pub(crate) fn lookup(key: &str) -> Option<&'static str> {
    static ENGLISH: OnceLock<HashMap<String, String>> = OnceLock::new();
    ENGLISH
        .get_or_init(load_english)
        .get(key)
        .map(String::as_str)
}

#[cfg(not(feature = "lang"))]
pub(crate) fn lookup(_key: &str) -> Option<&'static str> {
    None
}

pub(crate) fn keybind(key: &str) -> String {
    DEFAULT_KEYBINDS
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, bound)| *bound)
        .or_else(|| lookup(key))
        .unwrap_or(key)
        .to_string()
}

pub(crate) fn decompose(template: &str, argument_count: usize) -> Option<Vec<TemplatePart<'_>>> {
    let mut parts = Vec::new();
    let mut rest = template;
    let mut next_argument = 0;
    while let Some(percent) = rest.find('%') {
        if percent > 0 {
            parts.push(TemplatePart::Literal(&rest[..percent]));
        }
        let (placeholder, length) = placeholder(&rest[percent + 1..])?;
        let part = match placeholder {
            Placeholder::Percent => TemplatePart::Literal("%"),
            Placeholder::Argument(explicit) => {
                let index = explicit.unwrap_or(next_argument);
                next_argument += usize::from(explicit.is_none());
                if index >= argument_count {
                    return None;
                }
                TemplatePart::Argument(index)
            }
        };
        parts.push(part);
        rest = &rest[percent + 1 + length..];
    }
    if !rest.is_empty() {
        parts.push(TemplatePart::Literal(rest));
    }
    Some(parts)
}

fn placeholder(after_percent: &str) -> Option<(Placeholder, usize)> {
    let digits = after_percent.bytes().take_while(u8::is_ascii_digit).count();
    let positional = digits > 0 && after_percent[digits..].starts_with('$');
    if !positional {
        return match after_percent.chars().next()? {
            '%' => Some((Placeholder::Percent, 1)),
            's' => Some((Placeholder::Argument(None), 1)),
            _ => None,
        };
    }
    let position: usize = after_percent[..digits].parse().ok()?;
    let index = position.checked_sub(1)?;
    after_percent[digits + 1..]
        .starts_with('s')
        .then_some((Placeholder::Argument(Some(index)), digits + 2))
}

#[cfg(feature = "lang")]
fn load_english() -> HashMap<String, String> {
    let files = read_zip(LANG_PACK).expect("bundled language pack is a valid zip");
    let english = files
        .get(ENGLISH_PATH)
        .expect("bundled language pack contains en_us.json");
    serde_json::from_slice(english).expect("bundled en_us.json is a string map")
}
