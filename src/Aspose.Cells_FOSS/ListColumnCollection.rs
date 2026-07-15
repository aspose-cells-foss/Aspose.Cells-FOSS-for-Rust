use super::*;
use std::marker::PhantomData;

/// Represents the ordered collection of columns in an Excel table.
pub struct ListColumnCollection<'a> {
    pub(crate) columns: VecOwnerPtr<ListColumnData>,
    pub(crate) _marker: PhantomData<&'a mut Vec<ListColumnData>>,
}

impl<'a> ListColumnCollection<'a> {
    fn owner(&self) -> &Vec<ListColumnData> {
        self.columns.as_ref()
    }

    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.owner().len()
    }

    /// Gets the number of items.
    pub fn get_count(&self) -> usize {
        self.count()
    }

    /// Gets the item from the collection.
    pub fn get(&mut self, index: usize) -> Option<ListColumn<'_>> {
        if index >= self.owner().len() {
            return None;
        }
        Some(ListColumn {
            columns: self.columns.clone(),
            index,
            _marker: PhantomData,
        })
    }

    /// Gets the item from the collection.
    pub fn item(&mut self, index: usize) -> Option<ListColumn<'_>> {
        self.get(index)
    }
}
