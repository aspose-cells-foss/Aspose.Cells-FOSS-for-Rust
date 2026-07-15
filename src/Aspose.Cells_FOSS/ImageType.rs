#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
/// Represents the format of an image stored in a worksheet.
pub enum ImageType {
    #[default]
    Unknown,
    Jpeg,
    Png,
    Gif,
    Bmp,
}
