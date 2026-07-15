use super::*;
use std::marker::PhantomData;

/// Represents collection of pictures anchored to a worksheet.
pub struct PictureCollection<'a> {
    pub(crate) worksheet: WorksheetPtr,
    pub(crate) _marker: PhantomData<&'a mut Worksheet>,
}

impl<'a> PictureCollection<'a> {
    fn owner(&self) -> &Vec<PictureData> {
        &self.worksheet.as_ref().pictures
    }

    fn owner_mut(&mut self) -> &mut Vec<PictureData> {
        &mut self.worksheet.as_mut().pictures
    }

    fn validate_anchor(
        upper_left_row: i32,
        upper_left_column: i32,
        lower_right_row: i32,
        lower_right_column: i32,
    ) -> Result<(), CellsError> {
        if upper_left_row < 0 {
            return Err(CellsError::InvalidInput(
                "Picture upper-left row must be non-negative.".to_string(),
            ));
        }
        if upper_left_column < 0 {
            return Err(CellsError::InvalidInput(
                "Picture upper-left column must be non-negative.".to_string(),
            ));
        }
        if lower_right_row < upper_left_row {
            return Err(CellsError::InvalidInput(
                "Picture lower-right row must be >= upper-left row.".to_string(),
            ));
        }
        if lower_right_column < upper_left_column {
            return Err(CellsError::InvalidInput(
                "Picture lower-right column must be >= upper-left column.".to_string(),
            ));
        }
        Ok(())
    }

    fn create_model(
        &self,
        upper_left_row: i32,
        upper_left_column: i32,
        lower_right_row: i32,
        lower_right_column: i32,
        image_data: Vec<u8>,
    ) -> Result<PictureData, CellsError> {
        Self::validate_anchor(
            upper_left_row,
            upper_left_column,
            lower_right_row,
            lower_right_column,
        )?;
        if image_data.is_empty() {
            return Err(CellsError::InvalidInput(
                "Picture image data must be non-empty.".to_string(),
            ));
        }

        let extension = detect_picture_extension(&image_data);
        let index = self.owner().len();
        Ok(PictureData {
            upper_left_row: upper_left_row as u32,
            upper_left_column: upper_left_column as u32,
            lower_right_row: lower_right_row as u32,
            lower_right_column: lower_right_column as u32,
            data: image_data,
            extension,
            name: format!("Picture {}", index + 1),
        })
    }

    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.owner().len()
    }

    /// Gets the number of items.
    pub fn get_count(&self) -> usize {
        self.count()
    }

    /// Adds a picture to the worksheet from a file path and returns its index.
    pub fn add(
        &mut self,
        upper_left_row: i32,
        upper_left_column: i32,
        lower_right_row: i32,
        lower_right_column: i32,
        image_data: Vec<u8>,
    ) -> Result<usize, CellsError> {
        self.add_from_bytes(
            upper_left_row,
            upper_left_column,
            lower_right_row,
            lower_right_column,
            &image_data,
        )
    }

    /// Adds an item.
    pub fn add_from_bytes(
        &mut self,
        upper_left_row: i32,
        upper_left_column: i32,
        lower_right_row: i32,
        lower_right_column: i32,
        image_data: &[u8],
    ) -> Result<usize, CellsError> {
        let model = self.create_model(
            upper_left_row,
            upper_left_column,
            lower_right_row,
            lower_right_column,
            image_data.to_vec(),
        )?;
        let index = self.owner().len();
        self.owner_mut().push(model);
        Ok(index)
    }

    /// Adds a picture from a reader and returns its zero-based index.
    pub fn add_from_reader<R: Read>(
        &mut self,
        upper_left_row: i32,
        upper_left_column: i32,
        lower_right_row: i32,
        lower_right_column: i32,
        mut reader: R,
    ) -> Result<usize, CellsError> {
        let mut image_data = Vec::new();
        reader.read_to_end(&mut image_data).map_err(|error| {
            CellsError::Io(format!("Picture image stream should be readable: {error}"))
        })?;
        let model = self.create_model(
            upper_left_row,
            upper_left_column,
            lower_right_row,
            lower_right_column,
            image_data,
        )?;
        let index = self.owner().len();
        self.owner_mut().push(model);
        Ok(index)
    }

    /// Adds an item.
    pub fn add_from_file(
        &mut self,
        upper_left_row: i32,
        upper_left_column: i32,
        lower_right_row: i32,
        lower_right_column: i32,
        path: impl AsRef<Path>,
    ) -> Result<usize, CellsError> {
        let path = path.as_ref();
        let image_data = std::fs::read(path).map_err(|error| {
            CellsError::Io(format!(
                "Picture image file should be readable: {} ({error})",
                path.display()
            ))
        })?;
        let mut model = self.create_model(
            upper_left_row,
            upper_left_column,
            lower_right_row,
            lower_right_column,
            image_data,
        )?;

        if let Some(extension) = path.extension().and_then(|value| value.to_str()) {
            let normalized = match extension.trim().to_ascii_lowercase().as_str() {
                "jpg" => "jpeg".to_string(),
                "jpeg" | "png" | "gif" | "bmp" => extension.trim().to_ascii_lowercase(),
                _ => String::new(),
            };
            if !normalized.is_empty() {
                model.extension = normalized;
            }
        }

        let index = self.owner().len();
        self.owner_mut().push(model);
        Ok(index)
    }

    /// Gets the item from the collection.
    pub fn get(&mut self, index: usize) -> Option<Picture<'_>> {
        if index >= self.owner().len() {
            return None;
        }
        Some(Picture {
            owner: VecOwnerPtr::from_mut(self.owner_mut()),
            index,
            _marker: PhantomData,
        })
    }

    /// Gets the item from the collection.
    pub fn item(&mut self, index: usize) -> Option<Picture<'_>> {
        self.get(index)
    }

    /// Removes an item.
    pub fn remove_at(&mut self, index: usize) -> Result<(), CellsError> {
        if index >= self.owner().len() {
            return Err(CellsError::IndexOutOfRange(
                "Picture index was out of range.".to_string(),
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
