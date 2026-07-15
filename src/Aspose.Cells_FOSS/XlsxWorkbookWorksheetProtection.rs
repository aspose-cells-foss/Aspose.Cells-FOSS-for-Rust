#[derive(Default, Clone, PartialEq)]
pub struct XlsxWorkbookWorksheetProtection {
}

impl XlsxWorkbookWorksheetProtection {
    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_sheet_protection_element(worksheet: WorksheetModel) -> serde_json::Value {
        let mut protection: WorksheetProtectionModel = Default::default();
        if !protection.has_stored_state() {
            return Default::default();
        }
        let mut element: serde_json::Value = serde_json::Value::default();
        (element).set_attribute_value(("sheet".to_string(), 1));
        Self::set_bool_attribute_when_true((element).clone(), "objects".to_string(), false);
        Self::set_bool_attribute_when_true((element).clone(), "scenarios".to_string(), false);
        Self::set_bool_attribute_when_true((element).clone(), "formatCells".to_string(), false);
        Self::set_bool_attribute_when_true((element).clone(), "formatColumns".to_string(), false);
        Self::set_bool_attribute_when_true((element).clone(), "formatRows".to_string(), false);
        Self::set_bool_attribute_when_true((element).clone(), "insertColumns".to_string(), false);
        Self::set_bool_attribute_when_true((element).clone(), "insertRows".to_string(), false);
        Self::set_bool_attribute_when_true((element).clone(), "insertHyperlinks".to_string(), false);
        Self::set_bool_attribute_when_true((element).clone(), "deleteColumns".to_string(), false);
        Self::set_bool_attribute_when_true((element).clone(), "deleteRows".to_string(), false);
        Self::set_bool_attribute_when_true((element).clone(), "selectLockedCells".to_string(), false);
        Self::set_bool_attribute_when_true((element).clone(), "sort".to_string(), false);
        Self::set_bool_attribute_when_true((element).clone(), "autoFilter".to_string(), false);
        Self::set_bool_attribute_when_true((element).clone(), "pivotTables".to_string(), false);
        Self::set_bool_attribute_when_true((element).clone(), "selectUnlockedCells".to_string(), false);
        Self::set_string_attribute_when_present((element).clone(), "password".to_string(), String::new());
        Self::set_string_attribute_when_present((element).clone(), "algorithmName".to_string(), String::new());
        Self::set_string_attribute_when_present((element).clone(), "hashValue".to_string(), String::new());
        Self::set_string_attribute_when_present((element).clone(), "saltValue".to_string(), String::new());
        Self::set_string_attribute_when_present((element).clone(), "spinCount".to_string(), String::new());
        return element;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_worksheet_protection(worksheet_model: WorksheetModel, worksheet_root: serde_json::Value, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String) {
        { };
        let mut protection_element: serde_json::Value = Default::default();
        if false {
            return;
        }
        { };
        { };
        { };
        { };
        { };
        { };
        { };
        { };
        { };
        { };
        { };
        { };
        { };
        { };
        { };
        { };
        { };
        { };
        { };
        { };
        { };
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_protection_boolean_attribute(attribute: serde_json::Value, default_value: bool, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String, attribute_name: String) -> bool {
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
    pub fn read_optional_attribute(element: serde_json::Value, attribute_name: String) -> String {
        let mut value: String = ((String::new()).unwrap_or_else(|| String::new())).trim().to_string();
        if ((value).len() as i32) == 0 {
            return Default::default();
        }
        return value;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn set_bool_attribute_when_true(mut element: serde_json::Value, attribute_name: String, value: bool) {
        if value {
            (element).set_attribute_value(((attribute_name).clone(), 1));
        }
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn set_string_attribute_when_present(mut element: serde_json::Value, attribute_name: String, value: String) {
        if !((value == String::new()) || (value).trim().to_string().is_empty()) {
            (element).set_attribute_value(((attribute_name).clone(), (value).clone()));
        }
    }

}

