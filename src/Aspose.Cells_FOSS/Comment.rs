use super::*;
use std::marker::PhantomData;

/// Represents a worksheet comment (legacy note) anchored to a single cell.
pub struct Comment<'a> {
    pub(crate) owner: VecOwnerPtr<CommentData>,
    pub(crate) index: usize,
    pub(crate) _marker: PhantomData<&'a mut Vec<CommentData>>,
}

impl<'a> Comment<'a> {
    fn owner(&self) -> &Vec<CommentData> {
        self.owner.as_ref()
    }

    fn owner_mut(&mut self) -> &mut Vec<CommentData> {
        self.owner.as_mut()
    }

    fn model(&self) -> &CommentData {
        &self.owner()[self.index]
    }

    fn model_mut(&mut self) -> &mut CommentData {
        let index = self.index;
        &mut self.owner_mut()[index]
    }

    /// Gets the zero-based row index of the annotated cell. Read-only after the comment is added.
    pub fn row(&self) -> u32 {
        self.get_row()
    }

    /// Gets the zero-based row index of the annotated cell. Read-only after the comment is added.
    pub fn get_row(&self) -> u32 {
        self.model().row
    }

    /// Gets the zero-based column index of the annotated cell. Read-only after the comment is added.
    pub fn column(&self) -> u32 {
        self.get_column()
    }

    /// Gets the zero-based column index of the annotated cell. Read-only after the comment is added.
    pub fn get_column(&self) -> u32 {
        self.model().column
    }

    /// Gets the associated value.
    pub fn cell_name(&self) -> String {
        self.get_cell_name()
    }

    /// Gets the associated value.
    pub fn get_cell_name(&self) -> String {
        comment_cell_name(self.model())
    }

    /// Gets the plain-text note content of the comment.
    pub fn note(&self) -> &str {
        self.get_note()
    }

    /// Gets the plain-text note content of the comment.
    pub fn get_note(&self) -> &str {
        &self.model().note
    }

    /// Sets the plain-text note content of the comment.
    pub fn set_note(&mut self, value: impl Into<String>) {
        self.model_mut().note = value.into();
    }

    /// Gets the comment author name.
    pub fn author(&self) -> &str {
        self.get_author()
    }

    /// Gets the comment author name.
    pub fn get_author(&self) -> &str {
        &self.model().author
    }

    /// Sets the comment author name.
    pub fn set_author(&mut self, value: impl Into<String>) {
        self.model_mut().author = value.into();
    }

    /// Gets whether the comment box is always shown (true) or hidden until hover (false).
    pub fn visible(&self) -> bool {
        self.is_visible()
    }

    /// Gets whether the comment box is always shown (true) or hidden until hover (false).
    pub fn is_visible(&self) -> bool {
        self.model().visible
    }

    /// Gets whether the comment box is always shown (true) or hidden until hover (false).
    pub fn get_is_visible(&self) -> bool {
        self.is_visible()
    }

    /// Sets whether the comment box is always shown (true) or hidden until hover (false).
    pub fn set_is_visible(&mut self, value: bool) {
        self.model_mut().visible = value;
    }

    /// Gets a mutable view of this comment's box position and size.
    pub fn get_comment_shape(&mut self) -> CommentShape<'_> {
        CommentShape {
            model: self.model_mut(),
        }
    }

    /// Gets a mutable view of this comment's box position and size.
    pub fn comment_shape(&mut self) -> CommentShape<'_> {
        self.get_comment_shape()
    }

    /// Gets the comment box width in pixels (96 pixels per inch).
    pub fn width(&self) -> f64 {
        self.get_width()
    }

    /// Gets the comment box width in pixels (96 pixels per inch).
    pub fn get_width(&self) -> f64 {
        self.model().width
    }

    /// Sets the comment box width in pixels. Must be finite and positive.
    pub fn set_width(&mut self, value: f64) -> Result<(), CellsError> {
        self.get_comment_shape().set_width(value)
    }

    /// Gets the comment box height in pixels (96 pixels per inch).
    pub fn height(&self) -> f64 {
        self.get_height()
    }

    /// Gets the comment box height in pixels (96 pixels per inch).
    pub fn get_height(&self) -> f64 {
        self.model().height
    }

    /// Sets the comment box height in pixels. Must be finite and positive.
    pub fn set_height(&mut self, value: f64) -> Result<(), CellsError> {
        self.get_comment_shape().set_height(value)
    }

    /// Gets the comment box width in centimeters.
    pub fn width_cm(&self) -> f64 {
        self.get_width_cm()
    }

    /// Gets the comment box width in centimeters.
    pub fn get_width_cm(&self) -> f64 {
        self.get_width_inch() * 2.54
    }

    /// Sets the comment box width in centimeters. Must be finite and positive.
    pub fn set_width_cm(&mut self, value: f64) -> Result<(), CellsError> {
        self.set_width_inch(value / 2.54)
    }

    /// Gets the comment box height in centimeters.
    pub fn height_cm(&self) -> f64 {
        self.get_height_cm()
    }

    /// Gets the comment box height in centimeters.
    pub fn get_height_cm(&self) -> f64 {
        self.get_height_inch() * 2.54
    }

    /// Sets the comment box height in centimeters. Must be finite and positive.
    pub fn set_height_cm(&mut self, value: f64) -> Result<(), CellsError> {
        self.set_height_inch(value / 2.54)
    }

    /// Gets the comment box width in inches.
    pub fn width_inch(&self) -> f64 {
        self.get_width_inch()
    }

    /// Gets the comment box width in inches.
    pub fn get_width_inch(&self) -> f64 {
        self.get_width() / 96.0
    }

    /// Sets the comment box width in inches. Must be finite and positive.
    pub fn set_width_inch(&mut self, value: f64) -> Result<(), CellsError> {
        self.set_width(value * 96.0)
    }

    /// Gets the comment box height in inches.
    pub fn height_inch(&self) -> f64 {
        self.get_height_inch()
    }

    /// Gets the comment box height in inches.
    pub fn get_height_inch(&self) -> f64 {
        self.get_height() / 96.0
    }

    /// Sets the comment box height in inches. Must be finite and positive.
    pub fn set_height_inch(&mut self, value: f64) -> Result<(), CellsError> {
        self.set_height(value * 96.0)
    }

    /// Deletes this item from its owning collection.
    pub fn delete(&mut self) {
        let index = self.index;
        self.owner_mut().remove(index);
    }
}
