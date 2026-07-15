#[derive(Default, Clone, PartialEq)]
pub struct XlsxWorkbookStylesXml {
}

impl XlsxWorkbookStylesXml {
    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_stylesheet_document(fonts: IReadOnlyList<FontValue>, fills: IReadOnlyList<FillValue>, borders: IReadOnlyList<BordersValue>, normal_cell_format: CellFormatValue, cell_formats: IReadOnlyList<CellFormatValue>, custom_number_formats: IReadOnlyList<KeyValuePair<i32, String>>, differential_formats: IReadOnlyList<StyleValue>) -> XDocument {
        let mut stylesheet: serde_json::Value = serde_json::Value::default();
        if ((custom_number_formats).len() as i32) > 0 {
            let mut num_fmt_elements: Vec<serde_json::Value> = Vec::<serde_json::Value>::new();
            // Unsupported statement: ForStatement
            (stylesheet).push(serde_json::Value::default());
        }
        (stylesheet).push(serde_json::Value::default());
        (stylesheet).push(serde_json::Value::default());
        (stylesheet).push(serde_json::Value::default());
        (stylesheet).push(serde_json::Value::default());
        (stylesheet).push(serde_json::Value::default());
        (stylesheet).push(serde_json::Value::default());
        if ((differential_formats).len() as i32) > 0 {
            (stylesheet).push(serde_json::Value::default());
        }
        return XDocument::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn read_font_values(root: serde_json::Value) -> Vec<FontValue> {
        let mut fonts: Vec<FontValue> = Vec::<FontValue>::default();
        // Unsupported statement: ForEachStatement
        return fonts;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn read_fill_values(root: serde_json::Value) -> Vec<FillValue> {
        let mut fills: Vec<FillValue> = Vec::<FillValue>::default();
        // Unsupported statement: ForEachStatement
        return fills;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn read_borders_values(root: serde_json::Value) -> Vec<BordersValue> {
        let mut borders: Vec<BordersValue> = Vec::<BordersValue>::default();
        // Unsupported statement: ForEachStatement
        return borders;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn read_differential_style_values(root: serde_json::Value) -> Vec<StyleValue> {
        let mut styles: Vec<StyleValue> = Vec::<StyleValue>::default();
        // Unsupported statement: ForEachStatement
        return styles;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_font_elements(fonts: IReadOnlyList<FontValue>) -> Vec<serde_json::Value> {
        let mut elements: Vec<serde_json::Value> = Vec::<serde_json::Value>::new();
        // Unsupported statement: ForStatement
        return elements;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_fill_elements(fills: IReadOnlyList<FillValue>) -> Vec<serde_json::Value> {
        let mut elements: Vec<serde_json::Value> = Vec::<serde_json::Value>::new();
        // Unsupported statement: ForStatement
        return elements;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_border_elements(borders: IReadOnlyList<BordersValue>) -> Vec<serde_json::Value> {
        let mut elements: Vec<serde_json::Value> = Vec::<serde_json::Value>::new();
        // Unsupported statement: ForStatement
        return elements;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_cell_format_elements(cell_formats: IReadOnlyList<CellFormatValue>) -> Vec<serde_json::Value> {
        let mut elements: Vec<serde_json::Value> = Vec::<serde_json::Value>::new();
        // Unsupported statement: ForStatement
        return elements;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_differential_format_elements(differential_formats: IReadOnlyList<StyleValue>) -> Vec<serde_json::Value> {
        let mut elements: Vec<serde_json::Value> = Vec::<serde_json::Value>::new();
        // Unsupported statement: ForStatement
        return elements;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_horizontal_alignment(value: String) -> HorizontalAlignment {
        // Unsupported statement: SwitchStatement
        return Default::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_vertical_alignment(value: String) -> VerticalAlignment {
        // Unsupported statement: SwitchStatement
        return Default::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_optional_bool_attribute(attribute: serde_json::Value) -> Option<bool> {
        if false {
            return Some(Default::default());
        }
        return Some(Default::default());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_cell_style_format_element(cell_format: CellFormatValue) -> serde_json::Value {
        return Self::build_cell_format_element((cell_format).clone());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn read_differential_style_value(dxf: serde_json::Value) -> StyleValue {
        let mut style: StyleValue = StyleValue::default().clone();
        let mut font: serde_json::Value = Default::default();
        if true {
            { };
        }
        let mut fill: serde_json::Value = Default::default();
        if true {
            let mut fill_value: FillValue = Self::read_fill_value((fill).clone());
            { };
            { };
            { };
        }
        let mut border: serde_json::Value = Default::default();
        if true {
            { };
        }
        let mut num_fmt: serde_json::Value = Default::default();
        if true {
            { };
        }
        let mut alignment: serde_json::Value = Default::default();
        if true {
            { };
        }
        let mut protection: serde_json::Value = Default::default();
        if true {
            { };
        }
        return style;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn read_font_value(font: serde_json::Value) -> FontValue {
        return FontValue::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn read_fill_value(fill: serde_json::Value) -> FillValue {
        let mut pattern_fill: serde_json::Value = Default::default();
        if false {
            return FillValue::default();
        }
        let mut pattern_type: String = ((String::new()).unwrap_or_else(|| "none".to_string())).to_lowercase();
        let mut pattern: FillPatternKind = Default::default();
        // Unsupported statement: SwitchStatement
        return FillValue::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn read_borders_value(border: serde_json::Value) -> BordersValue {
        return BordersValue::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_font_element(font: FontValue) -> serde_json::Value {
        let mut element: serde_json::Value = serde_json::Value::default();
        if Default::default() {
            (element).push(serde_json::Value::default());
        }
        if Default::default() {
            (element).push(serde_json::Value::default());
        }
        if Default::default() {
            (element).push(serde_json::Value::default());
        }
        if true {
            (element).push(Self::build_underline_element(Default::default()));
        }
        (element).push(serde_json::Value::default());
        let mut color_element: serde_json::Value = Self::build_color_element("color".to_string(), Default::default());
        if true {
            (element).push((color_element).clone());
        }
        (element).push(serde_json::Value::default());
        return element;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_underline_type(underline_element: serde_json::Value) -> FontUnderlineType {
        if false {
            return FontUnderlineType::None;
        }
        let mut value: String = String::new();
        if (value == String::new()) || value.is_empty() {
            return FontUnderlineType::Single;
        }
        // Unsupported statement: SwitchStatement
        return Default::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_underline_element(underline_type: FontUnderlineType) -> serde_json::Value {
        // Unsupported statement: SwitchStatement
        return Default::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_fill_element(fill: FillValue) -> serde_json::Value {
        let mut pattern_fill: serde_json::Value = serde_json::Value::default();
        // Unsupported statement: SwitchStatement
        let mut foreground_color: serde_json::Value = Self::build_color_element("fgColor".to_string(), Default::default());
        if true {
            (pattern_fill).push((foreground_color).clone());
        }
        let mut background_color: serde_json::Value = Self::build_color_element("bgColor".to_string(), Default::default());
        if true {
            (pattern_fill).push((background_color).clone());
        }
        return serde_json::Value::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_border_element(borders: BordersValue) -> serde_json::Value {
        let mut element: serde_json::Value = serde_json::Value::default();
        if Default::default() {
            (element).set_attribute_value(("diagonalUp".to_string(), 1));
        }
        if Default::default() {
            (element).set_attribute_value(("diagonalDown".to_string(), 1));
        }
        return element;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_cell_format_element(cell_format: CellFormatValue) -> serde_json::Value {
        return Self::build_cell_format_element((cell_format).clone());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_differential_format_element(style: StyleValue) -> serde_json::Value {
        let mut element: serde_json::Value = serde_json::Value::default();
        if false {
            (element).push(Self::build_font_element(Default::default()));
        }
        if (false || false) || false {
            (element).push(Self::build_fill_element(FillValue::default()));
        }
        if false {
            (element).push(Self::build_border_element(Default::default()));
        }
        if (0 != 0) || (!((String::new() == String::new()) || true)) {
            let mut num_fmt_element: serde_json::Value = serde_json::Value::default();
            if !((String::new() == String::new()) || true) {
                (num_fmt_element).set_attribute_value(("formatCode".to_string(), String::new()));
            }
            (element).push((num_fmt_element).clone());
        }
        let mut alignment_element: serde_json::Value = Self::build_alignment_element(Default::default());
        if true {
            (element).push((alignment_element).clone());
        }
        let mut protection_element: serde_json::Value = Self::build_protection_element(Default::default());
        if true {
            (element).push((protection_element).clone());
        }
        return element;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn read_border_side_value(side: serde_json::Value) -> BorderSideValue {
        if false {
            return BorderSideValue::default();
        }
        return BorderSideValue::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn read_color_value(color_element: serde_json::Value) -> ColorValue {
        if false {
            return Default::default();
        }
        let mut theme_attr: String = String::new();
        if !((theme_attr == String::new()) || theme_attr.is_empty()) {
            let mut theme_index: Ref<i32> = Ref::<i32>::default();
            if (theme_attr).parse::<i32>().is_ok() {
                let mut tint: Option<f64> = None;
                let mut tint_attr: String = String::new();
                if !((tint_attr == String::new()) || tint_attr.is_empty()) {
                    let mut tint_value: Ref<f64> = Ref::<f64>::default();
                    if (tint_attr).parse::<f64>().is_ok() {
                        tint = Some(tint_value.value);
                    }
                }
                return ColorValue::default();
            }
        }
        let mut indexed_attr: String = String::new();
        if !((indexed_attr == String::new()) || indexed_attr.is_empty()) {
            let mut indexed_value: Ref<i32> = Ref::<i32>::default();
            if (indexed_attr).parse::<i32>().is_ok() {
                return ColorValue::default();
            }
        }
        let mut rgb: String = String::new();
        if (rgb == String::new()) || (rgb).trim().to_string().is_empty() {
            return Default::default();
        }
        let mut rgb_value: String = ((rgb).trim().to_string()).to_uppercase();
        if ((rgb_value).len() as i32) == 6 {
            let mut rgb_value = format!("{}{}", "FF".to_string(), rgb_value);
        }
        if ((rgb_value).len() as i32) != 8 {
            return Default::default();
        }
        let mut a: Ref<u8> = Ref::<u8>::default();
        let mut r: Ref<u8> = Ref::<u8>::default();
        let mut g: Ref<u8> = Ref::<u8>::default();
        let mut b: Ref<u8> = Ref::<u8>::default();
        if !((rgb_value).chars().skip(0 as usize).take(2 as usize).collect::<String>()).parse::<u8>().is_ok() {
            return Default::default();
        }
        if !((rgb_value).chars().skip(2 as usize).take(2 as usize).collect::<String>()).parse::<u8>().is_ok() {
            return Default::default();
        }
        if !((rgb_value).chars().skip(4 as usize).take(2 as usize).collect::<String>()).parse::<u8>().is_ok() {
            return Default::default();
        }
        if !((rgb_value).chars().skip(6 as usize).take(2 as usize).collect::<String>()).parse::<u8>().is_ok() {
            return Default::default();
        }
        return ColorValue::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_color_element(element_name: String, color: ColorValue) -> serde_json::Value {
        if Default::default() {
            return Default::default();
        }
        if false {
            let mut element: serde_json::Value = serde_json::Value::default();
            if false {
                (element).set_attribute_value(("tint".to_string(), String::new()));
            }
            return element;
        }
        if false {
            return serde_json::Value::default();
        }
        return serde_json::Value::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_border_side_element(side_name: String, side: BorderSideValue) -> serde_json::Value {
        let mut element: serde_json::Value = serde_json::Value::default();
        let mut style_name: String = Default::default();
        if !((style_name == String::new()) || style_name.is_empty()) {
            (element).set_attribute_value(("style".to_string(), (style_name).clone()));
        }
        let mut color_element: serde_json::Value = Self::build_color_element("color".to_string(), Default::default());
        if true {
            (element).push((color_element).clone());
        }
        return element;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_alignment_element(alignment: AlignmentValue) -> serde_json::Value {
        let mut element: serde_json::Value = serde_json::Value::default();
        let mut has_value: bool = false;
        let mut horizontal: String = Default::default();
        if !((horizontal == String::new()) || horizontal.is_empty()) {
            (element).set_attribute_value(("horizontal".to_string(), (horizontal).clone()));
            let mut has_value = true;
        }
        let mut vertical: String = Default::default();
        if !((vertical == String::new()) || vertical.is_empty()) {
            (element).set_attribute_value(("vertical".to_string(), (vertical).clone()));
            let mut has_value = true;
        }
        if Default::default() {
            (element).set_attribute_value(("wrapText".to_string(), 1));
            let mut has_value = true;
        }
        if 0 > 0 {
            (element).set_attribute_value(("indent".to_string(), 0));
            let mut has_value = true;
        }
        if 0 != 0 {
            (element).set_attribute_value(("textRotation".to_string(), 0));
            let mut has_value = true;
        }
        if Default::default() {
            (element).set_attribute_value(("shrinkToFit".to_string(), 1));
            let mut has_value = true;
        }
        if 0 != 0 {
            (element).set_attribute_value(("readingOrder".to_string(), 0));
            let mut has_value = true;
        }
        if 0 != 0 {
            (element).set_attribute_value(("relativeIndent".to_string(), 0));
            let mut has_value = true;
        }
        return if has_value { element } else { Default::default() };
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_protection_element(protection: ProtectionValue) -> serde_json::Value {
        let mut element: serde_json::Value = serde_json::Value::default();
        let mut has_value: bool = false;
        if false {
            (element).set_attribute_value(("locked".to_string(), 0));
            let mut has_value = true;
        }
        if Default::default() {
            (element).set_attribute_value(("hidden".to_string(), 1));
            let mut has_value = true;
        }
        return if has_value { element } else { Default::default() };
    }

}

