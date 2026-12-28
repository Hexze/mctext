use ::mctext::{
    BLOCKS_ATLAS, ClickEvent, HoverEvent, MCText as RustMCText, NamedColor, ParseError, PlayerHead,
    PlayerProfile, Span as RustSpan, SpanBuilder as RustSpanBuilder, Sprite, Style as RustStyle,
    TextColor, TextObject,
};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyModule;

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
    fn hex(&self) -> String {
        self.inner.to_hex()
    }

    fn __repr__(&self) -> String {
        match self.inner {
            TextColor::Named(n) => format!("Color(name='{}')", n.name()),
            TextColor::Rgb { r, g, b } => format!("Color(r={}, g={}, b={})", r, g, b),
        }
    }
}

#[pyclass(name = "Sprite", frozen, get_all, eq)]
#[derive(PartialEq)]
pub struct SpriteObject {
    atlas: String,
    sprite: String,
}

#[pymethods]
impl SpriteObject {
    fn __repr__(&self) -> String {
        format!("Sprite(atlas='{}', sprite='{}')", self.atlas, self.sprite)
    }
}

#[pyclass(name = "PlayerHead", frozen, get_all, eq)]
#[derive(PartialEq)]
pub struct PlayerHeadObject {
    name: Option<String>,
    id: Option<String>,
    hat: bool,
}

#[pymethods]
impl PlayerHeadObject {
    fn __repr__(&self) -> String {
        let quoted = |value: &Option<String>| match value {
            Some(value) => format!("'{value}'"),
            None => "None".to_string(),
        };
        let hat = if self.hat { "True" } else { "False" };
        format!(
            "PlayerHead(name={}, id={}, hat={hat})",
            quoted(&self.name),
            quoted(&self.id)
        )
    }
}

#[pyclass]
#[derive(Clone)]
pub struct Span {
    #[pyo3(get)]
    text: String,
    color: Option<Color>,
    style: Style,
    object: Option<TextObject>,
    #[pyo3(get)]
    font: Option<String>,
    #[pyo3(get)]
    insertion: Option<String>,
    #[pyo3(get)]
    shadow_color: Option<u32>,
    click_event: Option<String>,
    hover_event: Option<String>,
}

#[pymethods]
impl Span {
    #[getter]
    fn color(&self) -> Option<Color> {
        self.color.clone()
    }

    #[getter]
    fn click_event(&self, py: Python<'_>) -> PyResult<Option<PyObject>> {
        self.click_event
            .as_deref()
            .map(|json| json_to_python(py, json))
            .transpose()
    }

    #[getter]
    fn hover_event(&self, py: Python<'_>) -> PyResult<Option<PyObject>> {
        self.hover_event
            .as_deref()
            .map(|json| json_to_python(py, json))
            .transpose()
    }

    #[getter]
    fn object(&self, py: Python<'_>) -> PyResult<Option<PyObject>> {
        self.object
            .as_ref()
            .and_then(|object| object_to_python(py, object).transpose())
            .transpose()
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
            object: s.object.clone(),
            font: s.font.clone(),
            insertion: s.insertion.clone(),
            shadow_color: s.shadow_color,
            click_event: s.click_event.as_ref().map(ClickEvent::to_json),
            hover_event: s.hover_event.as_deref().map(HoverEvent::to_json),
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
            .map_err(value_error)
    }

    fn plain_text(&self) -> String {
        self.inner.plain_text()
    }

    fn to_legacy(&self) -> PyResult<String> {
        self.inner
            .to_legacy()
            .map_err(|e| PyValueError::new_err(e.to_string()))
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
        SpanBuilder::new(slf.inner.clone().span(text))
    }

    #[pyo3(signature = (sprite, atlas = BLOCKS_ATLAS))]
    fn sprite(slf: PyRef<'_, Self>, sprite: &str, atlas: &str) -> SpanBuilder {
        SpanBuilder::new(slf.inner.clone().sprite(Sprite::new(atlas, sprite)))
    }

    #[pyo3(signature = (player, hat = true))]
    fn player_head(slf: PyRef<'_, Self>, player: &str, hat: bool) -> SpanBuilder {
        SpanBuilder::new(slf.inner.clone().player_head(player_head(player, hat)))
    }
}

#[pyclass]
pub struct SpanBuilder {
    inner: Option<RustSpanBuilder>,
}

impl SpanBuilder {
    fn new(inner: RustSpanBuilder) -> Self {
        Self { inner: Some(inner) }
    }

    fn update(
        mut slf: PyRefMut<'_, Self>,
        change: impl FnOnce(RustSpanBuilder) -> RustSpanBuilder,
    ) -> PyRefMut<'_, Self> {
        slf.inner = slf.inner.take().map(change);
        slf
    }
}

