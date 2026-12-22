use super::*;

/// A borrowed view of a comment box's position and size.
///
/// Corresponds to `Aspose.Cells.Drawing.CommentShape`. Position is measured in
/// pixels from the worksheet's top-left corner; moving the box does not change
/// the cell to which the comment belongs.
pub struct CommentShape<'a> {
    pub(crate) model: &'a mut CommentData,
}

impl CommentShape<'_> {
    /// Gets the horizontal offset from the worksheet's left border, in pixels.
    pub fn left_to_corner(&self) -> i32 {
        self.get_left_to_corner()
    }

    /// Gets the horizontal offset from the worksheet's left border, in pixels.
    pub fn get_left_to_corner(&self) -> i32 {
        self.model.left_to_corner.round() as i32
    }

    /// Sets the horizontal offset from the worksheet's left border, in pixels.
    pub fn set_left_to_corner(&mut self, value: i32) -> Result<(), CellsError> {
        if value < 0 {
            return Err(CellsError::InvalidInput(
                "Comment left-to-corner offset must be non-negative.".to_string(),
            ));
        }
        self.model.left_to_corner = f64::from(value);
        Ok(())
    }

    /// Gets the vertical offset from the worksheet's top border, in pixels.
    pub fn top_to_corner(&self) -> i32 {
        self.get_top_to_corner()
    }

    /// Gets the vertical offset from the worksheet's top border, in pixels.
    pub fn get_top_to_corner(&self) -> i32 {
        self.model.top_to_corner.round() as i32
    }

    /// Sets the vertical offset from the worksheet's top border, in pixels.
    pub fn set_top_to_corner(&mut self, value: i32) -> Result<(), CellsError> {
        if value < 0 {
            return Err(CellsError::InvalidInput(
                "Comment top-to-corner offset must be non-negative.".to_string(),
            ));
        }
        self.model.top_to_corner = f64::from(value);
        Ok(())
    }

    /// Gets the comment box width in pixels (96 pixels per inch).
    pub fn width(&self) -> f64 {
        self.get_width()
    }

    /// Gets the comment box width in pixels (96 pixels per inch).
    pub fn get_width(&self) -> f64 {
        self.model.width
    }

    /// Sets the width in pixels. The value must be finite and positive.
    pub fn set_width(&mut self, value: f64) -> Result<(), CellsError> {
        if !value.is_finite() || value <= 0.0 {
            return Err(CellsError::InvalidInput(
                "Comment width must be finite and positive.".to_string(),
            ));
        }
        self.model.width = value;
        Ok(())
    }

    /// Gets the comment box height in pixels (96 pixels per inch).
    pub fn height(&self) -> f64 {
        self.get_height()
    }

    /// Gets the comment box height in pixels (96 pixels per inch).
    pub fn get_height(&self) -> f64 {
        self.model.height
    }

    /// Sets the height in pixels. The value must be finite and positive.
    pub fn set_height(&mut self, value: f64) -> Result<(), CellsError> {
        if !value.is_finite() || value <= 0.0 {
            return Err(CellsError::InvalidInput(
                "Comment height must be finite and positive.".to_string(),
            ));
        }
        self.model.height = value;
        Ok(())
    }
}
