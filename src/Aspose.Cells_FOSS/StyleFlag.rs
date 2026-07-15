#[derive(Default, Clone, PartialEq)]
/// Represents flags which indicate applied formatting properties.
pub struct StyleFlag {
    pub alignments: bool,
    pub all: bool,
    pub borders: bool,
    pub bottom_border: bool,
    pub cell_shading: bool,
    pub diagonal_down_border: bool,
    pub diagonal_up_border: bool,
    pub font: bool,
    pub font_bold: bool,
    pub font_color: bool,
    pub font_italic: bool,
    pub font_name: bool,
    pub font_size: bool,
    pub font_strike: bool,
    pub font_underline: bool,
    pub horizontal_alignment: bool,
    pub hidden: bool,
    pub indent: bool,
    pub left_border: bool,
    pub locked: bool,
    pub number_format: bool,
    pub quote_prefix: bool,
    pub right_border: bool,
    pub rotation: bool,
    pub shrink_to_fit: bool,
    pub text_direction: bool,
    pub top_border: bool,
    pub vertical_alignment: bool,
    pub wrap_text: bool,
}

impl StyleFlag {
    /// Initializes a new instance.
    pub fn new() -> Self {
        Self::default()
    }

    /// Gets the associated value.
    pub fn get_alignments(&self) -> bool {
        self.alignments
    }
    /// Sets the associated value.
    pub fn set_alignments(&mut self, value: bool) {
        self.alignments = value;
    }
    /// Gets the associated value.
    pub fn get_all(&self) -> bool {
        self.all
    }
    /// Sets the associated value.
    pub fn set_all(&mut self, value: bool) {
        self.all = value;
    }
    /// Gets the associated value.
    pub fn get_borders(&self) -> bool {
        self.borders
    }
    /// Sets the associated value.
    pub fn set_borders(&mut self, value: bool) {
        self.borders = value;
    }
    /// Gets the associated value.
    pub fn get_bottom_border(&self) -> bool {
        self.bottom_border
    }
    /// Sets the associated value.
    pub fn set_bottom_border(&mut self, value: bool) {
        self.bottom_border = value;
    }
    /// Gets the associated value.
    pub fn get_cell_shading(&self) -> bool {
        self.cell_shading
    }
    /// Sets the associated value.
    pub fn set_cell_shading(&mut self, value: bool) {
        self.cell_shading = value;
    }
    /// Gets the associated value.
    pub fn get_diagonal_down_border(&self) -> bool {
        self.diagonal_down_border
    }
    /// Sets the associated value.
    pub fn set_diagonal_down_border(&mut self, value: bool) {
        self.diagonal_down_border = value;
    }
    /// Gets the associated value.
    pub fn get_diagonal_up_border(&self) -> bool {
        self.diagonal_up_border
    }
    /// Sets the associated value.
    pub fn set_diagonal_up_border(&mut self, value: bool) {
        self.diagonal_up_border = value;
    }
    /// Gets the associated value.
    pub fn get_font(&self) -> bool {
        self.font
    }
    /// Sets the associated value.
    pub fn set_font(&mut self, value: bool) {
        self.font = value;
    }
    /// Gets the associated value.
    pub fn get_font_bold(&self) -> bool {
        self.font_bold
    }
    /// Sets the associated value.
    pub fn set_font_bold(&mut self, value: bool) {
        self.font_bold = value;
    }
    /// Gets the associated value.
    pub fn get_font_color(&self) -> bool {
        self.font_color
    }
    /// Sets the associated value.
    pub fn set_font_color(&mut self, value: bool) {
        self.font_color = value;
    }
    /// Gets the associated value.
    pub fn get_font_italic(&self) -> bool {
        self.font_italic
    }
    /// Sets the associated value.
    pub fn set_font_italic(&mut self, value: bool) {
        self.font_italic = value;
    }
    /// Gets the associated value.
    pub fn get_font_name(&self) -> bool {
        self.font_name
    }
    /// Sets the associated value.
    pub fn set_font_name(&mut self, value: bool) {
        self.font_name = value;
    }
    /// Gets the associated value.
    pub fn get_font_size(&self) -> bool {
        self.font_size
    }
    /// Sets the associated value.
    pub fn set_font_size(&mut self, value: bool) {
        self.font_size = value;
    }
    /// Gets the associated value.
    pub fn get_font_strike(&self) -> bool {
        self.font_strike
    }
    /// Sets the associated value.
    pub fn set_font_strike(&mut self, value: bool) {
        self.font_strike = value;
    }
    /// Gets the associated value.
    pub fn get_font_underline(&self) -> bool {
        self.font_underline
    }
    /// Sets the associated value.
    pub fn set_font_underline(&mut self, value: bool) {
        self.font_underline = value;
    }
    /// Gets the associated value.
    pub fn get_horizontal_alignment(&self) -> bool {
        self.horizontal_alignment
    }
    /// Sets the associated value.
    pub fn set_horizontal_alignment(&mut self, value: bool) {
        self.horizontal_alignment = value;
    }
    /// Gets the associated value.
    pub fn get_hidden(&self) -> bool {
        self.hidden
    }
    /// Sets the associated value.
    pub fn set_hidden(&mut self, value: bool) {
        self.hidden = value;
    }
    /// Gets the associated value.
    pub fn get_indent(&self) -> bool {
        self.indent
    }
    /// Sets the associated value.
    pub fn set_indent(&mut self, value: bool) {
        self.indent = value;
    }
    /// Gets the associated value.
    pub fn get_left_border(&self) -> bool {
        self.left_border
    }
    /// Sets the associated value.
    pub fn set_left_border(&mut self, value: bool) {
        self.left_border = value;
    }
    /// Gets the associated value.
    pub fn get_locked(&self) -> bool {
        self.locked
    }
    /// Sets the associated value.
    pub fn set_locked(&mut self, value: bool) {
        self.locked = value;
    }
    /// Gets the associated value.
    pub fn get_number_format(&self) -> bool {
        self.number_format
    }
    /// Sets the associated value.
    pub fn set_number_format(&mut self, value: bool) {
        self.number_format = value;
    }
    /// Gets the associated value.
    pub fn get_quote_prefix(&self) -> bool {
        self.quote_prefix
    }
    /// Sets the associated value.
    pub fn set_quote_prefix(&mut self, value: bool) {
        self.quote_prefix = value;
    }
    /// Gets the associated value.
    pub fn get_right_border(&self) -> bool {
        self.right_border
    }
    /// Sets the associated value.
    pub fn set_right_border(&mut self, value: bool) {
        self.right_border = value;
    }
    /// Gets the associated value.
    pub fn get_rotation(&self) -> bool {
        self.rotation
    }
    /// Sets the associated value.
    pub fn set_rotation(&mut self, value: bool) {
        self.rotation = value;
    }
    /// Gets the associated value.
    pub fn get_shrink_to_fit(&self) -> bool {
        self.shrink_to_fit
    }
    /// Sets the associated value.
    pub fn set_shrink_to_fit(&mut self, value: bool) {
        self.shrink_to_fit = value;
    }
    /// Gets the associated value.
    pub fn get_text_direction(&self) -> bool {
        self.text_direction
    }
    /// Sets the associated value.
    pub fn set_text_direction(&mut self, value: bool) {
        self.text_direction = value;
    }
    /// Gets the associated value.
    pub fn get_top_border(&self) -> bool {
        self.top_border
    }
    /// Sets the associated value.
    pub fn set_top_border(&mut self, value: bool) {
        self.top_border = value;
    }
    /// Gets the associated value.
    pub fn get_vertical_alignment(&self) -> bool {
        self.vertical_alignment
    }
    /// Sets the associated value.
    pub fn set_vertical_alignment(&mut self, value: bool) {
        self.vertical_alignment = value;
    }
    /// Gets the associated value.
    pub fn get_wrap_text(&self) -> bool {
        self.wrap_text
    }
    /// Sets the associated value.
    pub fn set_wrap_text(&mut self, value: bool) {
        self.wrap_text = value;
    }
}
