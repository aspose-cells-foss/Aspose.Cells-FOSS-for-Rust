use super::*;

/// Represents a collection of auto filter sort condition objects.
pub struct AutoFilterSortConditionCollection<'a> {
    pub(crate) owner: &'a mut Vec<AutoFilterSortConditionData>,
}

impl<'a> AutoFilterSortConditionCollection<'a> {
    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.owner.len()
    }
    /// Adds the specified item.
    pub fn add(&mut self, reference: impl Into<String>) -> Result<usize, CellsError> {
        let reference = normalize_required_range(reference, "Ref")?;
        self.owner.push(AutoFilterSortConditionData {
            reference,
            ..Default::default()
        });
        Ok(self.owner.len() - 1)
    }
    /// Gets the item from the collection.
    pub fn get(&mut self, index: usize) -> Option<AutoFilterSortCondition<'_>> {
        if index >= self.owner.len() {
            return None;
        }
        Some(AutoFilterSortCondition {
            owner: self.owner,
            index,
        })
    }
    /// Clears the current state.
    pub fn clear(&mut self) {
        self.owner.clear();
    }
}
