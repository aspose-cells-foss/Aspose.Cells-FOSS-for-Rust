use super::BorderStyleType;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
/// Represents border.
pub enum BorderLineStyle {
    #[default]
    None,
    Thin,
    Dotted,
    Dashed,
    Hair,
    Medium,
    MediumDashed,
    MediumDashDot,
    DashDot,
    DashDotDot,
    MediumDashDotDot,
    Double,
    SlantedDashDot,
    Thick,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
/// Represents border.
pub struct Border {
    pub line_style: BorderLineStyle,
    pub color: Option<String>,
}

impl Border {
    /// Initializes a new instance.
    pub fn new() -> Self {
        Self::default()
    }

    /// Gets the associated value.
    pub fn line_style_type(&self) -> BorderStyleType {
        self.line_style.into()
    }

    /// Gets the associated value.
    pub fn get_line_style_type(&self) -> BorderStyleType {
        self.line_style_type()
    }

    /// Gets the line style.
    pub fn get_line_style(&self) -> BorderLineStyle {
        self.line_style
    }

    /// Sets the associated value.
    pub fn set_line_style_type(&mut self, value: BorderStyleType) {
        self.line_style = value.into();
    }

    /// Sets the line style.
    pub fn set_line_style(&mut self, value: BorderLineStyle) {
        self.line_style = value;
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

    /// Copies border values from another border instance.
    pub fn copy_from(&mut self, source: &Border) {
        self.line_style = source.line_style;
        self.color = source.color.clone();
    }
}
