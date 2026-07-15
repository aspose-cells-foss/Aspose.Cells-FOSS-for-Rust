use super::*;
use std::marker::PhantomData;

/// Represents collection of drawing objects (shapes) on a worksheet.
pub struct ShapeCollection<'a> {
    pub(crate) worksheet: WorksheetPtr,
    pub(crate) _marker: PhantomData<&'a mut Worksheet>,
}

impl<'a> ShapeCollection<'a> {
    fn owner(&self) -> &Vec<ShapeData> {
        &self.worksheet.as_ref().shapes
    }

    fn owner_mut(&mut self) -> &mut Vec<ShapeData> {
        &mut self.worksheet.as_mut().shapes
    }

    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.owner().len()
    }

    /// Gets the number of items.
    pub fn get_count(&self) -> usize {
        self.count()
    }

    /// Adds a new shape to the worksheet and returns its zero-based index.
    pub fn add(
        &mut self,
        upper_left_row: i32,
        upper_left_column: i32,
        lower_right_row: i32,
        lower_right_column: i32,
        shape_type: AutoShapeType,
    ) -> Result<usize, CellsError> {
        if upper_left_row < 0 {
            return Err(CellsError::InvalidInput(
                "Shape upper-left row must be non-negative.".to_string(),
            ));
        }
        if upper_left_column < 0 {
            return Err(CellsError::InvalidInput(
                "Shape upper-left column must be non-negative.".to_string(),
            ));
        }
        if lower_right_row < upper_left_row {
            return Err(CellsError::InvalidInput(
                "Shape lower-right row must be >= upper-left row.".to_string(),
            ));
        }
        if lower_right_column < upper_left_column {
            return Err(CellsError::InvalidInput(
                "Shape lower-right column must be >= upper-left column.".to_string(),
            ));
        }

        let index = self.owner().len();
        self.owner_mut().push(ShapeData {
            upper_left_row: upper_left_row as u32,
            upper_left_column: upper_left_column as u32,
            lower_right_row: lower_right_row as u32,
            lower_right_column: lower_right_column as u32,
            shape_type: shape_type.clone(),
            name: format!("Shape {}", index + 1),
        });
        Ok(index)
    }

    /// Gets the item from the collection.
    pub fn get(&mut self, index: usize) -> Option<Shape<'_>> {
        if index >= self.owner().len() {
            return None;
        }
        Some(Shape {
            owner: VecOwnerPtr::from_mut(self.owner_mut()),
            index,
            _marker: PhantomData,
        })
    }

    /// Gets the item from the collection.
    pub fn item(&mut self, index: usize) -> Option<Shape<'_>> {
        self.get(index)
    }

    /// Removes an item.
    pub fn remove_at(&mut self, index: usize) -> Result<(), CellsError> {
        if index >= self.owner().len() {
            return Err(CellsError::IndexOutOfRange(
                "Shape index was out of range.".to_string(),
            ));
        }
        self.owner_mut().remove(index);
        Ok(())
    }

    /// Clears the current state.
    pub fn clear(&mut self) {
        self.owner_mut().clear();
    }
}
