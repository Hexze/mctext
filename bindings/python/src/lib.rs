use ::mctext::{
    BLOCKS_ATLAS, MCText as RustMCText, NamedColor, PlayerHead, PlayerProfile, Span as RustSpan,
    SpanBuilder as RustSpanBuilder, Sprite, Style as RustStyle, TextColor, TextObject, Uuid,
};
use pyo3::prelude::*;

#[pyclass]
#[derive(Clone)]
pub struct Style {
    #[pyo3(get)]
    bold: bool,
    #[pyo3(get)]
    italic: bool,
    #[pyo3(get)]
    underlined: bool,
    #[pyo3(get)]
    strikethrough: bool,
    #[pyo3(get)]
    obfuscated: bool,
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

#[pymethods]
impl Style {
    fn __repr__(&self) -> String {
        format!(
            "Style(bold={}, italic={}, underlined={}, strikethrough={}, obfuscated={})",
            self.bold, self.italic, self.underlined, self.strikethrough, self.obfuscated
        )
    }
}

#[pyclass]
#[derive(Clone)]
pub struct Color {
    inner: TextColor,
}

#[pymethods]
impl Color {
    #[getter]
    fn r(&self) -> u8 {
        self.inner.rgb().0
    }

    #[getter]
    fn g(&self) -> u8 {
        self.inner.rgb().1
    }

    #[getter]
    fn b(&self) -> u8 {
        self.inner.rgb().2
    }

    #[getter]
    fn rgb(&self) -> (u8, u8, u8) {
        self.inner.rgb()
    }

    #[getter]
    fn name(&self) -> Option<String> {
        match self.inner {
            TextColor::Named(n) => Some(n.name().to_string()),
            TextColor::Rgb { .. } => None,
        }
    }

    #[getter]
    fn code(&self) -> Option<char> {
        match self.inner {
            TextColor::Named(n) => Some(n.code()),
            TextColor::Rgb { .. } => None,
        }
    }

    #[getter]
    fn is_named(&self) -> bool {
        matches!(self.inner, TextColor::Named(_))
    }

    fn to_hex(&self) -> String {
        self.inner.to_hex()
    }

    fn __repr__(&self) -> String {
        match self.inner {
            TextColor::Named(n) => format!("Color(name='{}')", n.name()),
            TextColor::Rgb { r, g, b } => format!("Color(r={}, g={}, b={})", r, g, b),
        }
    }
}

#[pyclass]
#[derive(Clone)]
pub struct Span {
    #[pyo3(get)]
    text: String,
    color: Option<Color>,
    style: Style,
    /// `(atlas, sprite)` for an inline sprite.
    #[pyo3(get)]
    sprite: Option<(String, String)>,
    /// The player's name, or else their UUID, for an inline player head.
    #[pyo3(get)]
    player: Option<String>,
}

#[pymethods]
impl Span {
    #[getter]
    fn color(&self) -> Option<Color> {
        self.color.clone()
    }

    #[getter]
    fn style(&self) -> Style {
        self.style.clone()
    }

    fn __repr__(&self) -> String {
        format!(
            "Span(text='{}', color={:?}, style={:?})",
            self.text,
            self.color.as_ref().map(|c| c.__repr__()),
            self.style.__repr__()
        )
    }
}

impl From<&RustSpan> for Span {
    fn from(s: &RustSpan) -> Self {
        Span {
            text: s.text.clone(),
            color: s.color.map(|c| Color { inner: c }),
            style: Style::from(&s.style),
            sprite: s
                .object
                .as_ref()
                .and_then(TextObject::sprite)
                .map(|sprite| (sprite.atlas.clone(), sprite.sprite.clone())),
            player: s
                .object
                .as_ref()
                .and_then(TextObject::player_head)
                .and_then(|head| {
                    let profile = &head.profile;
                    profile.name.clone().or(profile.id.map(|id| id.to_string()))
                }),
        }
    }
}

#[pyclass]
pub struct MCText {
    inner: RustMCText,
}

#[pymethods]
impl MCText {
    #[new]
    fn new() -> Self {
        Self {
            inner: RustMCText::new(),
        }
    }

    #[staticmethod]
    fn parse(text: &str) -> Self {
        Self {
            inner: RustMCText::parse(text),
        }
    }

    #[staticmethod]
    fn parse_json(json: &str) -> PyResult<Self> {
        RustMCText::parse_json(json)
            .map(|inner| Self { inner })
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    }

    fn plain_text(&self) -> String {
        self.inner.plain_text()
    }

    fn to_legacy(&self) -> PyResult<String> {
        self.inner
            .to_legacy()
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    }

    fn to_json(&self) -> String {
        self.inner.to_json()
    }

    fn spans(&self) -> Vec<Span> {
        self.inner.spans().iter().map(Span::from).collect()
    }