#[pymethods]
impl SpanBuilder {
    fn color<'py>(slf: PyRefMut<'py, Self>, color: &str) -> PyResult<PyRefMut<'py, Self>> {
        let color = parse_color(color)?;
        Ok(Self::update(slf, |builder| builder.color(color)))
    }

    fn bold(slf: PyRefMut<'_, Self>) -> PyRefMut<'_, Self> {
        Self::update(slf, |builder| builder.bold())
    }

    fn italic(slf: PyRefMut<'_, Self>) -> PyRefMut<'_, Self> {
        Self::update(slf, |builder| builder.italic())
    }

    fn underlined(slf: PyRefMut<'_, Self>) -> PyRefMut<'_, Self> {
        Self::update(slf, |builder| builder.underlined())
    }

    fn strikethrough(slf: PyRefMut<'_, Self>) -> PyRefMut<'_, Self> {
        Self::update(slf, |builder| builder.strikethrough())
    }

    fn obfuscated(slf: PyRefMut<'_, Self>) -> PyRefMut<'_, Self> {
        Self::update(slf, |builder| builder.obfuscated())
    }

    fn shadow_color(slf: PyRefMut<'_, Self>, argb: u32) -> PyRefMut<'_, Self> {
        Self::update(slf, |builder| builder.shadow_color(argb))
    }

    fn font<'py>(slf: PyRefMut<'py, Self>, id: &str) -> PyRefMut<'py, Self> {
        Self::update(slf, |builder| builder.font(id))
    }

    fn insertion<'py>(slf: PyRefMut<'py, Self>, text: &str) -> PyRefMut<'py, Self> {
        Self::update(slf, |builder| builder.insertion(text))
    }

    fn click_event<'py>(
        slf: PyRefMut<'py, Self>,
        event: &Bound<'py, PyAny>,
    ) -> PyResult<PyRefMut<'py, Self>> {
        let event = ClickEvent::parse_json(&python_to_json(event)?).map_err(value_error)?;
        Ok(Self::update(slf, |builder| builder.click_event(event)))
    }

    fn hover_event<'py>(
        slf: PyRefMut<'py, Self>,
        event: &Bound<'py, PyAny>,
    ) -> PyResult<PyRefMut<'py, Self>> {
        let event = HoverEvent::parse_json(&python_to_json(event)?).map_err(value_error)?;
        Ok(Self::update(slf, |builder| builder.hover_event(event)))
    }

    #[pyo3(name = "then")]
    fn then_span<'py>(slf: PyRefMut<'py, Self>, text: &str) -> PyRefMut<'py, Self> {
        Self::update(slf, |builder| builder.then(text))
    }

    #[pyo3(signature = (sprite, atlas = BLOCKS_ATLAS))]
    fn then_sprite<'py>(
        slf: PyRefMut<'py, Self>,
        sprite: &str,
        atlas: &str,
    ) -> PyRefMut<'py, Self> {
        Self::update(slf, |builder| {
            builder.then_sprite(Sprite::new(atlas, sprite))
        })
    }

    #[pyo3(signature = (player, hat = true))]
    fn then_player_head<'py>(
        slf: PyRefMut<'py, Self>,
        player: &str,
        hat: bool,
    ) -> PyRefMut<'py, Self> {
        Self::update(slf, |builder| {
            builder.then_player_head(player_head(player, hat))
        })
    }

    fn build(&self) -> MCText {
        MCText {
            inner: self
                .inner
                .clone()
                .map(RustSpanBuilder::build)
                .unwrap_or_default(),
        }
    }
}

#[pyfunction]
fn strip_codes(text: &str) -> String {
    ::mctext::strip_codes(text)
}

#[pyfunction]
fn named_colors() -> Vec<Color> {
    NamedColor::ALL
        .into_iter()
        .map(|color| Color {
            inner: color.into(),
        })
        .collect()
}

#[cfg(feature = "font")]
mod rendering {
    use super::*;
    use ::mctext::{
        Font as RustFont, FontOptions, Pack as RustPack, RenderOptions, Sampling,
        Skins as RustSkins, TextAlign, TextImage,
    };
    use pyo3::exceptions::PyRuntimeError;

    #[pyclass(frozen)]
    pub struct Font {
        inner: RustFont,
    }

    #[pyclass(frozen)]
    pub struct Pack {
        inner: RustPack,
    }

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
        #[pyo3(signature = (uniform = false, japanese_variants = false))]
        fn modern(uniform: bool, japanese_variants: bool) -> PyResult<Self> {
            let options = FontOptions::default()
                .uniform(uniform)
                .japanese_variants(japanese_variants);
            load(RustFont::modern_with(options))
        }

        #[cfg(feature = "legacy")]
        #[staticmethod]
        fn legacy() -> PyResult<Self> {
            load(RustFont::legacy())
        }

