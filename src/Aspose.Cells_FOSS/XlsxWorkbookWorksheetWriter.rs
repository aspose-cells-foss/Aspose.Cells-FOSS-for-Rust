use super::*;

pub(crate) fn normalize_formula(value: String) -> String {
    value.trim_start_matches('=').to_string()
}

pub(crate) fn formula_cached_value_xml(value: &CellValue, date_system: DateSystem) -> String {
    match value {
        CellValue::String(v) => format!("<v>{}</v>", xml_escape(v)),
        CellValue::Error(v) => format!("<v>{}</v>", xml_escape(v)),
        CellValue::Number(v) => format!("<v>{v}</v>"),
        CellValue::Bool(v) => {
            let b = if *v { 1 } else { 0 };
            format!("<v>{b}</v>")
        }
        CellValue::DateTime(v) => {
            let serial = excel_serial_from_datetime(*v, date_system);
            format!("<v>{serial}</v>")
        }
        CellValue::Empty | CellValue::Formula(_) => String::new(),
    }
}

pub(crate) fn freeze_pane_xml(value: FreezePane) -> String {
    let mut attrs = String::new();
    if value.column_split > 0 {
        attrs.push_str(&format!(r#" xSplit="{}""#, value.column_split));
    }
    if value.row_split > 0 {
        attrs.push_str(&format!(r#" ySplit="{}""#, value.row_split));
    }
    let top_left_cell = to_a1_address(value.row_split, value.column_split);
    format!(r#"<pane{attrs} topLeftCell="{top_left_cell}" state="frozen"/>"#)
}

pub(crate) fn column_properties_xml(column: u32, properties: ColumnProperties) -> String {
    let one_based = column + 1;
    let mut attrs = format!(r#" min="{one_based}" max="{one_based}""#);
    if let Some(width) = properties.width {
        attrs.push_str(&format!(r#" width="{width}" customWidth="1""#));
    }
    if properties.hidden {
        attrs.push_str(r#" hidden="1""#);
    }
    format!(r#"<col{attrs}/>"#)
}

pub(crate) fn worksheet_protection_xml(protection: WorksheetProtection) -> Option<String> {
    if !protection.has_stored_state() {
        return None;
    }

    let mut xml = String::from("<sheetProtection");
    if protection.sheet
        || protection.objects
        || protection.scenarios
        || protection.format_cells
        || protection.format_columns
        || protection.format_rows
        || protection.insert_columns
        || protection.insert_rows
        || protection.insert_hyperlinks
        || protection.delete_columns
        || protection.delete_rows
        || protection.select_locked_cells
        || protection.sort
        || protection.auto_filter
        || protection.pivot_tables
        || protection.select_unlocked_cells
    {
        xml.push_str(r#" sheet="1""#);
    }
    if protection.objects {
        xml.push_str(r#" objects="1""#);
    }
    if protection.scenarios {
        xml.push_str(r#" scenarios="1""#);
    }
    if protection.format_cells {
        xml.push_str(r#" formatCells="1""#);
    }
    if protection.format_columns {
        xml.push_str(r#" formatColumns="1""#);
    }
    if protection.format_rows {
        xml.push_str(r#" formatRows="1""#);
    }
    if protection.insert_columns {
        xml.push_str(r#" insertColumns="1""#);
    }
    if protection.insert_rows {
        xml.push_str(r#" insertRows="1""#);
    }
    if protection.insert_hyperlinks {
        xml.push_str(r#" insertHyperlinks="1""#);
    }
    if protection.delete_columns {
        xml.push_str(r#" deleteColumns="1""#);
    }
    if protection.delete_rows {
        xml.push_str(r#" deleteRows="1""#);
    }
    if protection.select_locked_cells {
        xml.push_str(r#" selectLockedCells="1""#);
    }
    if protection.sort {
        xml.push_str(r#" sort="1""#);
    }
    if protection.auto_filter {
        xml.push_str(r#" autoFilter="1""#);
    }
    if protection.pivot_tables {
        xml.push_str(r#" pivotTables="1""#);
    }
    if protection.select_unlocked_cells {
        xml.push_str(r#" selectUnlockedCells="1""#);
    }
    xml.push_str("/>");
    Some(xml)
}

pub(crate) fn style_attribute_for_cell(
    cell_ref: (u32, u32),
    style: Option<&CellStyle>,
    original_cell_style_indices: &BTreeMap<(u32, u32), usize>,
    original_styles: &[CellStyle],
    default_style: &CellStyle,
    style_index_map: &HashMap<CellStyle, usize>,
) -> String {
    let Some(style) = style.filter(|style| *style != default_style) else {
        return String::new();
    };

    if let Some(index) = original_cell_style_indices.get(&cell_ref).copied() {
        if original_styles
            .get(index)
            .is_some_and(|candidate| candidate == style)
        {
            return format!(r#" s="{index}""#);
        }
    }

    style_index_map
        .get(style)
        .map(|index| format!(r#" s="{index}""#))
        .unwrap_or_default()
}
