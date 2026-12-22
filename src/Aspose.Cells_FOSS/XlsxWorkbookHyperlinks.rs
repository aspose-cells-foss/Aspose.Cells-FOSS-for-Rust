use super::*;

const HYPERLINK_REL_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink";

pub(crate) fn worksheet_uses_relationship_namespace(worksheet: &Worksheet) -> bool {
    worksheet_uses_comments(worksheet)
        || worksheet_legacy_drawing_xml(worksheet).is_some()
        || !worksheet.raw_objects_xml.is_empty()
        || worksheet.header_footer_drawing_id.is_some()
        || worksheet_uses_tables(worksheet)
        || worksheet_uses_pictures(worksheet)
        || worksheet
            .page_setup
            .model
            .printer_settings_relationship_id
            .is_some()
        || worksheet
            .hyperlinks
            .iter()
            .any(|hyperlink| hyperlink.address.is_some() && hyperlink.sub_address.is_none())
}

pub(crate) fn worksheet_hyperlinks_xml(worksheet: &Worksheet) -> Option<String> {
    let persisted = ordered_hyperlinks(&worksheet.hyperlinks);
    if persisted.is_empty() {
        return None;
    }

    let mut xml = String::from("<hyperlinks>");
    let mut relationship_id = 1usize;
    for hyperlink in persisted {
        xml.push_str(&format!(
            r#"<hyperlink ref="{}""#,
            hyperlink_area(hyperlink)
        ));
        if let Some(sub_address) = hyperlink.sub_address.as_deref() {
            xml.push_str(&format!(r#" location="{}""#, xml_escape(sub_address)));
        } else if hyperlink.address.is_some() {
            relationship_id = next_hyperlink_relationship_id(worksheet, relationship_id);
            xml.push_str(&format!(r#" r:id="rId{relationship_id}""#));
            relationship_id += 1;
        }
        if let Some(display) = hyperlink.text_to_display.as_deref() {
            xml.push_str(&format!(r#" display="{}""#, xml_escape(display)));
        }
        if let Some(screen_tip) = hyperlink.screen_tip.as_deref() {
            xml.push_str(&format!(r#" tooltip="{}""#, xml_escape(screen_tip)));
        }
        xml.push_str("/>");
    }
    xml.push_str("</hyperlinks>");
    Some(xml)
}

pub(crate) fn hyperlink_relationship_entries(worksheet: &Worksheet) -> Vec<String> {
    let persisted = ordered_hyperlinks(&worksheet.hyperlinks);
    let mut rels = Vec::new();
    let mut relationship_id = 1usize;
    for hyperlink in persisted {
        if let Some(address) = hyperlink.address.as_deref() {
            relationship_id = next_hyperlink_relationship_id(worksheet, relationship_id);
            rels.push(format!(
                r#"<Relationship Id="rId{relationship_id}" Type="{HYPERLINK_REL_TYPE}" Target="{}" TargetMode="External"/>"#,
                xml_escape(address)
            ));
            relationship_id += 1;
        }
    }
    rels
}

fn next_hyperlink_relationship_id(worksheet: &Worksheet, mut number: usize) -> usize {
    loop {
        let id = format!("rId{number}");
        if !worksheet
            .control_relationships
            .iter()
            .chain(&worksheet.pivot_table_relationships)
            .any(|rel| rel.id == id)
            && worksheet.original_comment_vml_relationship_id.as_deref() != Some(&id)
            && worksheet.original_comments_relationship_id.as_deref() != Some(&id)
            && worksheet.original_drawing_relationship_id.as_deref() != Some(&id)
        {
            return number;
        }
        number += 1;
    }
}

pub(crate) fn load_hyperlinks_for_worksheet(
    worksheet: &mut Worksheet,
    worksheet_xml: &str,
    worksheet_rels_xml: Option<&str>,
) -> Result<(), CellsError> {
    let doc = roxmltree::Document::parse(worksheet_xml)
        .map_err(|_| CellsError::Unsupported("xlsx load"))?;
    let rels = worksheet_rels_xml
        .map(parse_workbook_relationships)
        .transpose()?
        .unwrap_or_default();
    worksheet.hyperlinks.clear();

    for node in doc.descendants().filter(|n| n.has_tag_name("hyperlink")) {
        let reference = node.attribute("ref").unwrap_or_default();
        let range = if reference.contains(':') {
            parse_a1_range(reference)?
        } else {
            let (row, column) = parse_a1_address(reference)?;
            CellRange {
                start: CellRef { row, column },
                end: CellRef { row, column },
            }
        };
        let mut hyperlink = HyperlinkData {
            first_row: range.start.row,
            first_column: range.start.column,
            total_rows: range.end.row - range.start.row + 1,
            total_columns: range.end.column - range.start.column + 1,
            text_to_display: normalize_hyperlink_text(
                node.attribute("display").unwrap_or_default(),
            ),
            screen_tip: normalize_hyperlink_text(node.attribute("tooltip").unwrap_or_default()),
            ..Default::default()
        };
        if let Some(location) = node.attribute("location") {
            hyperlink.sub_address = Some(location.to_string());
        } else if let Some(rid) = node
            .attribute((
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
                "id",
            ))
            .or_else(|| node.attribute("r:id"))
        {
            if let Some(target) = rels.get(rid) {
                hyperlink.address = Some(target.clone());
            }
        }
        worksheet.hyperlinks.push(hyperlink);
    }

    Ok(())
}

fn ordered_hyperlinks(hyperlinks: &[HyperlinkData]) -> Vec<&HyperlinkData> {
    let mut items = hyperlinks
        .iter()
        .filter(|link| {
            link.address.is_some()
                || link.sub_address.is_some()
                || link.screen_tip.is_some()
                || link.text_to_display.is_some()
        })
        .collect::<Vec<_>>();
    items.sort_by_key(|item| {
        (
            item.first_row,
            item.first_column,
            item.total_rows,
            item.total_columns,
        )
    });
    items
}
