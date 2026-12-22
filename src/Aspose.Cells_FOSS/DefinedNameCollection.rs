use super::*;

/// Represents a collection of defined name objects.
pub struct DefinedNameCollection<'a> {
    pub(crate) workbook: &'a mut Workbook,
}

impl<'a> DefinedNameCollection<'a> {
    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.workbook.defined_names.len()
    }

    /// Adds the specified item.
    pub fn add(
        &mut self,
        name: impl Into<String>,
        formula: impl Into<String>,
    ) -> Result<usize, CellsError> {
        self.add_with_scope(name, formula, None)
    }

    /// Adds an item.
    pub fn add_with_scope(
        &mut self,
        name: impl Into<String>,
        formula: impl Into<String>,
        local_sheet_index: Option<usize>,
    ) -> Result<usize, CellsError> {
        let normalized_name = DefinedNameUtility::normalize_name(name)?;
        let normalized_formula = DefinedNameUtility::normalize_formula(formula)?;
        self.workbook
            .ensure_valid_defined_name_scope(local_sheet_index)?;
        self.workbook
            .ensure_unique_defined_name(None, &normalized_name, local_sheet_index)?;

        self.workbook.defined_names.push(DefinedNameData {
            name: normalized_name,
            formula: normalized_formula,
            preserved_formula: None,
            local_sheet_index,
            hidden: false,
            comment: String::new(),
        });
        Ok(self.workbook.defined_names.len() - 1)
    }

    /// Gets the item from the collection.
    pub fn get(&mut self, index: usize) -> Option<DefinedName<'_>> {
        if index >= self.workbook.defined_names.len() {
            return None;
        }
        Some(DefinedName {
            owner: self.workbook,
            index,
        })
    }

    /// Removes an item.
    pub fn remove_at(&mut self, index: usize) -> Result<(), CellsError> {
        if index >= self.workbook.defined_names.len() {
            return Err(CellsError::IndexOutOfRange(
                "Defined name index was out of range.".to_string(),
            ));
        }
        self.workbook.defined_names.remove(index);
        Ok(())
    }
}
