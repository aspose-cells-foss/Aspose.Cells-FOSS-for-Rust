#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ColorValue {
    pub a: u8,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl ColorValue {
    pub fn equals(&self, other: ColorValue) -> bool {
        *self == other
    }

    pub fn get_hash_code(&self) -> i32 {
        let mut hash = self.a as i32;
        hash = (hash * 397) ^ self.r as i32;
        hash = (hash * 397) ^ self.g as i32;
        hash = (hash * 397) ^ self.b as i32;
        hash
    }
}
