use super::*;

const TABLE_REL_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/table";
const TABLE_CONTENT_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.table+xml";

pub(crate) fn worksheet_uses_tables(worksheet: &Worksheet) -> bool {
    !worksheet.tables.is_empty()
}

pub(crate) fn table_content_type() -> &'static str {
    TABLE_CONTENT_TYPE
}

pub(crate) fn table_part_path(sheet_index: usize, table_index: usize) -> String {
    format!("xl/tables/table{}_{}.xml", sheet_index, table_index + 1)
}

pub(crate) fn table_relationship_entries(worksheet: &Worksheet, sheet_index: usize) -> Vec<String> {
    worksheet
        .tables
        .iter()
        .enumerate()
        .map(|(index, _)| {
            format!(
                r#"<Relationship Id="rIdTable{}" Type="{TABLE_REL_TYPE}" Target="../tables/table{}_{}.xml"/>"#,
                index + 1,
                sheet_index,
                index + 1
            )
        })
        .collect()
}

pub(crate) fn worksheet_table_parts_xml(worksheet: &Worksheet) -> Option<String> {
    if !worksheet_uses_tables(worksheet) {
        return None;
    }
    let mut xml = format!(r#"<tableParts count="{}">"#, worksheet.tables.len());
    for (index, _) in worksheet.tables.iter().enumerate() {
        xml.push_str(&format!(r#"<tablePart r:id="rIdTable{}"/>"#, index + 1));
    }
    xml.push_str("</tableParts>");
    Some(xml)
}

pub(crate) fn worksheet_table_xml(table: &ListObjectData, table_id: usize) -> String {
    let display_name = xml_escape(&table.display_name);
    let table_ref = list_object_ref(table);
    let header_row_count = if table.has_headers { "1" } else { "0" };
    let comment_attr = if table.comment.is_empty() {
        String::new()
    } else {
        format!(r#" comment="{}""#, xml_escape(&table.comment))
    };
    let totals_row_attr = if table.show_totals {
        r#" totalsRowCount="1""#
    } else {
        r#" totalsRowShown="0""#
    };
    let auto_filter_ref = if table.show_totals && table.end_row > table.start_row {
        format!(
            "{}:{}",
            to_a1_address(table.start_row, table.start_column),
            to_a1_address(table.end_row - 1, table.end_column)
        )
    } else {
        table_ref.clone()
    };
    let auto_filter = if table.show_auto_filter && table.has_headers {
        format!(r#"<autoFilter ref="{auto_filter_ref}"/>"#)
    } else {
        String::new()
    };
    let resolved_style_name = if !table.table_style_name.is_empty() {
        Some(table.table_style_name.as_str())
    } else {
        table_style_type_to_name(&table.table_style_type)
    };
    let style_info = if let Some(style_name) = resolved_style_name {
        format!(
            r#"<tableStyleInfo name="{}" showFirstColumn="{}" showLastColumn="{}" showRowStripes="{}" showColumnStripes="{}"/>"#,
            xml_escape(style_name),
            if table.show_first_column { "1" } else { "0" },
            if table.show_last_column { "1" } else { "0" },
            if table.show_row_stripes { "1" } else { "0" },
            if table.show_column_stripes { "1" } else { "0" }
        )
    } else {
        String::new()
    };
    let mut columns = format!(r#"<tableColumns count="{}">"#, table.columns.len());
    for (index, column) in table.columns.iter().enumerate() {
        let mut attrs = format!(r#" id="{}" name="{}""#, index + 1, xml_escape(&column.name));
        if column.totals_calculation != TotalsCalculation::None {
            attrs.push_str(&format!(
                r#" totalsRowFunction="{}""#,
                totals_calculation_to_string(column.totals_calculation.clone())
            ));
        }
        if column.totals_calculation == TotalsCalculation::None
            && !column.totals_row_label.is_empty()
        {
            attrs.push_str(&format!(
                r#" totalsRowLabel="{}""#,
                xml_escape(&column.totals_row_label)
            ));
        }
        if !column.totals_row_formula.is_empty() {
            columns.push_str(&format!(
                r#"<tableColumn{attrs}><totalsRowFormula>{}</totalsRowFormula></tableColumn>"#,
                xml_escape(&column.totals_row_formula)
            ));
        } else {
            columns.push_str(&format!(r#"<tableColumn{attrs}/>"#));
        }
    }
    columns.push_str("</tableColumns>");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><table xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" id="{table_id}" name="{display_name}" displayName="{display_name}" ref="{table_ref}" headerRowCount="{header_row_count}"{totals_row_attr}{comment_attr}>{auto_filter}{columns}{style_info}</table>"#
    )
}

pub(crate) fn load_tables_for_worksheet(
    worksheet: &mut Worksheet,
    worksheet_xml: &str,
    worksheet_rels_xml: Option<&str>,
    mut table_loader: impl FnMut(&str) -> Option<String>,
) -> Result<(), CellsError> {
    worksheet.tables.clear();
    let doc = roxmltree::Document::parse(worksheet_xml)
        .map_err(|_| CellsError::Unsupported("xlsx load"))?;
    let rels = worksheet_rels_xml
        .map(parse_workbook_relationships)
        .transpose()?
        .unwrap_or_default();

    for table_part in doc
        .descendants()
        .filter(|node| node.has_tag_name("tablePart"))
    {
        let rid = table_part
            .attribute((
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
                "id",
            ))
            .or_else(|| table_part.attribute("r:id"));
        let Some(target) = rid.and_then(|rid| rels.get(rid)) else {
            continue;
        };
        let Some(table_xml) = table_loader(target) else {
            continue;
        };
        if let Some(table) = parse_table_xml(&table_xml)? {
            worksheet.tables.push(table);
        }
    }

    Ok(())
}

fn parse_table_xml(table_xml: &str) -> Result<Option<ListObjectData>, CellsError> {
    let doc =
        roxmltree::Document::parse(table_xml).map_err(|_| CellsError::Unsupported("xlsx load"))?;
    let Some(root) = doc.descendants().find(|node| node.has_tag_name("table")) else {
        return Ok(None);
    };
    let table_ref = root.attribute("ref").unwrap_or_default();
    let range = parse_a1_range(table_ref)?;
    let has_headers = root
        .attribute("headerRowCount")
        .map(|value| value != "0")
        .unwrap_or(true);
    let show_totals = root
        .attribute("totalsRowCount")
        .and_then(|value| value.parse::<u32>().ok())
        .map(|value| value > 0)
        .or_else(|| root.attribute("totalsRowShown").map(|value| value != "0"))
        .unwrap_or(false);
    let show_auto_filter = root
        .descendants()
        .any(|node| node.has_tag_name("autoFilter"));
    let style_info = root
        .descendants()
        .find(|node| node.has_tag_name("tableStyleInfo"));
    let style_name = style_info
        .and_then(|node| node.attribute("name"))
        .unwrap_or_default()
        .to_string();
    let style = table_style_type_from_name(&style_name);
    let show_first_column = style_info
        .and_then(|node| node.attribute("showFirstColumn"))
        .map(|value| value != "0")
        .unwrap_or(false);
    let show_last_column = style_info
        .and_then(|node| node.attribute("showLastColumn"))
        .map(|value| value != "0")
        .unwrap_or(false);
    let show_row_stripes = style_info
        .and_then(|node| node.attribute("showRowStripes"))
        .map(|value| value != "0")
        .unwrap_or(true);
    let show_column_stripes = style_info
        .and_then(|node| node.attribute("showColumnStripes"))
        .map(|value| value != "0")
        .unwrap_or(false);
    let column_count = range.end.column - range.start.column + 1;
    let mut columns = Vec::new();
    for column_node in root
        .descendants()
        .filter(|node| node.has_tag_name("tableColumn"))
    {
        columns.push(ListColumnData {
            name: column_node
                .attribute("name")
                .unwrap_or_default()
                .to_string(),
            totals_calculation: totals_calculation_from_string(
                column_node.attribute("totalsRowFunction").unwrap_or("none"),
            ),
            totals_row_label: column_node
                .attribute("totalsRowLabel")
                .unwrap_or_default()
                .to_string(),
            totals_row_formula: column_node
                .children()
                .find(|node| node.has_tag_name("totalsRowFormula"))
                .and_then(|node| node.text())
                .or_else(|| column_node.attribute("totalsRowFormula"))
                .unwrap_or_default()
                .to_string(),
        });
    }
    if columns.is_empty() {
        columns = default_list_columns(column_count);
    }

    Ok(Some(ListObjectData {
        original_table_id: root
            .attribute("id")
            .and_then(|value| value.parse::<usize>().ok()),
        start_row: range.start.row,
        start_column: range.start.column,
        end_row: range.end.row,
        end_column: range.end.column,
        has_headers,
        show_totals,
        display_name: root
            .attribute("displayName")
            .unwrap_or("Table1")
            .to_string(),
        comment: root.attribute("comment").unwrap_or_default().to_string(),
        show_auto_filter,
        table_style_type: style,
        table_style_name: style_name,
        show_first_column,
        show_last_column,
        show_row_stripes,
        show_column_stripes,
        columns,
    }))
}
