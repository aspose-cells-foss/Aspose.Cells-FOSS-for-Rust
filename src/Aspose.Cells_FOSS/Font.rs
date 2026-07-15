use super::FontUnderlineType;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
/// Represents font.
pub struct Font {
    pub name: String,
    pub(crate) size: FontSize,
    pub underline: FontUnderlineType,
    pub is_bold: bool,
    pub is_italic: bool,
    pub is_strikeout: bool,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Copy, Default)]
/// Font size in points. Crate-internal newtype: it only exists so `Font` and
/// `CellStyle` can derive `Eq`/`Hash` for style deduplication, which bare `f64`
/// cannot. Font sizes cross the public API as `f64`.
pub(crate) struct FontSize(pub(crate) f64);

impl PartialEq for FontSize {
    fn eq(&self, other: &Self) -> bool {
        self.0.to_bits() == other.0.to_bits()
    }
}

impl Eq for FontSize {}

impl std::hash::Hash for FontSize {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.to_bits().hash(state);
    }
}

impl Font {
    /// Initializes a new instance.
    pub fn new() -> Self {
        Self {
            name: "Calibri".to_string(),
            size: FontSize(11.0),
            underline: FontUnderlineType::None,
            is_bold: false,
            is_italic: false,
            is_strikeout: false,
            color: None,
        }
    }

    /// Gets the name.
    pub fn get_name(&self) -> &str {
        &self.name
    }

    /// Sets the name.
    pub fn set_name(&mut self, value: impl Into<String>) {
        self.name = value.into();
    }

    /// Gets the size.
    pub fn get_size(&self) -> f64 {
        self.size.0
    }

    /// Sets the size.
    pub fn set_size(&mut self, value: f64) {
        self.size = FontSize(value);
    }

    /// Gets the font size. Aspose-compatible property name.
    pub fn get_double_size(&self) -> f64 {
        self.get_size()
    }

    /// Sets the font size. Aspose-compatible property name.
    pub fn set_double_size(&mut self, value: f64) {
        self.set_size(value);
    }

    /// Gets the font underline type.
    pub fn get_underline(&self) -> FontUnderlineType {
        self.underline
    }

    /// Sets the font underline type.
    pub fn set_underline(&mut self, value: FontUnderlineType) {
        self.underline = value;
    }

    /// Gets a value indicating whether bold. Aspose-compatible property name.
    pub fn get_is_bold(&self) -> bool {
        self.is_bold
    }

    /// Sets a value indicating whether bold. Aspose-compatible property name.
    pub fn set_is_bold(&mut self, value: bool) {
        self.is_bold = value;
    }

    /// Gets a value indicating whether italic. Aspose-compatible property name.
    pub fn get_is_italic(&self) -> bool {
        self.is_italic
    }

    /// Sets a value indicating whether italic. Aspose-compatible property name.
    pub fn set_is_italic(&mut self, value: bool) {
        self.is_italic = value;
    }

    /// Gets a value indicating whether single strikeout. Aspose-compatible property name.
    pub fn get_is_strikeout(&self) -> bool {
        self.is_strikeout
    }

    /// Sets a value indicating whether single strikeout. Aspose-compatible property name.
    pub fn set_is_strikeout(&mut self, value: bool) {
        self.is_strikeout = value;
    }

    /// Gets the color.
    pub fn get_color(&self) -> Option<&str> {
        self.color.as_deref()
    }

    /// Sets the color.
    pub fn set_color(&mut self, value: impl Into<String>) {
        self.color = Some(value.into());
    }

    /// Clears color.
    pub fn clear_color(&mut self) {
        self.color = None;
    }
}

impl Default for Font {
    fn default() -> Self {
        Self::new()
    }
}
