use mctext::{
    BLOCKS_ATLAS, ClickEvent, HoverEvent, MCText as RustMCText, NamedColor, PlayerHead,
    PlayerProfile, Span as RustSpan, SpanBuilder as RustSpanBuilder, Sprite, Style as RustStyle,
    TextColor, TextObject,
};
use serde::Serialize;
use serde_json::Value;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct MCText {
    inner: RustMCText,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Span {
    pub text: String,
    pub color: Option<Color>,
    pub shadow_color: Option<u32>,
    pub style: Style,
    pub font: Option<String>,
    pub click_event: Option<Value>,
    pub hover_event: Option<Value>,
    pub insertion: Option<String>,
    pub object: Option<Object>,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Object {
    Sprite {
        atlas: String,
        sprite: String,
    },
    PlayerHead {
        name: Option<String>,
        id: Option<String>,
        hat: bool,
    },
}

impl From<&TextObject> for Object {
    fn from(object: &TextObject) -> Self {
        match object {
            TextObject::Sprite(sprite) => Object::Sprite {
                atlas: sprite.atlas.clone(),
                sprite: sprite.sprite.clone(),
            },
            TextObject::PlayerHead(head) => Object::PlayerHead {
                name: head.profile.name.clone(),
                id: head.profile.id.map(|id| id.to_string()),
                hat: head.hat,
            },
        }
    }
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Color {
    Named {
        name: String,
        code: char,
        rgb: [u8; 3],
    },
    Rgb {
        r: u8,
        g: u8,
        b: u8,
    },
}

#[derive(Serialize)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub underlined: bool,
    pub strikethrough: bool,
    pub obfuscated: bool,
}

impl From<&RustStyle> for Style {
    fn from(s: &RustStyle) -> Self {
        Style {
            bold: s.bold,
            italic: s.italic,
            underlined: s.underlined,
            strikethrough: s.strikethrough,
            obfuscated: s.obfuscated,
        }
    }
}

impl From<TextColor> for Color {
    fn from(c: TextColor) -> Self {
        match c {
            TextColor::Named(named) => {
                let (r, g, b) = named.rgb();
                Color::Named {
                    name: named.name().to_string(),
                    code: named.code(),
                    rgb: [r, g, b],
                }
            }
            TextColor::Rgb { r, g, b } => Color::Rgb { r, g, b },
        }
    }
}

impl From<&RustSpan> for Span {
    fn from(s: &RustSpan) -> Self {
        Span {
            text: s.text.clone(),
            color: s.color.map(Color::from),
            shadow_color: s.shadow_color,
            style: Style::from(&s.style),
            font: s.font.clone(),
            click_event: s.click_event.as_ref().map(|e| event_value(&e.to_json())),
            hover_event: s.hover_event.as_ref().map(|e| event_value(&e.to_json())),
            insertion: s.insertion.clone(),
            object: s.object.as_ref().map(Object::from),
        }
    }
}

#[wasm_bindgen]
impl MCText {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            inner: RustMCText::new(),
        }
    }

    pub fn parse(text: &str) -> Self {
        Self {
            inner: RustMCText::parse(text),
        }
    }

    #[wasm_bindgen(js_name = parseJson)]
    pub fn parse_json(json: &str) -> Result<MCText, JsError> {
        RustMCText::parse_json(json)
            .map(|inner| Self { inner })
            .map_err(|e| JsError::new(&e.to_string()))
    }

    #[wasm_bindgen(js_name = plainText)]
    pub fn plain_text(&self) -> String {
        self.inner.plain_text()
    }

    #[wasm_bindgen(js_name = toLegacy)]
    pub fn to_legacy(&self) -> Result<String, JsError> {
        self.inner
            .to_legacy()
            .map_err(|e| JsError::new(&e.to_string()))
    }

    #[wasm_bindgen(js_name = toJson)]
    pub fn to_json(&self) -> String {
        self.inner.to_json()
    }

    pub fn spans(&self) -> JsValue {
        let spans: Vec<Span> = self.inner.spans().iter().map(Span::from).collect();
        to_js(&spans)
    }

    #[wasm_bindgen(js_name = isEmpty)]
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn concat(&self, other: &MCText) -> MCText {
        MCText {
            inner: self.inner.clone() + other.inner.clone(),
        }
    }

    pub fn span(self, text: &str) -> SpanBuilder {
        SpanBuilder {
            inner: Some(self.inner.span(text)),
        }
    }

    pub fn sprite(self, sprite: &str, atlas: Option<String>) -> SpanBuilder {
        SpanBuilder {
            inner: Some(self.inner.sprite(atlas_sprite(sprite, atlas))),
        }
    }

    #[wasm_bindgen(js_name = playerHead)]
    pub fn player_head(self, player: &str, hat: Option<bool>) -> SpanBuilder {
        SpanBuilder {
            inner: Some(self.inner.player_head(player_head(player, hat))),
        }
    }
}

