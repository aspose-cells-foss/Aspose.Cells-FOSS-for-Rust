#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PictureData {
    pub upper_left_row: u32,
    pub upper_left_column: u32,
    pub lower_right_row: u32,
    pub lower_right_column: u32,
    pub data: Vec<u8>,
    pub extension: String,
    pub name: String,
}

pub(crate) fn detect_picture_extension(data: &[u8]) -> String {
    // EMR_HEADER has record type 1 and the ENHMETA_SIGNATURE at byte 40.
    if data.len() >= 44 && data[..4] == [1, 0, 0, 0] && &data[40..44] == b" EMF" {
        return "emf".to_string();
    }
    if data.len() >= 4 {
        if data[0] == 0x89 && data[1] == 0x50 && data[2] == 0x4E && data[3] == 0x47 {
            return "png".to_string();
        }
        if data[0] == 0xFF && data[1] == 0xD8 {
            return "jpeg".to_string();
        }
        if data[0] == 0x47 && data[1] == 0x49 && data[2] == 0x46 {
            return "gif".to_string();
        }
        if data[0] == 0x42 && data[1] == 0x4D {
            return "bmp".to_string();
        }
    }
    "bin".to_string()
}

pub(crate) fn picture_content_type(extension: &str) -> &'static str {
    match extension.trim().to_ascii_lowercase().as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "emf" => "image/x-emf",
        "wmf" => "image/x-wmf",
        _ => "application/octet-stream",
    }
}
