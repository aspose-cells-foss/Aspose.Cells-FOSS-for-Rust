use super::{Borders, FillPattern, Font, HorizontalAlignment, NumberFormat, VerticalAlignment};
use crate::CellsError;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
/// Represents a mutable cell style facade that can be applied to one or more cells.
pub struct Fill {
    pub pattern: FillPattern,
    pub foreground_color: Option<String>,
    pub background_color: Option<String>,
}

impl Fill {
    /// Initializes a new instance.
    pub fn new() -> Self {
        Self::default()
    }

    /// Gets the fill pattern.
    pub fn get_pattern(&self) -> FillPattern {
        self.pattern
    }

    /// Sets the fill pattern.
    pub fn set_pattern(&mut self, value: FillPattern) {
        self.pattern = value;
    }

    /// Gets the fill foreground color.
    pub fn get_foreground_color(&self) -> Option<&str> {
        self.foreground_color.as_deref()
    }

    /// Sets the fill foreground color.
    pub fn set_foreground_color(&mut self, value: impl Into<String>) {
        self.foreground_color = Some(value.into());
    }

    /// Clears foreground color.
    pub fn clear_foreground_color(&mut self) {
        self.foreground_color = None;
    }

    /// Gets the fill background color.
    pub fn get_background_color(&self) -> Option<&str> {
        self.background_color.as_deref()
    }

    /// Sets the fill background color.
    pub fn set_background_color(&mut self, value: impl Into<String>) {
        self.background_color = Some(value.into());
    }