    fn __repr__(&self) -> String {
        format!("MCText('{}')", self.inner.plain_text())
    }

    fn __str__(&self) -> String {
        self.inner.plain_text()
    }

    fn __len__(&self) -> usize {
        self.inner.plain_text().chars().count()
    }

    fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    fn __add__(&self, other: &MCText) -> MCText {
        MCText {
            inner: self.inner.clone() + other.inner.clone(),
        }
    }

    fn span(slf: PyRef<'_, Self>, text: &str) -> SpanBuilder {
        SpanBuilder {
            inner: Some(slf.inner.clone().span(text)),
        }
    }

    /// Starts a span drawing a texture from an atlas.
    #[pyo3(signature = (sprite, atlas = BLOCKS_ATLAS))]
    fn sprite(slf: PyRef<'_, Self>, sprite: &str, atlas: &str) -> SpanBuilder {
        SpanBuilder {
            inner: Some(slf.inner.clone().sprite(Sprite::new(atlas, sprite))),
        }
    }

    /// Starts a span drawing the face of the player with this name or UUID.
    #[pyo3(signature = (player, hat = true))]
    fn player_head(slf: PyRef<'_, Self>, player: &str, hat: bool) -> SpanBuilder {
        SpanBuilder {
            inner: Some(slf.inner.clone().player_head(player_head(player, hat))),
        }
    }
}

#[pyclass]
pub struct SpanBuilder {
    inner: Option<RustSpanBuilder>,
}

#[pymethods]
impl SpanBuilder {
    fn color(&mut self, color: &str) -> PyResult<SpanBuilder> {
        let parsed = TextColor::parse(color).ok_or_else(|| {
            pyo3::exceptions::PyValueError::new_err(format!("unknown color: {color:?}"))
        })?;
        Ok(SpanBuilder {
            inner: self.inner.take().map(|b| b.color(parsed)),
        })
    }

    fn bold(&mut self) -> SpanBuilder {
        SpanBuilder {
            inner: self.inner.take().map(|b| b.bold()),
        }
    }

    fn italic(&mut self) -> SpanBuilder {
        SpanBuilder {
            inner: self.inner.take().map(|b| b.italic()),
        }
    }

    fn underlined(&mut self) -> SpanBuilder {
        SpanBuilder {
            inner: self.inner.take().map(|b| b.underlined()),
        }
    }

    fn strikethrough(&mut self) -> SpanBuilder {
        SpanBuilder {
            inner: self.inner.take().map(|b| b.strikethrough()),
        }
    }

    fn obfuscated(&mut self) -> SpanBuilder {
        SpanBuilder {
            inner: self.inner.take().map(|b| b.obfuscated()),
        }
    }

    #[pyo3(name = "then")]
    fn then_span(&mut self, text: &str) -> SpanBuilder {
        SpanBuilder {
            inner: self.inner.take().map(|b| b.then(text)),
        }
    }

    #[pyo3(signature = (sprite, atlas = BLOCKS_ATLAS))]
    fn then_sprite(&mut self, sprite: &str, atlas: &str) -> SpanBuilder {
        SpanBuilder {
            inner: self
                .inner
                .take()
                .map(|b| b.then_sprite(Sprite::new(atlas, sprite))),
        }
    }

    #[pyo3(signature = (player, hat = true))]
    fn then_player_head(&mut self, player: &str, hat: bool) -> SpanBuilder {
        SpanBuilder {
            inner: self
                .inner
                .take()
                .map(|b| b.then_player_head(player_head(player, hat))),
        }
    }

    fn build(&mut self) -> MCText {
        MCText {
            inner: self.inner.take().map(|b| b.build()).unwrap_or_default(),
        }
    }
}

#[pyfunction]
fn strip_codes(text: &str) -> String {
    ::mctext::strip_codes(text)
}

#[pyfunction]
fn named_colors() -> Vec<(String, char, (u8, u8, u8))> {
    NamedColor::ALL
        .iter()
        .map(|c| (c.name().to_string(), c.code(), c.rgb()))
        .collect()
}

#[cfg(feature = "font")]
mod rendering {
    use super::*;
    use ::mctext::{
        Font as RustFont, FontOptions, LayoutOptions, RenderOptions, Sampling, Skins as RustSkins,
        TextAlign, TextImage,
    };
    use pyo3::exceptions::{PyRuntimeError, PyValueError};

    #[pyclass(frozen)]
    pub struct Font {
        inner: RustFont,
    }

    /// Player skins for heads, by name or UUID; reuse one across renders.
    #[pyclass]
    #[derive(Default)]
    pub struct Skins {
        inner: RustSkins,
    }

    #[pyclass(frozen)]
    pub struct RenderResult {
        #[pyo3(get)]
        width: u32,
        #[pyo3(get)]
        height: u32,
        data: Vec<u8>,
    }