impl Default for MCText {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen]
pub struct SpanBuilder {
    inner: Option<RustSpanBuilder>,
}

#[wasm_bindgen]
impl SpanBuilder {
    pub fn color(mut self, color: &str) -> Result<SpanBuilder, JsError> {
        let parsed = TextColor::parse(color)
            .ok_or_else(|| JsError::new(&format!("unknown color: {color:?}")))?;
        self.inner = self.inner.take().map(|inner| inner.color(parsed));
        Ok(self)
    }

    pub fn bold(mut self) -> Self {
        if let Some(inner) = self.inner.take() {
            self.inner = Some(inner.bold());
        }
        self
    }

    pub fn italic(mut self) -> Self {
        if let Some(inner) = self.inner.take() {
            self.inner = Some(inner.italic());
        }
        self
    }

    pub fn underlined(mut self) -> Self {
        if let Some(inner) = self.inner.take() {
            self.inner = Some(inner.underlined());
        }
        self
    }

    pub fn strikethrough(mut self) -> Self {
        if let Some(inner) = self.inner.take() {
            self.inner = Some(inner.strikethrough());
        }
        self
    }

    pub fn obfuscated(mut self) -> Self {
        if let Some(inner) = self.inner.take() {
            self.inner = Some(inner.obfuscated());
        }
        self
    }

    #[wasm_bindgen(js_name = shadowColor)]
    pub fn shadow_color(mut self, argb: u32) -> Self {
        self.inner = self.inner.take().map(|inner| inner.shadow_color(argb));
        self
    }

    pub fn font(mut self, id: &str) -> Self {
        self.inner = self.inner.take().map(|inner| inner.font(id));
        self
    }

    pub fn insertion(mut self, text: &str) -> Self {
        self.inner = self.inner.take().map(|inner| inner.insertion(text));
        self
    }

    #[wasm_bindgen(js_name = clickEvent)]
    pub fn click_event(mut self, event: JsValue) -> Result<SpanBuilder, JsError> {
        let event = ClickEvent::parse_json(&event_json(event)?)?;
        self.inner = self.inner.take().map(|inner| inner.click_event(event));
        Ok(self)
    }

    #[wasm_bindgen(js_name = hoverEvent)]
    pub fn hover_event(mut self, event: JsValue) -> Result<SpanBuilder, JsError> {
        let event = HoverEvent::parse_json(&event_json(event)?)?;
        self.inner = self.inner.take().map(|inner| inner.hover_event(event));
        Ok(self)
    }

    #[wasm_bindgen(js_name = thenSprite)]
    pub fn then_sprite(mut self, sprite: &str, atlas: Option<String>) -> Self {
        self.inner = self
            .inner
            .take()
            .map(|inner| inner.then_sprite(atlas_sprite(sprite, atlas)));
        self
    }

    #[wasm_bindgen(js_name = thenPlayerHead)]
    pub fn then_player_head(mut self, player: &str, hat: Option<bool>) -> Self {
        self.inner = self
            .inner
            .take()
            .map(|inner| inner.then_player_head(player_head(player, hat)));
        self
    }

    pub fn then(mut self, text: &str) -> Self {
        if let Some(inner) = self.inner.take() {
            self.inner = Some(inner.then(text));
        }
        self
    }

    pub fn build(mut self) -> MCText {
        MCText {
            inner: self.inner.take().map(|b| b.build()).unwrap_or_default(),
        }
    }
}

#[wasm_bindgen(js_name = stripCodes)]
pub fn strip_codes(text: &str) -> String {
    mctext::strip_codes(text)
}

