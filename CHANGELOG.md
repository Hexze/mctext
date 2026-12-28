# Changelog

All notable changes to mctext are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [2.0.1] - 2026-12-28

### Changed
- Renamed npm package to "mctext"

## [2.0.0] - 2026-12-28

### Added
- Block and item sprites and player heads inline with text, including animated sprites
- Click and hover events, insertion text, fonts and shadow colors on spans
- Fonts and textures from resource packs
- Translated text and keybinds show in English instead of as their keys

### Changed
- Text is drawn with Minecraft's own glyphs instead of TTF copies, so it matches the game exactly
- Rust, Python and JavaScript share one API. Most code written for 1.x needs updating
- Images are sized to fit their text, at a scale you choose
- JSON is written in the Minecraft 1.21.5 format. The older format can still be read
- Hex colors and inline objects are an error when converting to `§` codes, which can't hold them
- Unknown colors are an error in Python and JavaScript instead of being ignored
- JavaScript fonts and rendering moved to `mctext/render`
- The minimum Rust version is 1.88
