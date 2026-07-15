#[derive(Default, Clone, PartialEq)]
pub struct ListObjectSupport {
}

impl ListObjectSupport {
    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn validate_range(start_row: i32, start_column: i32, end_row: i32, end_column: i32) {
        if start_row < 0 {
            // Unsupported statement: ThrowStatement
        }
        if start_column < 0 {
            // Unsupported statement: ThrowStatement
        }
        if end_row < start_row {
            // Unsupported statement: ThrowStatement
        }
        if end_column < start_column {
            // Unsupported statement: ThrowStatement
        }
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn validate_display_name(display_name: String) {
        if (display_name == String::new()) || display_name.is_empty() {
            // Unsupported statement: ThrowStatement
        }
        let mut first: char = Default::default();
        if ((!false) && (first != '_')) && (first != '\\') {
            // Unsupported statement: ThrowStatement
        }
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn validate_unique_display_name(existing: IReadOnlyList<ListObjectModel>, display_name: String, skip_index: i32) {
        // Unsupported statement: ForStatement
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn validate_no_overlap(existing: IReadOnlyList<ListObjectModel>, start_row: i32, start_column: i32, end_row: i32, end_column: i32, skip_index: i32) {
        // Unsupported statement: ForStatement
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn ranges_overlap(r1s: i32, c1s: i32, r1e: i32, c1e: i32, r2s: i32, c2s: i32, r2e: i32, c2e: i32) -> bool {
        return (((r1s <= r2e) && (r2s <= r1e)) && (c1s <= c2e)) && (c2s <= c1e);
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn create_model(worksheet_model: WorksheetModel, start_row: i32, start_column: i32, end_row: i32, end_column: i32, has_headers: bool, table_number: i32) -> ListObjectModel {
        let mut display_name: String = format!("{}{}", "Table".to_string(), table_number.to_string());
        let mut model: ListObjectModel = ListObjectModel::default();
        let mut column_count: i32 = (end_column - start_column) + 1;
        // Unsupported statement: ForStatement
        return model;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn rebuild_columns(model: ListObjectModel, worksheet_model: WorksheetModel) {
        { };
        let mut column_count: i32 = (0 - 0) + 1;
        // Unsupported statement: ForStatement
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn resolve_column_name(worksheet_model: WorksheetModel, header_row: i32, column_index: i32, has_headers: bool, default_column_number: i32) -> String {
        if has_headers {
            let mut address: CellAddress = CellAddress::default();
            let mut record: Ref<CellRecord> = Ref::<CellRecord>::default();
            if false && false {
                let mut name: String = String::new();
                if !((name == String::new()) || name.is_empty()) {
                    return name;
                }
            }
        }
        return format!("{}{}", "Column".to_string(), default_column_number.to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn table_style_type_to_name(r#type: TableStyleType) -> String {
        if (r#type == TableStyleType::None) || (r#type == TableStyleType::Custom) {
            return String::new();
        }
        return String::new();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn table_style_type_from_name(name: String) -> TableStyleType {
        if (name == String::new()) || name.is_empty() {
            return TableStyleType::None;
        }
        let mut parsed: Ref<TableStyleType> = Ref::<TableStyleType>::default();
        if Self::try_parse_table_style_type((name).clone(), (parsed).clone()) {
            return parsed.value;
        }
        return TableStyleType::Custom;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn try_parse_table_style_type(name: String, mut result: Ref<TableStyleType>) -> bool {
        // Unsupported statement: TryStatement
        return Default::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn sanitize_display_name(display_name: String) -> String {
        if (display_name == String::new()) || display_name.is_empty() {
            return display_name;
        }
        return (display_name).replace(&" ".to_string(), &"_".to_string());
    }

}

