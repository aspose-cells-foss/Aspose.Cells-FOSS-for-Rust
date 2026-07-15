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

    /// Gets the comment box width in pixels. Must be at least 1.
    pub fn width(&self) -> f64 {
        self.get_width()
    }

    /// Gets the comment box width in pixels. Must be at least 1.
    pub fn get_width(&self) -> f64 {
        self.model().width
    }

    /// Sets the comment box width in pixels. Must be at least 1.
    pub fn set_width(&mut self, value: f64) -> Result<(), CellsError> {
        if value <= 0.0 {
            return Err(CellsError::InvalidInput(
                "Comment width must be positive.".to_string(),
            ));
        }
        self.model_mut().width = value;
        Ok(())
    }

    /// Gets the comment box height in pixels. Must be at least 1.
    pub fn height(&self) -> f64 {
        self.get_height()
    }

    /// Gets the comment box height in pixels. Must be at least 1.
    pub fn get_height(&self) -> f64 {
        self.model().height
    }

    /// Sets the comment box height in pixels. Must be at least 1.
    pub fn set_height(&mut self, value: f64) -> Result<(), CellsError> {
        if value <= 0.0 {
            return Err(CellsError::InvalidInput(
                "Comment height must be positive.".to_string(),
            ));
        }
        self.model_mut().height = value;
        Ok(())
    }

    /// Deletes this item from its owning collection.
    pub fn delete(&mut self) {
        let index = self.index;
        self.owner_mut().remove(index);
    }
}
