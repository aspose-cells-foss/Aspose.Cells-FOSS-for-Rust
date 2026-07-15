use super::*;

/// Represents a collection of column objects.
pub struct Columns<'a> {
    worksheet: &'a Worksheet,
}

pub type ColumnCollection<'a> = Columns<'a>;

impl<'a> Columns<'a> {
    pub(crate) fn from_read(worksheet: &'a Worksheet) -> Self {
        Self { worksheet }
    }

    /// Gets the item from the collection.
    pub fn get(&self, column: u32) -> Column<'_> {
        Column::from_read(self.worksheet, column)
    }

    /// Gets the item from the collection.
    pub fn item(&self, column: u32) -> Column<'_> {
        self.get(column)
    }

    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.worksheet.column_properties.len()
    }

    /// Gets the number of items.
    pub fn get_count(&self) -> usize {
        self.count()
    }
}

/// Represents a collection of column objects.
pub struct ColumnsMut<'a> {
    worksheet: &'a mut Worksheet,
}

pub type ColumnCollectionMut<'a> = ColumnsMut<'a>;

impl<'a> ColumnsMut<'a> {
    pub(crate) fn from_write(worksheet: &'a mut Worksheet) -> Self {
        Self { worksheet }
    }

    /// Gets the item from the collection.
    pub fn get(&mut self, column: u32) -> ColumnMut<'_> {
        ColumnMut::from_write(self.worksheet, column)
    }

    /// Gets the item from the collection.
    pub fn item(&mut self, column: u32) -> ColumnMut<'_> {
        self.get(column)
    }

    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.worksheet.column_properties.len()
    }

    /// Gets the number of items.
    pub fn get_count(&self) -> usize {
        self.count()
    }
}
