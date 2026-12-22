use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DefinedNameData {
    pub(crate) name: String,
    pub(crate) formula: String,
    pub(crate) preserved_formula: Option<String>,
    pub(crate) local_sheet_index: Option<usize>,
    pub(crate) hidden: bool,
    pub(crate) comment: String,
}

/// Represents defined name.
pub struct DefinedName<'a> {
    pub(crate) owner: &'a mut Workbook,
    pub(crate) index: usize,
}

impl<'a> DefinedName<'a> {
    fn model(&self) -> &DefinedNameData {
        &self.owner.defined_names[self.index]
    }

    fn model_mut(&mut self) -> &mut DefinedNameData {
        &mut self.owner.defined_names[self.index]
    }

    /// Gets the name.
    pub fn get_name(&self) -> &str {
        &self.model().name
    }

    /// Sets the name.
    pub fn set_name(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        let normalized = DefinedNameUtility::normalize_name(value)?;
        let scope = self.model().local_sheet_index;
        self.owner
            .ensure_unique_defined_name(Some(self.index), &normalized, scope)?;
        self.model_mut().name = normalized;
        Ok(())
    }

    /// Gets the formula.
    pub fn get_formula(&self) -> &str {
        &self.model().formula
    }

    /// Sets the formula.
    pub fn set_formula(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        self.model_mut().formula = DefinedNameUtility::normalize_formula(value)?;
        self.model_mut().preserved_formula = None;
        Ok(())
    }

    /// Gets the local sheet index.
    pub fn get_local_sheet_index(&self) -> Option<usize> {
        self.model().local_sheet_index
    }

    /// Sets the local sheet index.
    pub fn set_local_sheet_index(&mut self, value: Option<usize>) -> Result<(), CellsError> {
        let name = self.model().name.clone();
        self.owner.ensure_valid_defined_name_scope(value)?;
        self.owner
            .ensure_unique_defined_name(Some(self.index), &name, value)?;
        self.model_mut().local_sheet_index = value;
        Ok(())
    }

    /// Returns whether hidden.
    pub fn is_hidden(&self) -> bool {
        self.model().hidden
    }

    /// Sets a value indicating whether hidden.
    pub fn set_hidden(&mut self, value: bool) {
        self.model_mut().hidden = value;
    }

    /// Gets the comment.
    pub fn get_comment(&self) -> &str {
        &self.model().comment
    }

    /// Sets the comment.
    pub fn set_comment(&mut self, value: impl Into<String>) {
        self.model_mut().comment = DefinedNameUtility::normalize_comment(value);
    }
}
