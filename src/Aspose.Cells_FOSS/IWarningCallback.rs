use super::WarningInfo;

/// Defines a callback that receives load warnings.
pub trait IWarningCallback {
    fn warning(&mut self, warning_info: WarningInfo);
}