#[wasm_bindgen(js_name = namedColors)]
pub fn named_colors() -> JsValue {
    let colors: Vec<_> = NamedColor::ALL
        .iter()
        .map(|c| {
            let (r, g, b) = c.rgb();
            serde_json::json!({
                "name": c.name(),
                "code": c.code().to_string(),
                "rgb": [r, g, b]
            })
        })
        .collect();
    to_js(&colors)
}

fn to_js(value: &impl Serialize) -> JsValue {
    value
        .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .expect("plain data converts to JavaScript")
}

fn event_value(json: &str) -> Value {
    serde_json::from_str(json).expect("events serialize to valid JSON")
}

fn event_json(event: JsValue) -> Result<String, JsError> {
    let value: Value = serde_wasm_bindgen::from_value(event)?;
    Ok(value.to_string())
}

fn atlas_sprite(sprite: &str, atlas: Option<String>) -> Sprite {
    Sprite::new(atlas.as_deref().unwrap_or(BLOCKS_ATLAS), sprite)
}

fn player_head(player: &str, hat: Option<bool>) -> PlayerHead {
    PlayerHead {
        profile: PlayerProfile::from_name_or_id(player),
        hat: hat.unwrap_or(true),
    }
}

#[cfg(feature = "font")]
mod rendering {
    use serde::Deserialize;

    use super::*;

