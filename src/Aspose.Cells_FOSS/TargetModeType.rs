#[derive(Debug, Default, Clone, PartialEq, Eq)]
/// Specifies target mode type.
pub enum TargetModeType {
    #[default]
    External,
    FilePath,
    Email,
    CellReference,
}
