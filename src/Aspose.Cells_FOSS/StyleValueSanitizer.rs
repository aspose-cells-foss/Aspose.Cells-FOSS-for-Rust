#[derive(Default, Clone, PartialEq)]
pub struct StyleValueSanitizer {
}

impl StyleValueSanitizer {
    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn normalize_indent_level(value: Option<i32>) -> i32 {
        if (((value).is_none()) || ((value).unwrap_or_default() < 0)) || ((value).unwrap_or_default() > 250) {
            return 0;
        }
        return value.unwrap_or_default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn normalize_text_rotation(value: Option<i32>) -> i32 {
        if (value).is_none() {
            return 0;
        }
        if (value).unwrap_or_default() == 255 {
            return 255;
        }
        if ((value).unwrap_or_default() < 0) || ((value).unwrap_or_default() > 180) {
            return 0;
        }
        return value.unwrap_or_default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn normalize_reading_order(value: Option<i32>) -> i32 {
        if (((value).is_none()) || ((value).unwrap_or_default() < 0)) || ((value).unwrap_or_default() > 2) {
            return 0;
        }
        return value.unwrap_or_default();
    }

}

