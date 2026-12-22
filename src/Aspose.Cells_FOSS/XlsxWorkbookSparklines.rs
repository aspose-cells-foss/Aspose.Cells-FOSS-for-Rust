use super::*;

fn validate_location_range(value: &str) -> Result<(), CellsError> {
    if parse_a1_range(value).is_ok() || parse_cell_ref_a1(value).is_ok() {
        Ok(())
    } else {
        Err(CellsError::InvalidCellReference(value.to_string()))
    }
}

pub(crate) fn worksheet_uses_sparklines(worksheet: &Worksheet) -> bool {
    !worksheet.sparkline_groups.is_empty()
}

pub(crate) fn worksheet_sparklines_xml(worksheet: &Worksheet) -> Option<String> {
    if let Some((groups, original)) = &worksheet.original_sparklines {
        if groups == &worksheet.sparkline_groups {
            return Some(original.clone());
        }
    }
    if !worksheet_uses_sparklines(worksheet) {
        return None;
    }

    let mut xml = String::from(
        r#"<ext uri="{05C60535-1F16-4fd2-B633-F4F36F0B64E0}" xmlns:x14="http://schemas.microsoft.com/office/spreadsheetml/2009/9/main"><x14:sparklineGroups xmlns:xm="http://schemas.microsoft.com/office/excel/2006/main">"#,
    );
    for group in &worksheet.sparkline_groups {
        xml.push_str(r#"<x14:sparklineGroup"#);
        if !matches!(group.sparkline_type, SparklineType::Line) {
            xml.push_str(&format!(
                r#" type="{}""#,
                sparkline_type_to_xml(&group.sparkline_type)
            ));
        }
        xml.push_str(r#" displayEmptyCellsAs="gap">"#);
        for (color, rgb) in [
            ("colorSeries", "FF376092"),
            ("colorNegative", "FFD00000"),
            ("colorAxis", "FF000000"),
            ("colorMarkers", "FFD00000"),
            ("colorFirst", "FFD00000"),
            ("colorLast", "FFD00000"),
            ("colorHigh", "FFD00000"),
            ("colorLow", "FFD00000"),
        ] {
            xml.push_str(&format!(r#"<x14:{color} rgb="{rgb}"/>"#));
        }
        xml.push_str("<x14:sparklines>");
        for (data_range, location_ref) in sparkline_entries_for_group(group) {
            xml.push_str("<x14:sparkline>");
            xml.push_str(&format!(r#"<xm:f>{}</xm:f>"#, xml_escape(&data_range)));
            xml.push_str(&format!(
                r#"<xm:sqref>{}</xm:sqref>"#,
                xml_escape(&location_ref)
            ));
            xml.push_str("</x14:sparkline>");
        }
        xml.push_str("</x14:sparklines></x14:sparklineGroup>");
    }
    xml.push_str("</x14:sparklineGroups></ext>");
    Some(xml)
}

pub(crate) fn apply_sparklines_from_xml(
    worksheet: &mut Worksheet,
    doc: &roxmltree::Document<'_>,
) -> Result<(), CellsError> {
    worksheet.sparkline_groups.clear();
    worksheet.original_sparklines = None;
    for group in doc
        .descendants()
        .filter(|node| node.tag_name().name() == "sparklineGroup")
    {
        let sparkline_type = sparkline_type_from_xml(group.attribute("type").unwrap_or("line"));
        let mut sparkline_entries = Vec::new();
        for sparkline in group
            .children()
            .filter(|node| node.tag_name().name() == "sparklines")
            .flat_map(|node| {
                node.children()
                    .filter(|child| child.tag_name().name() == "sparkline")
            })
        {
            let data_range = sparkline
                .children()
                .find(|node| node.tag_name().name() == "f")
                .and_then(|node| node.text())
                .unwrap_or_default()
                .trim()
                .to_string();
            let location_range = sparkline
                .children()
                .find(|node| node.tag_name().name() == "sqref")
                .and_then(|node| node.text())
                .unwrap_or_default()
                .trim()
                .to_string();
            if data_range.is_empty() || location_range.is_empty() {
                continue;
            }
            validate_location_range(&location_range)?;
            sparkline_entries.push((
                normalize_sparkline_data_range(data_range)?,
                normalize_sparkline_location_range(location_range)?,
            ));
        }
        if let Some((data_range, location_range)) = combine_sparkline_entries(&sparkline_entries) {
            worksheet.sparkline_groups.push(SparklineGroupData {
                sparkline_type: sparkline_type.clone(),
                data_range,
                location_range,
            });
        } else {
            for (data_range, location_range) in sparkline_entries {
                worksheet.sparkline_groups.push(SparklineGroupData {
                    sparkline_type: sparkline_type.clone(),
                    data_range,
                    location_range,
                });
            }
        }
    }
    // The editable model only covers type and ranges. Preserve the original
    // colors, axes and even empty sparklines when the groups are unchanged.
    if let Some(ext) = doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("extLst"))
        .flat_map(|n| n.children())
        .find(|n| n.has_tag_name("ext") && n.children().any(|c| c.has_tag_name("sparklineGroups")))
    {
        let xml = xlsx_workbook_serializer::namespaced_xml_fragment(doc.input_text(), ext)?;
        worksheet.original_sparklines = Some((worksheet.sparkline_groups.clone(), xml));
    }
    Ok(())
}

fn sparkline_entries_for_group(group: &SparklineGroupData) -> Vec<(String, String)> {
    let Ok(location_cells) = expand_location_refs(&group.location_range) else {
        return vec![(group.data_range.clone(), group.location_range.clone())];
    };
    if location_cells.len() <= 1 {
        return vec![(group.data_range.clone(), group.location_range.clone())];
    }

    let Ok(Some((sheet_name, data_range))) = split_sheet_qualified_range(&group.data_range) else {
        return vec![(group.data_range.clone(), group.location_range.clone())];
    };

    if location_cells
        .iter()
        .all(|cell| cell.column == location_cells[0].column)
    {
        let expected_count = (data_range.end.row - data_range.start.row + 1) as usize;
        if expected_count == location_cells.len() {
            return location_cells
                .iter()
                .enumerate()
                .map(|(index, location)| {
                    let row = data_range.start.row + index as u32;
                    let source = format!(
                        "{sheet_name}!{}:{}",
                        to_a1_address(row, data_range.start.column),
                        to_a1_address(row, data_range.end.column)
                    );
                    (source, to_a1_address(location.row, location.column))
                })
                .collect();
        }
    }

    if location_cells
        .iter()
        .all(|cell| cell.row == location_cells[0].row)
    {
        let expected_count = (data_range.end.column - data_range.start.column + 1) as usize;
        if expected_count == location_cells.len() {
            return location_cells
                .iter()
                .enumerate()
                .map(|(index, location)| {
                    let column = data_range.start.column + index as u32;
                    let source = format!(
                        "{sheet_name}!{}:{}",
                        to_a1_address(data_range.start.row, column),
                        to_a1_address(data_range.end.row, column)
                    );
                    (source, to_a1_address(location.row, location.column))
                })
                .collect();
        }
    }

    vec![(group.data_range.clone(), group.location_range.clone())]
}

fn expand_location_refs(value: &str) -> Result<Vec<CellRef>, CellsError> {
    if let Ok(cell) = parse_cell_ref_a1(value) {
        return Ok(vec![cell]);
    }
    let range = parse_a1_range(value)?;
    let mut refs = Vec::new();
    if range.start.column == range.end.column {
        for row in range.start.row..=range.end.row {
            refs.push(CellRef {
                row,
                column: range.start.column,
            });
        }
        return Ok(refs);
    }
    if range.start.row == range.end.row {
        for column in range.start.column..=range.end.column {
            refs.push(CellRef {
                row: range.start.row,
                column,
            });
        }
        return Ok(refs);
    }
    Err(CellsError::InvalidInput(
        "location_range must be a single row or single column range.".to_string(),
    ))
}

fn split_sheet_qualified_range(value: &str) -> Result<Option<(String, CellRange)>, CellsError> {
    let Some((sheet_name, range_text)) = value.rsplit_once('!') else {
        return Ok(None);
    };
    Ok(Some((
        sheet_name.to_string(),
        parse_a1_range(&range_text.replace('$', ""))?,
    )))
}

fn combine_sparkline_entries(entries: &[(String, String)]) -> Option<(String, String)> {
    if entries.is_empty() {
        return None;
    }
    if entries.len() == 1 {
        return Some((entries[0].0.clone(), entries[0].1.clone()));
    }

    let location_cells = entries
        .iter()
        .map(|(_, location)| parse_cell_ref_a1(location).ok())
        .collect::<Option<Vec<_>>>()?;
    let data_ranges = entries
        .iter()
        .map(|(data, _)| split_sheet_qualified_range(data).ok().flatten())
        .collect::<Option<Vec<_>>>()?;

    let sheet_name = data_ranges.first()?.0.clone();
    if data_ranges
        .iter()
        .any(|(candidate, _)| *candidate != sheet_name)
    {
        return None;
    }

    if location_cells
        .iter()
        .all(|cell| cell.column == location_cells[0].column)
    {
        let contiguous_locations = location_cells
            .windows(2)
            .all(|pair| pair[1].row == pair[0].row + 1 && pair[1].column == pair[0].column);
        let contiguous_data = data_ranges.windows(2).all(|pair| {
            let left = &pair[0].1;
            let right = &pair[1].1;
            left.start.column == right.start.column
                && left.end.column == right.end.column
                && right.start.row == left.start.row + 1
                && right.end.row == left.end.row + 1
        });
        if contiguous_locations && contiguous_data {
            let first_data = data_ranges.first()?.1;
            let last_data = data_ranges.last()?.1;
            return Some((
                format!(
                    "{sheet_name}!{}:{}",
                    to_a1_address(first_data.start.row, first_data.start.column),
                    to_a1_address(last_data.end.row, last_data.end.column)
                ),
                format!(
                    "{}:{}",
                    to_a1_address(location_cells.first()?.row, location_cells.first()?.column),
                    to_a1_address(location_cells.last()?.row, location_cells.last()?.column)
                ),
            ));
        }
    }

    if location_cells
        .iter()
        .all(|cell| cell.row == location_cells[0].row)
    {
        let contiguous_locations = location_cells
            .windows(2)
            .all(|pair| pair[1].column == pair[0].column + 1 && pair[1].row == pair[0].row);
        let contiguous_data = data_ranges.windows(2).all(|pair| {
            let left = &pair[0].1;
            let right = &pair[1].1;
            left.start.row == right.start.row
                && left.end.row == right.end.row
                && right.start.column == left.start.column + 1
                && right.end.column == left.end.column + 1
        });
        if contiguous_locations && contiguous_data {
            let first_data = data_ranges.first()?.1;
            let last_data = data_ranges.last()?.1;
            return Some((
                format!(
                    "{sheet_name}!{}:{}",
                    to_a1_address(first_data.start.row, first_data.start.column),
                    to_a1_address(last_data.end.row, last_data.end.column)
                ),
                format!(
                    "{}:{}",
                    to_a1_address(location_cells.first()?.row, location_cells.first()?.column),
                    to_a1_address(location_cells.last()?.row, location_cells.last()?.column)
                ),
            ));
        }
    }

    None
}
