use super::LoadFormat;

#[derive(Debug, Clone, PartialEq)]
/// Specifies how a workbook should be loaded.
pub struct LoadOptions {
    pub load_format: LoadFormat,
    pub strict_mode: bool,
    pub try_repair_package: bool,
    pub try_repair_xml: bool,
    pub preserve_unsupported_parts: bool,
}

impl Default for LoadOptions {
    fn default() -> Self {
        Self {
            load_format: LoadFormat::Auto,
            strict_mode: false,
            try_repair_package: true,
            try_repair_xml: true,
            preserve_unsupported_parts: true,
        }
    }
}
