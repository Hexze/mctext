use std::cell::RefCell;
use std::rc::Rc;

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

impl Object {
    fn from_text_object(object: &TextObject) -> Option<Self> {
        let sprite = object.sprite().map(|sprite| Object::Sprite {
            atlas: sprite.atlas.clone(),
            sprite: sprite.sprite.clone(),
        });
        let player_head = || {
            object.player_head().map(|head| Object::PlayerHead {
                name: head.profile.name.clone(),
                id: head.profile.id.map(|id| id.to_string()),
                hat: head.hat,
            })
        };
        sprite.or_else(player_head)
    }
}

#[derive(Serialize)]
pub struct Color {
    pub name: Option<&'static str>,
    pub code: Option<char>,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub rgb: [u8; 3],
    pub hex: String,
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
    fn from(color: TextColor) -> Self {
        let named = match color {
            TextColor::Named(named) => Some(named),
            TextColor::Rgb { .. } => None,
        };
        let (r, g, b) = color.rgb();
        Color {
            name: named.map(NamedColor::name),
            code: named.map(NamedColor::code),
            r,
            g,
            b,
            rgb: [r, g, b],
            hex: color.to_hex(),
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
            object: s.object.as_ref().and_then(Object::from_text_object),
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

    pub fn span(&self, text: &str) -> SpanBuilder {
        SpanBuilder::new(self.inner.clone().span(text))
    }

    pub fn sprite(&self, sprite: &str, atlas: Option<String>) -> SpanBuilder {
        SpanBuilder::new(self.inner.clone().sprite(atlas_sprite(sprite, atlas)))
    }

    #[wasm_bindgen(js_name = playerHead)]
    pub fn player_head(&self, player: &str, hat: Option<bool>) -> SpanBuilder {
        SpanBuilder::new(self.inner.clone().player_head(player_head(player, hat)))
    }
}

impl Default for MCText {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen]
pub struct SpanBuilder {
    inner: Rc<RefCell<RustSpanBuilder>>,
}

impl SpanBuilder {
    fn new(inner: RustSpanBuilder) -> Self {
        Self {
            inner: Rc::new(RefCell::new(inner)),
        }
    }

    fn update(&self, change: impl FnOnce(RustSpanBuilder) -> RustSpanBuilder) -> Self {
        let empty = RustMCText::new().span("");
        let changed = change(self.inner.replace(empty));
        self.inner.replace(changed);
        Self {
            inner: self.inner.clone(),
        }
    }
}

#[wasm_bindgen]
impl SpanBuilder {
    pub fn color(&self, color: &str) -> Result<SpanBuilder, JsError> {
        let color = parse_color(color)?;
        Ok(self.update(|builder| builder.color(color)))
    }

    pub fn bold(&self) -> SpanBuilder {
        self.update(|builder| builder.bold())
    }

    pub fn italic(&self) -> SpanBuilder {
        self.update(|builder| builder.italic())
    }

    pub fn underlined(&self) -> SpanBuilder {
        self.update(|builder| builder.underlined())
    }

    pub fn strikethrough(&self) -> SpanBuilder {
        self.update(|builder| builder.strikethrough())
    }

    pub fn obfuscated(&self) -> SpanBuilder {
        self.update(|builder| builder.obfuscated())
    }

    #[wasm_bindgen(js_name = shadowColor)]
    pub fn shadow_color(&self, argb: u32) -> SpanBuilder {
        self.update(|builder| builder.shadow_color(argb))
    }

    pub fn font(&self, id: &str) -> SpanBuilder {
        self.update(|builder| builder.font(id))
    }

    pub fn insertion(&self, text: &str) -> SpanBuilder {
        self.update(|builder| builder.insertion(text))
    }

    #[wasm_bindgen(js_name = clickEvent)]
    pub fn click_event(&self, event: JsValue) -> Result<SpanBuilder, JsError> {
        let event = ClickEvent::parse_json(&event_json(event)?)?;
        Ok(self.update(|builder| builder.click_event(event)))
    }

    #[wasm_bindgen(js_name = hoverEvent)]
    pub fn hover_event(&self, event: JsValue) -> Result<SpanBuilder, JsError> {
        let event = HoverEvent::parse_json(&event_json(event)?)?;
        Ok(self.update(|builder| builder.hover_event(event)))
    }

    pub fn then(&self, text: &str) -> SpanBuilder {
        self.update(|builder| builder.then(text))
    }

    #[wasm_bindgen(js_name = thenSprite)]
    pub fn then_sprite(&self, sprite: &str, atlas: Option<String>) -> SpanBuilder {
        self.update(|builder| builder.then_sprite(atlas_sprite(sprite, atlas)))
    }

    #[wasm_bindgen(js_name = thenPlayerHead)]
    pub fn then_player_head(&self, player: &str, hat: Option<bool>) -> SpanBuilder {
        self.update(|builder| builder.then_player_head(player_head(player, hat)))
    }

    pub fn build(&self) -> MCText {
        MCText {
            inner: self.inner.borrow().clone().build(),
        }
    }
}

#[wasm_bindgen(js_name = stripCodes)]
pub fn strip_codes(text: &str) -> String {
    mctext::strip_codes(text)
}

#[wasm_bindgen(js_name = namedColors)]
pub fn named_colors() -> JsValue {
    let colors = NamedColor::ALL.map(|color| Color::from(TextColor::from(color)));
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

fn parse_color(color: &str) -> Result<TextColor, JsError> {
    TextColor::parse(color).ok_or_else(|| JsError::new(&format!("unknown color: {color:?}")))
}

fn atlas_sprite(sprite: &str, atlas: Option<String>) -> Sprite {
    Sprite::new(atlas.as_deref().unwrap_or(BLOCKS_ATLAS), sprite)
}

fn player_head(player: &str, hat: Option<bool>) -> PlayerHead {
    PlayerHead::new(PlayerProfile::from_name_or_id(player)).with_hat(hat.unwrap_or(true))
}

#[cfg(feature = "font")]
mod rendering {
    use serde::Deserialize;
    use wasm_bindgen::convert::TryFromJsValue;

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
    color?: string;
    seed?: number;
    tick?: number;
    skins?: Skins;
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
        #[wasm_bindgen(method, getter)]
        fn skins(this: &RenderOptionsArg) -> JsValue;
        type SkinsArg;
        #[wasm_bindgen(method, catch, js_name = __share)]
        fn share(this: &SkinsArg) -> Result<JsValue, JsValue>;
        #[wasm_bindgen(typescript_type = "Size")]
        pub type SizeArg;
    }

    #[derive(Serialize)]
    struct Size {
        width: f32,
        height: f32,
    }
    use mctext::{
        Font as RustFont, FontOptions, Pack as RustPack, RenderOptions, Sampling,
        Skins as RustSkins, TextAlign,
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
    struct JsFontOptions {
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
        color: String,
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
                color: NamedColor::White.name().to_string(),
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
            load(RustFont::modern_with(font_options(options)?))
        }

        #[cfg(feature = "legacy")]
        pub fn legacy() -> Result<Font, JsError> {
            load(RustFont::legacy())
        }

        #[wasm_bindgen(js_name = fromPack)]
        pub fn from_pack(pack: &Pack, options: Option<FontOptionsArg>) -> Result<Font, JsError> {
            load(RustFont::from_pack(&pack.inner, font_options(options)?))
        }

        pub fn measure(&self, text: &MCText) -> Result<SizeArg, JsError> {
            let (width, height) = self.inner.measure(&text.inner);
            serde_wasm_bindgen::to_value(&Size { width, height })
                .map(JsCast::unchecked_into)
                .map_err(|e| JsError::new(&e.to_string()))
        }

        #[wasm_bindgen(js_name = animationPeriod)]
        pub fn animation_period(&self, text: &MCText) -> u32 {
            self.inner.animation_period(&text.inner)
        }

        pub fn render(
            &self,
            text: &MCText,
            options: Option<RenderOptionsArg>,
        ) -> Result<RenderResult, JsError> {
            let options = options.filter(|options| !options.is_null());
            let skins = shared_skins(options.as_ref())?;
            let skins = skins.as_ref().map(|skins| skins.borrow());
            let options: JsRenderOptions = from_optional(options)?;
            let options = RenderOptions::default()
                .scale(options.scale)
                .shadow(options.shadow)
                .max_width(options.max_width)
                .align(options.align.into())
                .color(parse_color(&options.color)?)
                .sampling(options.sampling.into())
                .seed(options.seed.into())
                .tick(options.tick)
                .skins(skins.as_deref());
            let image = self.inner.render(&text.inner, &options)?;
            Ok(RenderResult {
                width: image.width,
                height: image.height,
                data: image.pixels,
            })
        }
    }

    #[wasm_bindgen]
    pub struct Pack {
        inner: RustPack,
    }

    #[wasm_bindgen]
    impl Pack {
        #[wasm_bindgen(js_name = fromZip)]
        pub fn from_zip(data: &[u8]) -> Result<Pack, JsError> {
            let inner = RustPack::from_zip(data)?;
            Ok(Pack { inner })
        }

        #[wasm_bindgen(js_name = withLayer)]
        pub fn with_layer(&self, top: &Pack) -> Pack {
            Pack {
                inner: self.inner.clone().with_layer(top.inner.clone()),
            }
        }
    }

    #[wasm_bindgen]
    #[derive(Default)]
    pub struct Skins {
        inner: Rc<RefCell<RustSkins>>,
    }

    #[wasm_bindgen]
    impl Skins {
        #[wasm_bindgen(constructor)]
        pub fn new() -> Skins {
            Skins::default()
        }

        pub fn add(&mut self, player: &str, png: &[u8]) -> Result<(), JsError> {
            Ok(self.inner.borrow_mut().add(player, png)?)
        }

        #[wasm_bindgen(js_name = __share, skip_typescript)]
        pub fn share(&self) -> Skins {
            Skins {
                inner: self.inner.clone(),
            }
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

    fn shared_skins(
        options: Option<&RenderOptionsArg>,
    ) -> Result<Option<Rc<RefCell<RustSkins>>>, JsError> {
        let skins = options.map(RenderOptionsArg::skins);
        let Some(skins) = skins.filter(|skins| !skins.is_null() && !skins.is_undefined()) else {
            return Ok(None);
        };
        let not_skins = || JsError::new("skins must be a Skins");
        let shared = skins
            .unchecked_ref::<SkinsArg>()
            .share()
            .map_err(|_| not_skins())?;
        let shared = Skins::try_from_js_value(shared).map_err(|_| not_skins())?;
        Ok(Some(shared.inner.clone()))
    }

    fn font_options(options: Option<FontOptionsArg>) -> Result<FontOptions, JsError> {
        let options: JsFontOptions = from_optional(options)?;
        Ok(FontOptions::default()
            .uniform(options.uniform)
            .japanese_variants(options.japanese_variants))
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