    #[wasm_bindgen(typescript_custom_section)]
    const OPTION_TYPES: &str = r#"
export interface FontOptions {
    uniform?: boolean;
    japaneseVariants?: boolean;
}

export interface RenderOptions {
    scale?: number;
    shadow?: boolean;
    maxWidth?: number;
    align?: "left" | "center" | "right";
    sampling?: "nearest" | "area";
    seed?: number;
    tick?: number;
}

export interface Size {
    width: number;
    height: number;
}
"#;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(typescript_type = "FontOptions")]
        pub type FontOptionsArg;
        #[wasm_bindgen(typescript_type = "RenderOptions")]
        pub type RenderOptionsArg;
        #[wasm_bindgen(typescript_type = "Size")]
        pub type SizeArg;
    }

    #[derive(Serialize)]
    struct Size {
        width: f32,
        height: f32,
    }
    use mctext::{
        Font as RustFont, FontOptions, LayoutOptions, RenderOptions, Sampling, Skins as RustSkins,
        TextAlign, Uuid,
    };

    #[wasm_bindgen]
    pub struct Font {
        inner: RustFont,
    }

    #[wasm_bindgen]
    pub struct RenderResult {
        width: u32,
        height: u32,
        data: Vec<u8>,
    }

    #[derive(Deserialize, Default)]
    #[serde(rename_all = "camelCase", default)]
    struct ModernFontOptions {
        uniform: bool,
        japanese_variants: bool,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", default)]
    struct JsRenderOptions {
        scale: f32,
        shadow: bool,
        max_width: Option<f32>,
        align: JsAlign,
        sampling: JsSampling,
        seed: u32,
        tick: u32,
    }

    #[derive(Deserialize, Default, Clone, Copy)]
    #[serde(rename_all = "lowercase")]
    enum JsAlign {
        #[default]
        Left,
        Center,
        Right,
    }

    #[derive(Deserialize, Default, Clone, Copy)]
    #[serde(rename_all = "lowercase")]
    enum JsSampling {
        #[default]
        Nearest,
        Area,
    }

    impl Default for JsRenderOptions {
        fn default() -> Self {
            Self {
                scale: 1.0,
                shadow: true,
                max_width: None,
                align: JsAlign::default(),
                sampling: JsSampling::default(),
                seed: 0,
                tick: 0,
            }
        }
    }

    #[wasm_bindgen]
    impl Font {
        #[cfg(feature = "modern")]
        pub fn modern(options: Option<FontOptionsArg>) -> Result<Font, JsError> {
            let options: ModernFontOptions = from_optional(options)?;
            let font_options = FontOptions {
                uniform: options.uniform,
                japanese_variants: options.japanese_variants,
            };
            load(RustFont::modern_with(font_options))
        }

        #[cfg(feature = "legacy")]
        pub fn legacy() -> Result<Font, JsError> {
            load(RustFont::legacy())
        }

        pub fn measure(&self, text: &MCText) -> Result<SizeArg, JsError> {
            let (width, height) = self.inner.measure(&text.inner);
            serde_wasm_bindgen::to_value(&Size { width, height })
                .map(JsCast::unchecked_into)
                .map_err(|e| JsError::new(&e.to_string()))
        }

        #[wasm_bindgen(js_name = animationPeriod)]
        pub fn animation_period(&self, text: &MCText) -> u32 {
            let layout = self.inner.layout(&text.inner, &LayoutOptions::default());
            self.inner.animation_period(&layout)
        }

        pub fn render(
            &self,
            text: &MCText,
            options: Option<RenderOptionsArg>,
        ) -> Result<RenderResult, JsError> {
            self.render_frame(text, options, None)
        }

        #[wasm_bindgen(js_name = renderWithSkins)]
        pub fn render_with_skins(
            &self,
            text: &MCText,
            skins: &Skins,
            options: Option<RenderOptionsArg>,
        ) -> Result<RenderResult, JsError> {
            self.render_frame(text, options, Some(&skins.inner))
        }
    }

    impl Font {
        fn render_frame(
            &self,
            text: &MCText,
            options: Option<RenderOptionsArg>,
            skins: Option<&RustSkins>,
        ) -> Result<RenderResult, JsError> {
            let options: JsRenderOptions = from_optional(options)?;
            let layout_options = LayoutOptions {
                max_width: options.max_width,
                align: options.align.into(),
                obfuscation_seed: options.seed.into(),
                ..LayoutOptions::default()
            };
            let render_options = RenderOptions {
                scale: options.scale,
                shadow: options.shadow,
                sampling: options.sampling.into(),
                tick: options.tick,
                skins,
            };
            let layout = self.inner.layout(&text.inner, &layout_options);
            let image = self.inner.render_image(&layout, &render_options);
            Ok(RenderResult {
                width: image.width,
                height: image.height,
                data: image.pixels,
            })
        }
    }

    #[wasm_bindgen]
    #[derive(Default)]
    pub struct Skins {
        inner: RustSkins,
    }

    #[wasm_bindgen]
    impl Skins {
        #[wasm_bindgen(constructor)]
        pub fn new() -> Skins {
            Skins::default()
        }

        pub fn add(&mut self, player: &str, png: &[u8]) -> Result<(), JsError> {
            let added = match Uuid::parse(player) {
                Some(id) => self.inner.insert_id(id, png),
                None => self.inner.insert_name(player, png),
            };
            added.map_err(|e| JsError::new(&e.to_string()))
        }
    }

    #[wasm_bindgen]
    impl RenderResult {
        #[wasm_bindgen(getter)]
        pub fn width(&self) -> u32 {
            self.width
        }

        #[wasm_bindgen(getter)]
        pub fn height(&self) -> u32 {
            self.height
        }

        #[wasm_bindgen(getter)]
        pub fn data(&self) -> Vec<u8> {
            self.data.clone()
        }
    }

    impl From<JsAlign> for TextAlign {
        fn from(align: JsAlign) -> Self {
            match align {
                JsAlign::Left => TextAlign::Left,
                JsAlign::Center => TextAlign::Center,
                JsAlign::Right => TextAlign::Right,
            }
        }
    }

    impl From<JsSampling> for Sampling {
        fn from(sampling: JsSampling) -> Self {
            match sampling {
                JsSampling::Nearest => Sampling::Nearest,
                JsSampling::Area => Sampling::Area,
            }
        }
    }

    fn from_optional<T: for<'de> Deserialize<'de> + Default>(
        value: Option<impl Into<JsValue>>,
    ) -> Result<T, JsError> {
        let Some(value) = value.map(Into::into).filter(|v| !v.is_null()) else {
            return Ok(T::default());
        };
        serde_wasm_bindgen::from_value(value).map_err(|e| JsError::new(&e.to_string()))
    }

    fn load(font: Result<RustFont, mctext::AssetError>) -> Result<Font, JsError> {
        font.map(|inner| Font { inner })
            .map_err(|e| JsError::new(&e.to_string()))
    }
}

#[cfg(feature = "font")]
pub use rendering::*;
