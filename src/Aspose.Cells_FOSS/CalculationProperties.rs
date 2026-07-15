use super::*;

#[derive(Debug, Clone, PartialEq, Default)]
/// Represents calculation properties.
pub struct CalculationProperties {
    pub(crate) calculation_id: Option<u32>,
    pub(crate) calculation_mode: String,
    pub(crate) full_calculation_on_load: bool,
    pub(crate) reference_mode: String,
    pub(crate) iterate: bool,
    pub(crate) iterate_count: Option<u32>,
    pub(crate) iterate_delta: Option<f64>,
    pub(crate) full_precision: Option<bool>,
    pub(crate) calculation_completed: Option<bool>,
    pub(crate) calculation_on_save: Option<bool>,
    pub(crate) concurrent_calculation: Option<bool>,
    pub(crate) force_full_calculation: bool,
}

impl CalculationProperties {
    /// Gets the calculation id.
    pub fn calculation_id(&self) -> Option<u32> {
        self.get_calculation_id()
    }

    /// Gets the calculation id.
    pub fn get_calculation_id(&self) -> Option<u32> {
        self.calculation_id
    }

    /// Sets the calculation id.
    pub fn set_calculation_id(&mut self, value: Option<u32>) {
        self.calculation_id = value;
    }

    /// Gets the calculation mode.
    pub fn calculation_mode(&self) -> &str {
        self.get_calculation_mode()
    }

    /// Gets the calculation mode.
    pub fn get_calculation_mode(&self) -> &str {
        if self.calculation_mode.is_empty() {
            "auto"
        } else {
            &self.calculation_mode
        }
    }

    /// Sets the calculation mode.
    pub fn set_calculation_mode(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        self.calculation_mode = normalize_calculation_mode(value)?;
        Ok(())
    }

    /// Gets a value indicating whether full calculation on load.
    pub fn full_calculation_on_load(&self) -> bool {
        self.get_full_calculation_on_load()
    }

    /// Gets a value indicating whether full calculation on load.
    pub fn get_full_calculation_on_load(&self) -> bool {
        self.full_calculation_on_load
    }

    /// Sets a value indicating whether full calculation on load.
    pub fn set_full_calculation_on_load(&mut self, value: bool) {
        self.full_calculation_on_load = value;
    }

    /// Gets the reference mode.
    pub fn reference_mode(&self) -> &str {
        self.get_reference_mode()
    }

    /// Gets the reference mode.
    pub fn get_reference_mode(&self) -> &str {
        if self.reference_mode.is_empty() {
            "A1"
        } else {
            &self.reference_mode
        }
    }

    /// Sets the reference mode.
    pub fn set_reference_mode(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        self.reference_mode = normalize_reference_mode(value)?;
        Ok(())
    }

    /// Gets a value indicating whether iterate.
    pub fn iterate(&self) -> bool {
        self.get_iterate()
    }

    /// Gets a value indicating whether iterate.
    pub fn get_iterate(&self) -> bool {
        self.iterate
    }

    /// Sets a value indicating whether iterate.
    pub fn set_iterate(&mut self, value: bool) {
        self.iterate = value;
    }

    /// Gets the iterate count.
    pub fn iterate_count(&self) -> u32 {
        self.get_iterate_count()
    }

    /// Gets the iterate count.
    pub fn get_iterate_count(&self) -> u32 {
        self.iterate_count.unwrap_or(100)
    }

    /// Sets the iterate count.
    pub fn set_iterate_count(&mut self, value: u32) {
        self.iterate_count = Some(value);
    }

    /// Gets the iterate delta.
    pub fn iterate_delta(&self) -> f64 {
        self.get_iterate_delta()
    }

    /// Gets the iterate delta.
    pub fn get_iterate_delta(&self) -> f64 {
        self.iterate_delta.unwrap_or(0.001)
    }

    /// Sets the iterate delta.
    pub fn set_iterate_delta(&mut self, value: f64) -> Result<(), CellsError> {
        if value < 0.0 {
            return Err(CellsError::InvalidInput(
                "IterateDelta must be non-negative.".to_string(),
            ));
        }
        self.iterate_delta = Some(value);
        Ok(())
    }

    /// Gets a value indicating whether full precision.
    pub fn full_precision(&self) -> bool {
        self.get_full_precision()
    }

    /// Gets a value indicating whether full precision.
    pub fn get_full_precision(&self) -> bool {
        self.full_precision.unwrap_or(true)
    }

    /// Sets a value indicating whether full precision.
    pub fn set_full_precision(&mut self, value: bool) {
        self.full_precision = Some(value);
    }

    /// Gets a value indicating whether calculation completed.
    pub fn calculation_completed(&self) -> bool {
        self.get_calculation_completed()
    }

    /// Gets a value indicating whether calculation completed.
    pub fn get_calculation_completed(&self) -> bool {
        self.calculation_completed.unwrap_or(true)
    }

    /// Sets a value indicating whether calculation completed.
    pub fn set_calculation_completed(&mut self, value: bool) {
        self.calculation_completed = Some(value);
    }

    /// Gets a value indicating whether calculation on save.
    pub fn calculation_on_save(&self) -> bool {
        self.get_calculation_on_save()
    }

    /// Gets a value indicating whether calculation on save.
    pub fn get_calculation_on_save(&self) -> bool {
        self.calculation_on_save.unwrap_or(true)
    }

    /// Sets a value indicating whether calculation on save.
    pub fn set_calculation_on_save(&mut self, value: bool) {
        self.calculation_on_save = Some(value);
    }

    /// Gets a value indicating whether concurrent calculation.
    pub fn concurrent_calculation(&self) -> bool {
        self.get_concurrent_calculation()
    }

    /// Gets a value indicating whether concurrent calculation.
    pub fn get_concurrent_calculation(&self) -> bool {
        self.concurrent_calculation.unwrap_or(true)
    }

    /// Sets a value indicating whether concurrent calculation.
    pub fn set_concurrent_calculation(&mut self, value: bool) {
        self.concurrent_calculation = Some(value);
    }

    /// Gets a value indicating whether force full calculation.
    pub fn force_full_calculation(&self) -> bool {
        self.get_force_full_calculation()
    }

    /// Gets a value indicating whether force full calculation.
    pub fn get_force_full_calculation(&self) -> bool {
        self.force_full_calculation
    }

    /// Sets a value indicating whether force full calculation.
    pub fn set_force_full_calculation(&mut self, value: bool) {
        self.force_full_calculation = value;
    }

    pub(crate) fn is_default(&self) -> bool {
        self == &Self::default()
    }
}
