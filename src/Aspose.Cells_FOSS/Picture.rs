use super::*;
use std::marker::PhantomData;

/// Represents a picture (image) anchored to a worksheet.
pub struct Picture<'a> {
    pub(crate) owner: VecOwnerPtr<PictureData>,
    pub(crate) index: usize,
    pub(crate) _marker: PhantomData<&'a mut Vec<PictureData>>,
}

impl<'a> Picture<'a> {
    fn owner(&self) -> &Vec<PictureData> {
        self.owner.as_ref()
    }

    fn owner_mut(&mut self) -> &mut Vec<PictureData> {
        self.owner.as_mut()
    }

    fn image_type_from_extension(extension: &str) -> ImageType {
        match extension.trim().to_ascii_lowercase().as_str() {
            "jpg" | "jpeg" => ImageType::Jpeg,
            "png" => ImageType::Png,
            "gif" => ImageType::Gif,
            "bmp" => ImageType::Bmp,
            _ => ImageType::Unknown,
        }
    }

    fn model(&self) -> &PictureData {
        &self.owner()[self.index]
    }

    fn model_mut(&mut self) -> &mut PictureData {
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
                "Picture upper-left row must be <= lower-right row.".to_string(),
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
                "Picture upper-left column must be <= lower-right column.".to_string(),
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
                "Picture lower-right row must be >= upper-left row.".to_string(),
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
                "Picture lower-right column must be >= upper-left column.".to_string(),
            ));
        }
        self.model_mut().lower_right_column = value;
        Ok(())
    }

    /// Gets the display name of the picture.
    pub fn name(&self) -> &str {
        self.get_name()
    }

    /// Gets the display name of the picture.
    pub fn get_name(&self) -> &str {
        &self.model().name
    }

    /// Sets the display name of the picture.
    pub fn set_name(&mut self, value: impl Into<String>) {
        self.model_mut().name = value.into();
    }

    /// Gets the associated value.
    pub fn extension(&self) -> &str {
        self.get_extension()
    }

    /// Gets the associated value.
    pub fn get_extension(&self) -> &str {
        &self.model().extension
    }

    /// Gets the image format derived from the file extension.
    pub fn image_type(&self) -> ImageType {
        self.get_image_type()
    }

    /// Gets the image format derived from the file extension.
    pub fn get_image_type(&self) -> ImageType {
        Self::image_type_from_extension(self.get_extension())
    }

    /// Gets the raw binary bytes of the image. Setting this also updates ImageType via the image bytes magic signature.
    pub fn data(&self) -> &[u8] {
        self.get_data()
    }

    /// Gets the raw binary bytes of the image. Setting this also updates ImageType via the image bytes magic signature.
    pub fn get_data(&self) -> &[u8] {
        &self.model().data
    }

    /// Sets the raw binary bytes of the image. Setting this also updates ImageType via the image bytes magic signature.
    pub fn set_data(&mut self, data: Vec<u8>) -> Result<(), CellsError> {
        if data.is_empty() {
            return Err(CellsError::InvalidInput(
                "Picture image data must be non-empty.".to_string(),
            ));
        }
        let model = self.model_mut();
        model.extension = detect_picture_extension(&data);
        model.data = data;
        Ok(())
    }

    /// Deletes this item from its owning collection.
    pub fn delete(&mut self) {
        let index = self.index;
        self.owner_mut().remove(index);
    }
}
