use super::*;
use std::marker::PhantomData;

/// Represents a drawing object (auto shape) anchored to a worksheet.
pub struct Shape<'a> {
    pub(crate) owner: VecOwnerPtr<ShapeData>,
    pub(crate) index: usize,
    pub(crate) _marker: PhantomData<&'a mut Vec<ShapeData>>,
}

impl<'a> Shape<'a> {
    fn owner(&self) -> &Vec<ShapeData> {
        self.owner.as_ref()
    }

    fn owner_mut(&mut self) -> &mut Vec<ShapeData> {
        self.owner.as_mut()
    }

    fn model(&self) -> &ShapeData {
        &self.owner()[self.index]
    }

    fn model_mut(&mut self) -> &mut ShapeData {
        let index = self.index;
        &mut self.owner_mut()[index]
    }

    /// Gets the zero-based row index of the upper-left anchor cell.
    pub fn upper_left_row(&self) -> u32 {
        self.get_upper_left_row()
    }

    /// Gets the zero-based row index of the upper-left anchor cell.
    pub fn get_upper_left_row(&self) -> u32 {
        self.model().upper_left_row
    }

    /// Sets the zero-based row index of the upper-left anchor cell.
    pub fn set_upper_left_row(&mut self, value: u32) -> Result<(), CellsError> {
        let lower_right_row = self.model().lower_right_row;
        if value > lower_right_row {
            return Err(CellsError::InvalidInput(
                "Shape upper-left row must be <= lower-right row.".to_string(),
            ));
        }
        self.model_mut().upper_left_row = value;
        Ok(())
    }

    /// Gets the zero-based column index of the upper-left anchor cell.
    pub fn upper_left_column(&self) -> u32 {
        self.get_upper_left_column()
    }

    /// Gets the zero-based column index of the upper-left anchor cell.
    pub fn get_upper_left_column(&self) -> u32 {
        self.model().upper_left_column
    }

    /// Sets the zero-based column index of the upper-left anchor cell.
    pub fn set_upper_left_column(&mut self, value: u32) -> Result<(), CellsError> {
        let lower_right_column = self.model().lower_right_column;
        if value > lower_right_column {
            return Err(CellsError::InvalidInput(
                "Shape upper-left column must be <= lower-right column.".to_string(),
            ));
        }
        self.model_mut().upper_left_column = value;
        Ok(())
    }

    /// Gets the zero-based row index of the lower-right anchor cell.
    pub fn lower_right_row(&self) -> u32 {
        self.get_lower_right_row()
    }

    /// Gets the zero-based row index of the lower-right anchor cell.
    pub fn get_lower_right_row(&self) -> u32 {
        self.model().lower_right_row
    }

    /// Sets the zero-based row index of the lower-right anchor cell.
    pub fn set_lower_right_row(&mut self, value: u32) -> Result<(), CellsError> {
        let upper_left_row = self.model().upper_left_row;
        if value < upper_left_row {
            return Err(CellsError::InvalidInput(
                "Shape lower-right row must be >= upper-left row.".to_string(),
            ));
        }
        self.model_mut().lower_right_row = value;
        Ok(())
    }

    /// Gets the zero-based column index of the lower-right anchor cell.
    pub fn lower_right_column(&self) -> u32 {
        self.get_lower_right_column()
    }

    /// Gets the zero-based column index of the lower-right anchor cell.
    pub fn get_lower_right_column(&self) -> u32 {
        self.model().lower_right_column
    }

    /// Sets the zero-based column index of the lower-right anchor cell.
    pub fn set_lower_right_column(&mut self, value: u32) -> Result<(), CellsError> {
        let upper_left_column = self.model().upper_left_column;
        if value < upper_left_column {
            return Err(CellsError::InvalidInput(
                "Shape lower-right column must be >= upper-left column.".to_string(),
            ));
        }
        self.model_mut().lower_right_column = value;
        Ok(())
    }

    /// Gets the shape type.
    pub fn auto_shape_type(&self) -> AutoShapeType {
        self.get_auto_shape_type()
    }

    /// Gets the shape type.
    pub fn get_auto_shape_type(&self) -> AutoShapeType {
        self.model().shape_type.clone()
    }

    /// Sets the shape type.
    pub fn set_auto_shape_type(&mut self, value: AutoShapeType) {
        self.model_mut().shape_type = value;
    }

    /// Gets the display name of the shape.
    pub fn name(&self) -> &str {
        self.get_name()
    }

    /// Gets the display name of the shape.
    pub fn get_name(&self) -> &str {
        &self.model().name
    }

    /// Sets the display name of the shape.
    pub fn set_name(&mut self, value: impl Into<String>) {
        self.model_mut().name = value.into();
    }

    /// Deletes this item from its owning collection.
    pub fn delete(&mut self) {
        let index = self.index;
        self.owner_mut().remove(index);
    }

    /// Converts an auto shape type to its DrawingML geometry name.
    pub fn auto_shape_type_to_geometry(shape_type: AutoShapeType) -> String {
        auto_shape_type_to_geometry(shape_type).to_string()
    }

    /// Converts a DrawingML geometry name to an auto shape type.
    pub fn geometry_to_auto_shape_type(prst: String) -> AutoShapeType {
        geometry_to_auto_shape_type(&prst)
    }
}
