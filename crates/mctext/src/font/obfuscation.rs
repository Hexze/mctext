use std::collections::HashMap;

/// Characters grouped by width, so obfuscated text can swap each character for a random one
/// that takes the same space, as the game does.
pub(crate) struct ObfuscationTable {
    by_width: HashMap<u32, Vec<char>>,
}

/// SplitMix64: small, fast, and deterministic for a given seed, so a frame can be redrawn.
pub(crate) struct Random {
    state: u64,
}

impl ObfuscationTable {
    pub fn new(characters: impl IntoIterator<Item = (char, f32)>) -> Self {
        let mut by_width: HashMap<u32, Vec<char>> = HashMap::new();
        for (character, advance) in characters {
            by_width
                .entry(width_key(advance))
                .or_default()
                .push(character);
        }
        for bucket in by_width.values_mut() {
            bucket.sort_unstable();
        }
        Self { by_width }
    }

    pub fn substitute(&self, advance: f32, random: &mut Random) -> Option<char> {
        let bucket = self.by_width.get(&width_key(advance))?;
        Some(bucket[random.below(bucket.len())])
    }
}

impl Random {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }
}

fn width_key(advance: f32) -> u32 {
    advance.max(0.0).ceil() as u32
}