        #[staticmethod]
        #[pyo3(signature = (pack, uniform = false, japanese_variants = false))]
        fn from_pack(pack: &Pack, uniform: bool, japanese_variants: bool) -> PyResult<Self> {
            let options = FontOptions::default()
                .uniform(uniform)
                .japanese_variants(japanese_variants);
            RustFont::from_pack(&pack.inner, options)
                .map(|inner| Self { inner })
                .map_err(|e| PyValueError::new_err(e.to_string()))
        }

        fn measure(&self, text: &MCText) -> (f32, f32) {
            self.inner.measure(&text.inner)
        }

        fn animation_period(&self, text: &MCText) -> u32 {
            self.inner.animation_period(&text.inner)
        }

        #[pyo3(signature = (
            text,
            scale = 1.0,
            shadow = true,
            max_width = None,
            align = "left",
            color = "white",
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
            color: &str,
            sampling: &str,
            seed: u64,
            tick: u32,
            skins: Option<PyRef<'_, Skins>>,
        ) -> PyResult<RenderResult> {
            let options = RenderOptions::default()
                .scale(scale)
                .shadow(shadow)
                .max_width(max_width)
                .align(parse_align(align)?)
                .color(parse_color(color)?)
                .sampling(parse_sampling(sampling)?)
                .seed(seed)
                .tick(tick)
                .skins(skins.as_ref().map(|skins| &skins.inner));
            self.inner
                .render(&text.inner, &options)
                .map(RenderResult::from)
                .map_err(|e| PyValueError::new_err(e.to_string()))
        }
    }

    #[pymethods]
    impl Pack {
        #[staticmethod]
        fn from_zip(data: &[u8]) -> PyResult<Self> {
            RustPack::from_zip(data)
                .map(|inner| Self { inner })
                .map_err(|e| PyValueError::new_err(e.to_string()))
        }

        fn with_layer(&self, top: &Pack) -> Self {
            Self {
                inner: self.inner.clone().with_layer(top.inner.clone()),
            }
        }
    }

    #[pymethods]
    impl Skins {
        #[new]
        fn new() -> Self {
            Self::default()
        }

        fn add(&mut self, player: &str, png: &[u8]) -> PyResult<()> {
            self.inner
                .add(player, png)
                .map_err(|e| PyValueError::new_err(e.to_string()))
        }
    }

    #[pymethods]
    impl RenderResult {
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
        m.add_class::<Pack>()?;
        m.add_class::<RenderResult>()?;
        m.add_class::<Skins>()?;
        Ok(())
    }
}

fn json_to_python(py: Python<'_>, json: &str) -> PyResult<PyObject> {
    let loads = PyModule::import(py, "json")?.getattr("loads")?;
    Ok(loads.call1((json,))?.unbind())
}

fn python_to_json(value: &Bound<'_, PyAny>) -> PyResult<String> {
    let dumps = PyModule::import(value.py(), "json")?.getattr("dumps")?;
    dumps.call1((value,))?.extract()
}

fn object_to_python(py: Python<'_>, object: &TextObject) -> PyResult<Option<PyObject>> {
    if let Some(sprite) = object.sprite() {
        let sprite = SpriteObject {
            atlas: sprite.atlas.clone(),
            sprite: sprite.sprite.clone(),
        };
        return Ok(Some(Py::new(py, sprite)?.into_any()));
    }
    let Some(head) = object.player_head() else {
        return Ok(None);
    };
    let head = PlayerHeadObject {
        name: head.profile.name.clone(),
        id: head.profile.id.map(|id| id.to_string()),
        hat: head.hat,
    };
    Ok(Some(Py::new(py, head)?.into_any()))
}

fn parse_color(color: &str) -> PyResult<TextColor> {
    TextColor::parse(color)
        .ok_or_else(|| PyValueError::new_err(format!("unknown color: {color:?}")))
}

fn value_error(error: ParseError) -> PyErr {
    PyValueError::new_err(error.to_string())
}

fn player_head(player: &str, hat: bool) -> PlayerHead {
    PlayerHead::new(PlayerProfile::from_name_or_id(player)).with_hat(hat)
}

#[pymodule]
fn mctext(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<MCText>()?;
    m.add_class::<SpanBuilder>()?;
    m.add_class::<Span>()?;
    m.add_class::<SpriteObject>()?;
    m.add_class::<PlayerHeadObject>()?;
    m.add_class::<Color>()?;
    m.add_class::<Style>()?;
    m.add_function(wrap_pyfunction!(strip_codes, m)?)?;
    m.add_function(wrap_pyfunction!(named_colors, m)?)?;

    #[cfg(feature = "font")]
    rendering::register(m)?;

    Ok(())
}
