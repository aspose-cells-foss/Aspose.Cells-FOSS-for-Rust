use super::SaveFormat;

#[derive(Debug, Clone, PartialEq)]
/// Specifies how a workbook should be saved.
pub struct SaveOptions {
    pub save_format: SaveFormat,
    pub use_shared_strings: bool,
    pub validate_before_save: bool,
    pub compact_styles: bool,
    pub preserve_recovery_metadata: bool,
}

impl Default for SaveOptions {
    fn default() -> Self {
        Self {
            save_format: SaveFormat::Xlsx,
            use_shared_strings: true,
            validate_before_save: true,
            compact_styles: true,
            preserve_recovery_metadata: false,
        }
    }
}
