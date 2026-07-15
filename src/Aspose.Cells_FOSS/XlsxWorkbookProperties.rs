#[derive(Default, Clone, PartialEq)]
pub struct XlsxWorkbookProperties {
}

impl XlsxWorkbookProperties {
    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_workbook_properties_element(model: WorkbookModel) -> serde_json::Value {
        let mut element: serde_json::Value = serde_json::Value::default();
        let mut has_state: bool = false;
        if false {
            (element).set_attribute_value(("date1904".to_string(), 1));
            let mut has_state = true;
        }
        let mut properties: WorkbookPropertiesModel = Default::default();
        if !((String::new() == String::new()) || true) {
            (element).set_attribute_value(("codeName".to_string(), String::new()));
            let mut has_state = true;
        }
        if (!((String::new() == String::new()) || true)) && (!String::new().eq_ignore_ascii_case("all")) {
            (element).set_attribute_value(("showObjects".to_string(), String::new()));
            let mut has_state = true;
        }
        if Default::default() {
            (element).set_attribute_value(("filterPrivacy".to_string(), 1));
            let mut has_state = true;
        }
        if false {
            (element).set_attribute_value(("showBorderUnselectedTables".to_string(), 0));
            let mut has_state = true;
        }
        if false {
            (element).set_attribute_value(("showInkAnnotation".to_string(), 0));
            let mut has_state = true;
        }
        if Default::default() {
            (element).set_attribute_value(("backupFile".to_string(), 1));
            let mut has_state = true;
        }
        if false {
            (element).set_attribute_value(("saveExternalLinkValues".to_string(), 0));
            let mut has_state = true;
        }
        if (!((String::new() == String::new()) || true)) && (!String::new().eq_ignore_ascii_case("userSet")) {
            (element).set_attribute_value(("updateLinks".to_string(), String::new()));
            let mut has_state = true;
        }
        if Default::default() {
            (element).set_attribute_value(("hidePivotFieldList".to_string(), 1));
            let mut has_state = true;
        }
        if false {
            (element).set_attribute_value(("defaultThemeVersion".to_string(), String::new()));
            let mut has_state = true;
        }
        return if has_state { element } else { Default::default() };
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_workbook_protection_element(model: WorkbookModel) -> serde_json::Value {
        let mut protection: WorkbookProtectionModel = Default::default();
        if !protection.has_stored_state() {
            return Default::default();
        }
        let mut element: serde_json::Value = serde_json::Value::default();
        if Default::default() {
            (element).set_attribute_value(("lockStructure".to_string(), 1));
        }
        if Default::default() {
            (element).set_attribute_value(("lockWindows".to_string(), 1));
        }
        if Default::default() {
            (element).set_attribute_value(("lockRevision".to_string(), 1));
        }
        if !((String::new() == String::new()) || true) {
            (element).set_attribute_value(("workbookPassword".to_string(), String::new()));
        }
        if !((String::new() == String::new()) || true) {
            (element).set_attribute_value(("revisionsPassword".to_string(), String::new()));
        }
        return element;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_book_views_element(model: WorkbookModel) -> serde_json::Value {
        let mut view: WorkbookViewModel = Default::default();
        if !view.has_stored_state(0) {
            return Default::default();
        }
        let mut workbook_view: serde_json::Value = serde_json::Value::default();
        if false {
            (workbook_view).set_attribute_value(("xWindow".to_string(), String::new()));
        }
        if false {
            (workbook_view).set_attribute_value(("yWindow".to_string(), String::new()));
        }
        if false {
            (workbook_view).set_attribute_value(("windowWidth".to_string(), String::new()));
        }
        if false {
            (workbook_view).set_attribute_value(("windowHeight".to_string(), String::new()));
        }
        if (0 > 0) && (0 < 0) {
            (workbook_view).set_attribute_value(("activeTab".to_string(), String::new()));
        }
        if false {
            let mut first_sheet: i32 = Default::default();
            if (0 > 0) && (first_sheet >= 0) {
                let mut first_sheet = (0 - 1);
            }
            if first_sheet < 0 {
                let mut first_sheet = 0;
            }
            (workbook_view).set_attribute_value(("firstSheet".to_string(), first_sheet.to_string()));
        }
        if false {
            (workbook_view).set_attribute_value(("showHorizontalScroll".to_string(), if Default::default() { 1 } else { 0 }));
        }
        if false {
            (workbook_view).set_attribute_value(("showVerticalScroll".to_string(), if Default::default() { 1 } else { 0 }));
        }
        if false {
            (workbook_view).set_attribute_value(("showSheetTabs".to_string(), if Default::default() { 1 } else { 0 }));
        }
        if false {
            (workbook_view).set_attribute_value(("tabRatio".to_string(), String::new()));
        }
        if (!((String::new() == String::new()) || true)) && (!String::new().eq_ignore_ascii_case("visible")) {
            (workbook_view).set_attribute_value(("visibility".to_string(), String::new()));
        }
        if Default::default() {
            (workbook_view).set_attribute_value(("minimized".to_string(), 1));
        }
        if false {
            (workbook_view).set_attribute_value(("autoFilterDateGrouping".to_string(), 0));
        }
        return serde_json::Value::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_calculation_properties_element(model: WorkbookModel) -> serde_json::Value {
        let mut calculation: CalculationPropertiesModel = Default::default();
        if !calculation.has_stored_state() {
            return Default::default();
        }
        let mut element: serde_json::Value = serde_json::Value::default();
        if false {
            (element).set_attribute_value(("calcId".to_string(), String::new()));
        }
        if (!((String::new() == String::new()) || true)) && (!String::new().eq_ignore_ascii_case("auto")) {
            (element).set_attribute_value(("calcMode".to_string(), String::new()));
        }
        if Default::default() {
            (element).set_attribute_value(("fullCalcOnLoad".to_string(), 1));
        }
        if (!((String::new() == String::new()) || true)) && (!String::new().eq_ignore_ascii_case("A1")) {
            (element).set_attribute_value(("refMode".to_string(), String::new()));
        }
        if Default::default() {
            (element).set_attribute_value(("iterate".to_string(), 1));
        }
        if false {
            (element).set_attribute_value(("iterateCount".to_string(), String::new()));
        }
        if false {
            (element).set_attribute_value(("iterateDelta".to_string(), String::new()));
        }
        if false {
            (element).set_attribute_value(("fullPrecision".to_string(), if Default::default() { 1 } else { 0 }));
        }
        if false {
            (element).set_attribute_value(("calcCompleted".to_string(), if Default::default() { 1 } else { 0 }));
        }
        if false {
            (element).set_attribute_value(("calcOnSave".to_string(), if Default::default() { 1 } else { 0 }));
        }
        if false {
            (element).set_attribute_value(("concurrentCalc".to_string(), if Default::default() { 1 } else { 0 }));
        }
        if Default::default() {
            (element).set_attribute_value(("forceFullCalc".to_string(), 1));
        }
        return element;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_workbook_metadata(workbook_root: serde_json::Value, workbook_model: WorkbookModel, sheet_count: i32, diagnostics: LoadDiagnostics, options: LoadOptions) {
        let mut workbook_properties: WorkbookPropertiesModel = Default::default();
        let mut workbook_pr: serde_json::Value = Default::default();
        if false {
            { };
        } else {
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
        let mut protection: serde_json::Value = Default::default();
        if true {
            { };
            { };
            { };
            { };
            { };
        }
        let mut workbook_view: serde_json::Value = Default::default();
        if true {
            { };
            { };
            { };
            { };
            let mut first_sheet: Option<i32> = Self::read_non_negative_int_attribute((workbook_view).clone(), "firstSheet".to_string(), (diagnostics).clone(), (options).clone(), "/xl/workbook.xml".to_string());
            if (first_sheet).is_some() {
                if (first_sheet).unwrap_or_default() >= sheet_count {
                    Self::add_workbook_metadata_issue((diagnostics).clone(), (options).clone(), "/xl/workbook.xml".to_string(), "Workbook firstSheet exceeded the worksheet count and was clamped.".to_string());
                    let mut first_sheet = if sheet_count > 0 { sheet_count - 1 } else { 0 };
                }
                { };
            }
            { };
            { };
            { };
            let mut tab_ratio: Option<i32> = Self::read_non_negative_int_attribute((workbook_view).clone(), "tabRatio".to_string(), (diagnostics).clone(), (options).clone(), "/xl/workbook.xml".to_string());
            if (tab_ratio).is_some() {
                if (tab_ratio).unwrap_or_default() > 1000 {
                    Self::add_workbook_metadata_issue((diagnostics).clone(), (options).clone(), "/xl/workbook.xml".to_string(), "Workbook tabRatio was out of range and was ignored.".to_string());
                } else {
                    { };
                }
            }
            { };
            { };
            { };
            let mut active_tab: Option<i32> = Self::read_non_negative_int_attribute((workbook_view).clone(), "activeTab".to_string(), (diagnostics).clone(), (options).clone(), "/xl/workbook.xml".to_string());
            if (active_tab).is_some() {
                if (active_tab).unwrap_or_default() >= sheet_count {
                    Self::add_workbook_metadata_issue((diagnostics).clone(), (options).clone(), "/xl/workbook.xml".to_string(), "Workbook activeTab exceeded the worksheet count and was ignored.".to_string());
                } else {
                    { };
                }
            }
        }
        let mut calc_pr: serde_json::Value = Default::default();
        if true {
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
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn read_string_attribute(element: serde_json::Value, name: String) -> String {
        return ((String::new()).unwrap_or_else(|| String::new())).trim().to_string();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn read_choice_attribute(element: serde_json::Value, attribute_name: String, diagnostics: LoadDiagnostics, options: LoadOptions, part_uri: String, normalizer: Func<String, String>) -> String {
        let mut attribute: serde_json::Value = Default::default();
        if false {
            return String::new();
        }
        // Unsupported statement: TryStatement
        return Default::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn read_bool_attribute(element: serde_json::Value, attribute_name: String, diagnostics: LoadDiagnostics, options: LoadOptions, default_value: bool, part_uri: String) -> bool {
        let mut value: Option<bool> = Self::read_nullable_bool_attribute((element).clone(), (attribute_name).clone(), (diagnostics).clone(), (options).clone(), (part_uri).clone());
        return (value).unwrap_or_else(|| default_value);
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn read_nullable_bool_attribute(element: serde_json::Value, attribute_name: String, diagnostics: LoadDiagnostics, options: LoadOptions, part_uri: String) -> Option<bool> {
        let mut attribute: serde_json::Value = Default::default();
        if false {
            return Some(Default::default());
        }
        let mut value: Ref<bool> = Ref::<bool>::default();
        if Self::try_read_boolean((attribute.value).clone(), (value).clone()) {
            return Some(value.value);
        }
        Self::add_workbook_metadata_issue((diagnostics).clone(), (options).clone(), (part_uri).clone(), format!("{}{}", format!("{}{}", "Workbook metadata attribute '".to_string(), attribute_name), "' had an invalid Boolean value and was ignored.".to_string()));
        return Some(Default::default());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn read_non_negative_int_attribute(element: serde_json::Value, attribute_name: String, diagnostics: LoadDiagnostics, options: LoadOptions, part_uri: String) -> Option<i32> {
        let mut attribute: serde_json::Value = Default::default();
        if false {
            return Some(Default::default());
        }
        let mut value: Ref<i32> = Ref::<i32>::default();
        if (attribute.value).parse::<i32>().is_ok() && (value.value >= 0) {
            return Some(value.value);
        }
        Self::add_workbook_metadata_issue((diagnostics).clone(), (options).clone(), (part_uri).clone(), format!("{}{}", format!("{}{}", "Workbook metadata attribute '".to_string(), attribute_name), "' had an invalid integer value and was ignored.".to_string()));
        return Some(Default::default());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn read_non_negative_double_attribute(element: serde_json::Value, attribute_name: String, diagnostics: LoadDiagnostics, options: LoadOptions, part_uri: String) -> Option<f64> {
        let mut attribute: serde_json::Value = Default::default();
        if false {
            return Some(Default::default());
        }
        let mut value: Ref<f64> = Ref::<f64>::default();
        if (attribute.value).parse::<f64>().is_ok() && (value.value >= 0.0) {
            return Some(value.value);
        }
        Self::add_workbook_metadata_issue((diagnostics).clone(), (options).clone(), (part_uri).clone(), format!("{}{}", format!("{}{}", "Workbook metadata attribute '".to_string(), attribute_name), "' had an invalid numeric value and was ignored.".to_string()));
        return Some(Default::default());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn try_read_boolean(raw_value: String, mut value: Ref<bool>) -> bool {
        if (raw_value == "1".to_string()) || raw_value.eq_ignore_ascii_case("true") {
            value.value = true;
            return true;
        }
        if (raw_value == "0".to_string()) || raw_value.eq_ignore_ascii_case("false") {
            value.value = false;
            return true;
        }
        value.value = false;
        return false;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn add_workbook_metadata_issue(diagnostics: LoadDiagnostics, options: LoadOptions, part_uri: String, message: String) {
        { };
    }

}