    /// Clears background color.
    pub fn clear_background_color(&mut self) {
        self.background_color = None;
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
/// Represents a mutable cell style facade that can be applied to one or more cells.
pub struct CellStyle {
    pub number: i32,
    pub custom: Option<String>,
    pub number_format: Option<String>,
    pub horizontal_alignment: Option<HorizontalAlignment>,
    pub vertical_alignment: Option<VerticalAlignment>,
    pub wrap_text: bool,
    pub indent_level: u8,
    pub text_rotation: u16,
    pub shrink_to_fit: bool,
    pub reading_order: u8,
    pub relative_indent: i32,
    pub pattern: FillPattern,
    pub background_color: Option<String>,
    pub font: Font,
    pub fill_color: Option<String>,
    pub borders: Borders,
    pub is_locked: bool,
    pub is_hidden: bool,
    pub quote_prefix: bool,
}

impl Default for CellStyle {
    fn default() -> Self {
        Self {
            number: 0,
            custom: None,
            number_format: None,
            horizontal_alignment: None,
            vertical_alignment: None,
            wrap_text: false,
            indent_level: 0,
            text_rotation: 0,
            shrink_to_fit: false,
            reading_order: 0,
            relative_indent: 0,
            pattern: FillPattern::None,
            background_color: None,
            font: Font::new(),
            fill_color: None,
            borders: Borders::default(),
            is_locked: true,
            is_hidden: false,
            quote_prefix: false,
        }
    }
}

impl CellStyle {
    /// Initializes a new instance.
    pub fn new() -> Self {
        Self::default()
    }

    /// Copies data from another style object.
    pub fn copy(&mut self, source: &CellStyle) {
        self.copy_from(source);
    }

    /// Copies all style values from another style instance.
    pub fn copy_from(&mut self, source: &CellStyle) {
        self.number = source.number;
        self.custom = source.custom.clone();
        self.number_format = source.number_format.clone();
        self.horizontal_alignment = source.horizontal_alignment;
        self.vertical_alignment = source.vertical_alignment;
        self.wrap_text = source.wrap_text;
        self.indent_level = source.indent_level;
        self.text_rotation = source.text_rotation;
        self.shrink_to_fit = source.shrink_to_fit;
        self.reading_order = source.reading_order;
        self.relative_indent = source.relative_indent;
        self.pattern = source.pattern;
        self.background_color = source.background_color.clone();
        self.font = source.font.clone();
        self.fill_color = source.fill_color.clone();
        self.borders.copy_from(&source.borders);
        self.is_locked = source.is_locked;
        self.is_hidden = source.is_hidden;
        self.quote_prefix = source.quote_prefix;
    }

    /// Gets the resolved number format string.
    pub fn get_number_format(&self) -> Option<&str> {
        self.number_format.as_deref().or(self.custom.as_deref())
    }

    /// Sets the resolved number format string.
    pub fn set_number_format(&mut self, value: impl Into<String>) {
        let value = value.into();
        let trimmed = value.trim();
        if trimmed.is_empty() {
            self.clear_number_format();
            return;
        }

        if let Some(built_in_id) = NumberFormat::get_built_in_format_id(trimmed.to_string()) {
            self.number = built_in_id;
            self.custom = None;
            self.number_format = Some(NumberFormat::resolve_format_code(
                built_in_id,
                String::new(),
            ));
            return;
        }

        self.number = 0;
        self.custom = Some(trimmed.to_string());
        self.number_format = Some(trimmed.to_string());
    }

    /// Clears number format.
    pub fn clear_number_format(&mut self) {
        self.number = 0;
        self.custom = None;
        self.number_format = None;
    }

    /// Gets the numeric format identifier.
    pub fn get_number(&self) -> i32 {
        if self
            .custom
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
        {
            return 0;
        }

        if self.number != 0 {
            return self.number;
        }

        self.number_format
            .as_ref()
            .and_then(|value| NumberFormat::get_built_in_format_id(value.clone()))
            .unwrap_or(0)
    }

    /// Sets the numeric format identifier.
    pub fn set_number(&mut self, value: i32) {
        self.number = value;
        self.custom = None;
        self.number_format = Some(NumberFormat::resolve_format_code(value, String::new()));
    }

    /// Gets the custom number format code.
    pub fn get_custom(&self) -> Option<&str> {
        if let Some(custom) = self.custom.as_deref() {
            return Some(custom);
        }

        self.number_format.as_deref().and_then(|value| {
            if NumberFormat::is_built_in_format(value.to_string()) {
                None
            } else {
                Some(value)
            }
        })
    }

    /// Sets the custom number format code.
    pub fn set_custom(&mut self, value: impl Into<String>) {
        let value = value.into();
        let trimmed = value.trim();
        if trimmed.is_empty() {
            self.custom = None;
            self.number = 0;
            self.number_format = None;
            return;
        }

        self.custom = Some(trimmed.to_string());
        self.number = 0;
        self.number_format = Some(trimmed.to_string());
    }

    /// Gets the horizontal alignment.
    pub fn get_horizontal_alignment(&self) -> Option<HorizontalAlignment> {
        self.horizontal_alignment
    }

    /// Sets the horizontal alignment.
    pub fn set_horizontal_alignment(&mut self, value: HorizontalAlignment) {
        self.horizontal_alignment = Some(value);
    }

    /// Clears horizontal alignment.
    pub fn clear_horizontal_alignment(&mut self) {
        self.horizontal_alignment = None;
    }

    /// Gets the vertical alignment.
    pub fn get_vertical_alignment(&self) -> Option<VerticalAlignment> {
        self.vertical_alignment
    }

    /// Sets the vertical alignment.
    pub fn set_vertical_alignment(&mut self, value: VerticalAlignment) {
        self.vertical_alignment = Some(value);
    }

    /// Clears vertical alignment.
    pub fn clear_vertical_alignment(&mut self) {
        self.vertical_alignment = None;
    }

    /// Gets the associated value.
    pub fn get_is_text_wrapped(&self) -> bool {
        self.wrap_text
    }

    /// Sets the associated value.
    pub fn set_is_text_wrapped(&mut self, value: bool) {
        self.wrap_text = value;
    }

    /// Gets the indentation level.
    pub fn get_indent_level(&self) -> u8 {
        self.indent_level
    }

    /// Sets the indentation level.
    pub fn set_indent_level(&mut self, value: u8) {
        self.indent_level = value;
    }

    /// Gets the text rotation.
    pub fn get_text_rotation(&self) -> u16 {
        self.text_rotation
    }

    /// Sets the text rotation.
    pub fn set_text_rotation(&mut self, value: u16) -> Result<(), CellsError> {
        if !(value <= 180 || value == 255) {
            return Err(CellsError::InvalidInput(
                "TextRotation must be between 0 and 180, or 255 for vertical text.".to_string(),
            ));
        }
        self.text_rotation = value;
        Ok(())
    }

    /// Gets whether the cell content shrinks to fit.
    pub fn get_shrink_to_fit(&self) -> bool {
        self.shrink_to_fit
    }

    /// Sets whether the cell content shrinks to fit.
    pub fn set_shrink_to_fit(&mut self, value: bool) {
        self.shrink_to_fit = value;
    }

    /// Gets the reading order.
    pub fn get_reading_order(&self) -> u8 {
        self.reading_order
    }

    /// Sets the reading order.
    pub fn set_reading_order(&mut self, value: u8) -> Result<(), CellsError> {
        if value > 2 {
            return Err(CellsError::InvalidInput(
                "ReadingOrder must be 0, 1, or 2.".to_string(),
            ));
        }
        self.reading_order = value;
        Ok(())
    }

    /// Gets the relative indent.
    pub fn get_relative_indent(&self) -> i32 {
        self.relative_indent
    }

    /// Sets the relative indent.
    pub fn set_relative_indent(&mut self, value: i32) {
        self.relative_indent = value;
    }

    /// Gets whether the cell is locked when worksheet protection is enabled.
    pub fn get_is_locked(&self) -> bool {
        self.is_locked
    }

    /// Sets whether the cell is locked when worksheet protection is enabled.
    pub fn set_is_locked(&mut self, value: bool) {
        self.is_locked = value;
    }

    /// Gets whether the cell formula is hidden when worksheet protection is enabled.
    pub fn get_is_hidden(&self) -> bool {
        self.is_hidden
    }

    /// Sets whether the cell formula is hidden when worksheet protection is enabled.
    pub fn set_is_hidden(&mut self, value: bool) {
        self.is_hidden = value;
    }

    /// Gets whether the cell value starts with a single quote mark.
    pub fn get_quote_prefix(&self) -> bool {
        self.quote_prefix
    }

    /// Sets whether the cell value starts with a single quote mark.
    pub fn set_quote_prefix(&mut self, value: bool) {
        self.quote_prefix = value;
    }

    /// Gets the font settings. Borrows, so that `style.get_font().set_size(..)`
    /// fails to compile instead of silently mutating a temporary copy; use
    /// [`Self::get_font_mut`] to change the font, or `.clone()` for a detached copy.
    pub fn font(&self) -> &Font {
        &self.font
    }

    /// Gets the font settings.
    pub fn get_font(&self) -> &Font {
        self.font()
    }

    /// Gets mutable font settings, so that font properties can be changed in
    /// place: `style.get_font_mut().set_size(14.0)`.
    pub fn get_font_mut(&mut self) -> &mut Font {
        &mut self.font
    }

    /// Sets the font settings.
    pub fn set_font(&mut self, font: Font) {
        self.font = font;
    }

    /// Gets the associated value.
    pub fn fill(&self) -> Fill {
        Fill {
            pattern: self.pattern,
            foreground_color: self.fill_color.clone(),
            background_color: self.background_color.clone(),
        }
    }

    /// Gets the associated value.
    pub fn get_fill(&self) -> Fill {
        self.fill()
    }

    /// Sets the associated value.
    pub fn set_fill(&mut self, fill: Fill) {
        self.pattern = fill.pattern;
        self.fill_color = fill.foreground_color;
        self.background_color = fill.background_color;
    }

    /// Gets border settings. Borrows, so that `style.get_borders().top_mut()..`
    /// fails to compile instead of silently mutating a temporary copy; use
    /// [`Self::get_borders_mut`] to change borders, or `.clone()` for a detached copy.
    pub fn borders(&self) -> &Borders {
        &self.borders
    }

    /// Gets border settings.
    pub fn get_borders(&self) -> &Borders {
        self.borders()
    }

    /// Gets mutable border settings, so that borders can be changed in place:
    /// `style.get_borders_mut().top_mut().set_color("FFFF0000")`.
    pub fn get_borders_mut(&mut self) -> &mut Borders {
        &mut self.borders
    }

    /// Sets border settings.
    pub fn set_borders(&mut self, borders: Borders) {
        self.borders = borders;
    }
}

pub type Style = CellStyle;
