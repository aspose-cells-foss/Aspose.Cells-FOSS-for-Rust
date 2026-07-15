use super::ColorValue;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
/// Represents color.
pub struct Color {
    pub a: u8,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    /// Creates a color from ARGB channel values.
    pub fn from_argb(a: i32, r: i32, g: i32, b: i32) -> Color {
        Color {
            a: a.clamp(0, 255) as u8,
            r: r.clamp(0, 255) as u8,
            g: g.clamp(0, 255) as u8,
            b: b.clamp(0, 255) as u8,
        }
    }

    /// Determines whether the specified value is equal to the current instance.
    pub fn equals(&self, other: Color) -> bool {
        *self == other
    }

    /// Gets the associated value.
    pub fn get_hash_code(&self) -> i32 {
        let mut hash = self.a as i32;
        hash = (hash * 397) ^ self.r as i32;
        hash = (hash * 397) ^ self.g as i32;
        hash = (hash * 397) ^ self.b as i32;
        hash
    }

    /// Converts this public color facade to the internal color representation.
    pub fn to_core(&self) -> ColorValue {
        ColorValue {
            a: self.a,
            r: self.r,
            g: self.g,
            b: self.b,
        }
    }

    /// Creates a public color facade from the internal color representation.
    pub fn from_core(value: ColorValue) -> Color {
        Color {
            a: value.a,
            r: value.r,
            g: value.g,
            b: value.b,
        }
    }
}