    #[pymethods]
    impl Font {
        #[cfg(feature = "modern")]
        #[staticmethod]
        #[pyo3(signature = (id = "minecraft:default", uniform = false, japanese_variants = false))]
        fn modern(id: &str, uniform: bool, japanese_variants: bool) -> PyResult<Self> {
            let options = FontOptions {
                uniform,
                japanese_variants,
            };
            load(RustFont::modern_with(id, options))
        }

        #[cfg(feature = "legacy")]
        #[staticmethod]
        fn legacy() -> PyResult<Self> {
            load(RustFont::legacy())
        }

        /// Width and height in text units, as the game measures them.
        fn measure(&self, text: &MCText) -> (f32, f32) {
            self.inner.measure(&text.inner)
        }

        /// Game ticks before every sprite in `text` is back where it started; 1 when nothing
        /// animates. Render ticks 0 up to this for one loop of an animation.
        fn animation_period(&self, text: &MCText) -> u32 {
            let layout = self.inner.layout(&text.inner, &LayoutOptions::default());
            self.inner.animation_period(&layout)
        }

        #[pyo3(signature = (
            text,
            scale = 1.0,
            shadow = true,
            max_width = None,
            align = "left",
            sampling = "nearest",
            seed = 0,
            tick = 0,
            skins = None,
        ))]
        #[allow(clippy::too_many_arguments)]
        fn render(
            &self,
            text: &MCText,
            scale: f32,
            shadow: bool,
            max_width: Option<f32>,
            align: &str,
            sampling: &str,
            seed: u64,
            tick: u32,
            skins: Option<PyRef<'_, Skins>>,
        ) -> PyResult<RenderResult> {
            let layout_options = LayoutOptions {
                max_width,
                align: parse_align(align)?,
                obfuscation_seed: seed,
                ..LayoutOptions::default()
            };
            let render_options = RenderOptions {
                scale,
                shadow,
                sampling: parse_sampling(sampling)?,
                tick,
                skins: skins.as_ref().map(|skins| &skins.inner),
            };
            let layout = self.inner.layout(&text.inner, &layout_options);
            Ok(self.inner.render_image(&layout, &render_options).into())
        }
    }

    #[pymethods]
    impl Skins {
        #[new]
        fn new() -> Self {
            Self::default()
        }

        /// Adds a skin PNG for the player with this name or UUID.
        fn add(&mut self, player: &str, png: &[u8]) -> PyResult<()> {
            let added = match Uuid::parse(player) {
                Some(id) => self.inner.insert_id(id, png),
                None => self.inner.insert_name(player, png),
            };
            added.map_err(|e| PyValueError::new_err(e.to_string()))
        }
    }

    #[pymethods]
    impl RenderResult {
        /// RGBA pixels, row by row from the top left.
        #[getter]
        fn data(&self) -> &[u8] {
            &self.data
        }
    }

    impl From<TextImage> for RenderResult {
        fn from(image: TextImage) -> Self {
            Self {
                width: image.width,
                height: image.height,
                data: image.pixels,
            }
        }
    }

    fn load(font: Result<RustFont, ::mctext::AssetError>) -> PyResult<Font> {
        font.map(|inner| Font { inner })
            .map_err(|e| PyRuntimeError::new_err(e.to_string()))
    }

    fn parse_align(align: &str) -> PyResult<TextAlign> {
        match align {
            "left" => Ok(TextAlign::Left),
            "center" => Ok(TextAlign::Center),
            "right" => Ok(TextAlign::Right),
            other => Err(PyValueError::new_err(format!("unknown align: {other:?}"))),
        }
    }

    fn parse_sampling(sampling: &str) -> PyResult<Sampling> {
        match sampling {
            "nearest" => Ok(Sampling::Nearest),
            "area" => Ok(Sampling::Area),
            other => Err(PyValueError::new_err(format!(
                "unknown sampling: {other:?}"
            ))),
        }
    }

    pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
        m.add_class::<Font>()?;
        m.add_class::<RenderResult>()?;
        m.add_class::<Skins>()?;
        Ok(())
    }
}

fn player_head(player: &str, hat: bool) -> PlayerHead {
    PlayerHead {
        profile: PlayerProfile::from_name_or_id(player),
        hat,
    }
}

#[pymodule]
fn mctext(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<MCText>()?;
    m.add_class::<SpanBuilder>()?;
    m.add_class::<Span>()?;
    m.add_class::<Color>()?;
    m.add_class::<Style>()?;
    m.add_function(wrap_pyfunction!(strip_codes, m)?)?;
    m.add_function(wrap_pyfunction!(named_colors, m)?)?;

    #[cfg(feature = "font")]
    rendering::register(m)?;

    Ok(())
}
