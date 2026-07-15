use super::*;
use std::marker::PhantomData;

/// Represents a single column in an Excel table.
pub struct ListColumn<'a> {
    pub(crate) columns: VecOwnerPtr<ListColumnData>,
    pub(crate) index: usize,
    pub(crate) _marker: PhantomData<&'a mut Vec<ListColumnData>>,
}

impl<'a> ListColumn<'a> {
    fn owner(&self) -> &Vec<ListColumnData> {
        self.columns.as_ref()
    }

    fn owner_mut(&mut self) -> &mut Vec<ListColumnData> {
        self.columns.as_mut()
    }

    fn model(&self) -> &ListColumnData {
        &self.owner()[self.index]
    }

    fn model_mut(&mut self) -> &mut ListColumnData {
        let index = self.index;
        &mut self.owner_mut()[index]
    }

    /// Gets the column header name displayed in the header row.
    pub fn name(&self) -> &str {
        self.get_name()
    }

    /// Gets the column header name displayed in the header row.
    pub fn get_name(&self) -> &str {
        &self.model().name
    }

    /// Sets the column header name displayed in the header row.
    pub fn set_name(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(CellsError::InvalidInput(
                "ListColumn name must be non-empty.".to_string(),
            ));
        }
        self.model_mut().name = value;
        Ok(())
    }

    /// Gets the aggregation function shown in the totals row cell.
    pub fn totals_calculation(&self) -> TotalsCalculation {
        self.get_totals_calculation()
    }

    /// Gets the aggregation function shown in the totals row cell.
    pub fn get_totals_calculation(&self) -> TotalsCalculation {
        self.model().totals_calculation.clone()
    }

    /// Sets the aggregation function shown in the totals row cell.
    pub fn set_totals_calculation(&mut self, value: TotalsCalculation) {
        self.model_mut().totals_calculation = value;
    }

    /// Gets the static label shown in the totals row when TotalsCalculation is None.
    pub fn totals_row_label(&self) -> &str {
        self.get_totals_row_label()
    }

    /// Gets the static label shown in the totals row when TotalsCalculation is None.
    pub fn get_totals_row_label(&self) -> &str {
        &self.model().totals_row_label
    }

    /// Sets the static label shown in the totals row when TotalsCalculation is None.
    pub fn set_totals_row_label(&mut self, value: impl Into<String>) {
        self.model_mut().totals_row_label = value.into();
    }

    /// Gets the custom formula used when TotalsCalculation is Custom.
    pub fn totals_row_formula(&self) -> &str {
        self.get_totals_row_formula()
    }

    /// Gets the custom formula used when TotalsCalculation is Custom.
    pub fn get_totals_row_formula(&self) -> &str {
        &self.model().totals_row_formula
    }

    /// Sets the custom formula used when TotalsCalculation is Custom.
    pub fn set_totals_row_formula(&mut self, value: impl Into<String>) {
        self.model_mut().totals_row_formula = value.into();
    }

    /// Converts SpreadsheetML totals-row function text to a public totals calculation value.
    pub fn totals_calculation_from_string(value: String) -> TotalsCalculation {
        super::totals_calculation_from_string(&value)
    }

    /// Converts a public totals calculation value to SpreadsheetML totals-row function text.
    pub fn totals_calculation_to_string(value: TotalsCalculation) -> String {
        super::totals_calculation_to_string(value).to_string()
    }
}
