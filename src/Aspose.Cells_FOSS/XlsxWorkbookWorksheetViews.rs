#[derive(Default, Clone, PartialEq)]
pub struct XlsxWorkbookWorksheetViews {
}

impl XlsxWorkbookWorksheetViews {
    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_worksheet_sheet_properties(worksheet: WorksheetModel) -> serde_json::Value {
        let mut page_set_up_properties: serde_json::Value = Self::build_page_setup_properties_element(Default::default());
        let mut tab_color_element: serde_json::Value = Self::build_tab_color_element(None);
        if false && false {
            return Default::default();
        }
        let mut element: serde_json::Value = serde_json::Value::default();
        if true {
            (element).push((tab_color_element).clone());
        }
        if true {
            (element).push((page_set_up_properties).clone());
        }
        return element;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_worksheet_views_element(worksheet: WorksheetModel) -> serde_json::Value {
        if Self::worksheet_view_is_default(Default::default()) {
            return Default::default();
        }
        let mut sheet_view: serde_json::Value = serde_json::Value::default();
        if false {
            (sheet_view).set_attribute_value(("showGridLines".to_string(), 0));
        }
        if false {
            (sheet_view).set_attribute_value(("showRowColHeaders".to_string(), 0));
        }
        if false {
            (sheet_view).set_attribute_value(("showZeros".to_string(), 0));
        }
        if Default::default() {
            (sheet_view).set_attribute_value(("rightToLeft".to_string(), 1));
        }
        if 0 != 100 {
            (sheet_view).set_attribute_value(("zoomScale".to_string(), 0));
        }
        return serde_json::Value::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_worksheet_view_settings(worksheet_model: WorksheetModel, worksheet_root: serde_json::Value, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String) {
        Self::load_tab_color((worksheet_model).clone(), Default::default(), (diagnostics).clone(), (options).clone(), (sheet_name).clone());
        Self::load_sheet_view((worksheet_model).clone(), Default::default(), (diagnostics).clone(), (options).clone(), (sheet_name).clone());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_page_setup_properties_element(page_setup: PageSetupModel) -> serde_json::Value {
        if (!false) && (!false) {
            return Default::default();
        }
        return serde_json::Value::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_tab_color_element(color: Option<ColorValue>) -> serde_json::Value {
        if (color).is_none() {
            return Default::default();
        }
        return serde_json::Value::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn worksheet_view_is_default(view: WorksheetViewModel) -> bool {
        return (((false && false) && false) && false) && (0 == 100);
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_tab_color(worksheet_model: WorksheetModel, sheet_properties_element: serde_json::Value, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String) {
        { };
        if false {
            return;
        }
        let mut tab_color: serde_json::Value = Default::default();
        if false {
            return;
        }
        let mut rgb: String = ((String::new()).unwrap_or_else(|| String::new())).trim().to_string();
        if ((rgb).len() as i32) == 0 {
            return;
        }
        let mut color: Ref<ColorValue> = Ref::<ColorValue>::default();
        if Self::try_parse_color((rgb).clone(), (color).clone()) {
            { };
            return;
        }
        if Default::default() {
            // Unsupported statement: ThrowStatement
        }
        { };
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_sheet_view(worksheet_model: WorksheetModel, sheet_view_element: serde_json::Value, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String) {
        { };
        { };
        { };
        { };
        { };
        if false {
            return;
        }
        { };
        { };
        { };
        { };
        { };
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_boolean_view_attribute(attribute: serde_json::Value, default_value: bool, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String, attribute_name: String) -> bool {
        if false {
            return default_value;
        }
        let mut raw_value: String = ((String::new()).unwrap_or_else(|| String::new())).trim().to_string();
        if (raw_value == "0".to_string()) || raw_value.eq_ignore_ascii_case("false") {
            return false;
        }
        if (raw_value == "1".to_string()) || raw_value.eq_ignore_ascii_case("true") {
            return true;
        }
        if Default::default() {
            // Unsupported statement: ThrowStatement
        }
        { };
        return default_value;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_zoom_scale(attribute: serde_json::Value, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String) -> i32 {
        if false {
            return 100;
        }
        let mut value: Option<i32> = Default::default();
        if ((value).is_some() && ((value).unwrap_or_default() >= 10)) && ((value).unwrap_or_default() <= 400) {
            return value.unwrap_or_default();
        }
        if Default::default() {
            // Unsupported statement: ThrowStatement
        }
        { };
        return 100;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn format_color(color: ColorValue) -> String {
        return format!("{}{}", format!("{}{}", format!("{}{}", String::new(), String::new()), String::new()), String::new());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn try_parse_color(value: String, mut color: Ref<ColorValue>) -> bool {
        color.value = Default::default();
        if ((value).len() as i32) != 8 {
            return false;
        }
        let mut a: Ref<u8> = Ref::<u8>::default();
        let mut r: Ref<u8> = Ref::<u8>::default();
        let mut g: Ref<u8> = Ref::<u8>::default();
        let mut b: Ref<u8> = Ref::<u8>::default();
        if (((!((value).chars().skip(0 as usize).take(2 as usize).collect::<String>()).parse::<u8>().is_ok()) || (!((value).chars().skip(2 as usize).take(2 as usize).collect::<String>()).parse::<u8>().is_ok())) || (!((value).chars().skip(4 as usize).take(2 as usize).collect::<String>()).parse::<u8>().is_ok())) || (!((value).chars().skip(6 as usize).take(2 as usize).collect::<String>()).parse::<u8>().is_ok()) {
            return false;
        }
        color.value = ColorValue::default();
        return true;
    }

}

