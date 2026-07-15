#[derive(Default, Clone, PartialEq)]
pub struct XlsxWorkbookDefinedNames {
}

impl XlsxWorkbookDefinedNames {
    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_defined_names(model: WorkbookModel) -> serde_json::Value {
        let mut defined_names: Vec<serde_json::Value> = Vec::<serde_json::Value>::default();
        let mut page_setup_defined_names: serde_json::Value = Default::default();
        if true {
            // Unsupported statement: ForEachStatement
        }
        let mut auto_filter_defined_names: serde_json::Value = Self::build_auto_filter_defined_names((model).clone());
        if true {
            // Unsupported statement: ForEachStatement
        }
        // Unsupported statement: ForStatement
        if ((defined_names).len() as i32) == 0 {
            return Default::default();
        }
        return serde_json::Value::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_workbook_defined_names(workbook_root: serde_json::Value, workbook_model: WorkbookModel, sheet_count: i32, diagnostics: LoadDiagnostics, options: LoadOptions) {
        // Unsupported statement: ForEachStatement
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn contains_duplicate(defined_names: IReadOnlyList<DefinedNameModel>, name: String, local_sheet_index: Option<i32>) -> bool {
        // Unsupported statement: ForStatement
        return false;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn add_invalid_defined_name_issue(diagnostics: LoadDiagnostics, options: LoadOptions, message: String) {
        { };
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn handle_invalid_defined_name(options: LoadOptions, message: String) {
        if Default::default() {
            // Unsupported statement: ThrowStatement
        }
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_auto_filter_defined_names(model: WorkbookModel) -> serde_json::Value {
        let mut defined_names: Vec<serde_json::Value> = Vec::<serde_json::Value>::default();
        // Unsupported statement: ForStatement
        return if ((defined_names).len() as i32) == 0 { Default::default() } else { serde_json::Value::default() };
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn qualify_auto_filter_range(sheet_name: String, range: String) -> String {
        let mut parts: Vec<String> = (range).split(':').map(|s| s.to_string()).collect::<Vec<String>>();
        if parts.len() == 1 {
            return format!("{}{}", format!("{}{}", String::new(), "!".to_string()), String::new());
        }
        if parts.len() != 2 {
            // Unsupported statement: ThrowStatement
        }
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", String::new(), "!".to_string()), String::new()), ":".to_string()), String::new());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn quote_worksheet_name(sheet_name: String) -> String {
        return format!("{}{}", format!("{}{}", "'".to_string(), (sheet_name).replace(&"'".to_string(), &"''".to_string())), "'".to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn to_absolute_cell_reference(value: String) -> String {
        let mut address: CellAddress = Default::default();
        // Unsupported statement: TryStatement
        let mut reference: String = address.to_string();
        let mut split_index: i32 = 0;
        // Unsupported statement: WhileStatement
        return format!("{}{}", format!("{}{}", format!("{}{}", "$".to_string(), (reference).chars().skip(0 as usize).take((split_index).clone() as usize).collect::<String>()), "$".to_string()), (reference).chars().skip((split_index).clone() as usize).collect::<String>());
    }

}

