use super::*;

/// Represents a collection of row objects.
pub struct Rows<'a> {
    worksheet: &'a Worksheet,
}

pub type RowCollection<'a> = Rows<'a>;

impl<'a> Rows<'a> {
    pub(crate) fn from_read(worksheet: &'a Worksheet) -> Self {
        Self { worksheet }
    }

    /// Gets the item from the collection.
    pub fn get(&self, row: u32) -> Row<'_> {
        Row::from_read(self.worksheet, row)
    }

    /// Gets the item from the collection.
    pub fn item(&self, row: u32) -> Row<'_> {
        self.get(row)
    }

    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.worksheet.row_properties.len()
    }

    /// Gets the number of items.
    pub fn get_count(&self) -> usize {
        self.count()
    }
}

/// Represents a collection of row objects.
pub struct RowsMut<'a> {
    worksheet: &'a mut Worksheet,
}

pub type RowCollectionMut<'a> = RowsMut<'a>;

impl<'a> RowsMut<'a> {
    pub(crate) fn from_write(worksheet: &'a mut Worksheet) -> Self {
        Self { worksheet }
    }

    /// Gets the item from the collection.
    pub fn get(&mut self, row: u32) -> RowMut<'_> {
        RowMut::from_write(self.worksheet, row)
    }

    /// Gets the item from the collection.
    pub fn item(&mut self, row: u32) -> RowMut<'_> {
        self.get(row)
    }

    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.worksheet.row_properties.len()
    }

    /// Gets the number of items.
    pub fn get_count(&self) -> usize {
        self.count()
    }
}
