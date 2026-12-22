use super::*;

const DRAWING_REL_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing";
const IMAGE_REL_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";
const CHART_REL_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart";
const DRAWING_CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.drawing+xml";
const CHART_CONTENT_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.drawingml.chart+xml";
const CHART_EX_CONTENT_TYPE: &str = "application/vnd.ms-office.chartex+xml";

pub(crate) fn worksheet_uses_pictures(worksheet: &Worksheet) -> bool {
    !worksheet.pictures.is_empty()
        || !worksheet.shapes.is_empty()
        || !worksheet.charts.is_empty()
        || (!worksheet.charts_modified && worksheet.original_drawing_xml.is_some())
}

pub(crate) fn drawing_content_type() -> &'static str {
    DRAWING_CONTENT_TYPE
}

pub(crate) fn drawing_part_path(sheet_index: usize) -> String {
    format!("xl/drawings/drawing{sheet_index}.xml")
}

pub(crate) fn worksheet_drawing_part_path(worksheet: &Worksheet, sheet_index: usize) -> String {
    if let Some(chartsheet_data) = worksheet.chartsheet_data.as_ref() {
        if !chartsheet_data.drawing_part_path.is_empty() {
            return chartsheet_data.drawing_part_path.clone();
        }
    }

    worksheet
        .original_drawing_part_path
        .clone()
        .unwrap_or_else(|| drawing_part_path(sheet_index))
}

pub(crate) fn chart_part_path(chart_number: usize) -> String {
    format!("xl/charts/chart{chart_number}.xml")
}

pub(crate) fn chart_ex_part_path(chart_number: usize) -> String {
    format!("xl/charts/chartEx{chart_number}.xml")
}

pub(crate) fn chart_part_paths(workbook: &Workbook) -> Vec<Vec<String>> {
    let charts_by_sheet: Vec<_> = workbook
        .worksheets()
        .iter()
        .map(|sheet| {
            sheet
                .chartsheet_data
                .as_ref()
                .map_or(&sheet.charts, |data| &data.charts)
        })
        .collect();
    let mut used_paths: std::collections::BTreeSet<String> = charts_by_sheet
        .iter()
        .flat_map(|charts| charts.iter())
        .filter(|chart| !chart.target_path.is_empty())
        .map(|chart| chart.target_path.clone())
        .chain(
            workbook
                .preserved_package_parts
                .iter()
                .map(|part| part.path.clone()),
        )
        .collect();
    let mut ordinal = 0;
    charts_by_sheet
        .iter()
        .map(|charts| {
            charts
                .iter()
                .map(|chart| {
                    ordinal += 1;
                    if !chart.target_path.is_empty() {
                        return chart.target_path.clone();
                    }
                    let mut number = ordinal;
                    loop {
                        let path = if chart.relationship_type.ends_with("/chartEx") {
                            chart_ex_part_path(number)
                        } else {
                            chart_part_path(number)
                        };
                        if used_paths.insert(path.clone()) {
                            return path;
                        }
                        number += 1;
                    }
                })
                .collect()
        })
        .collect()
}

pub(crate) fn chart_content_type() -> &'static str {
    CHART_CONTENT_TYPE
}

pub(crate) fn chart_ex_content_type() -> &'static str {
    CHART_EX_CONTENT_TYPE
}

pub(crate) fn chart_relationships_path(chart_path: &str) -> String {
    let normalized = chart_path.replace('\\', "/");
    if let Some((dir, file)) = normalized.rsplit_once('/') {
        format!("{dir}/_rels/{file}.rels")
    } else {
        format!("_rels/{normalized}.rels")
    }
}

pub(crate) fn media_part_path(sheet_index: usize, picture_index: usize, extension: &str) -> String {
    format!(
        "xl/media/image{}_{}.{}",
        sheet_index,
        picture_index + 1,
        normalized_picture_extension(extension)
    )
}

pub(crate) fn worksheet_drawing_xml(worksheet: &Worksheet) -> Option<String> {
    if worksheet_uses_pictures(worksheet) {
        Some(format!(
            r#"<drawing r:id="{}"/>"#,
            worksheet
                .original_drawing_relationship_id
                .as_deref()
                .unwrap_or("rIdDrawing")
        ))
    } else {
        None
    }
}

pub(crate) fn picture_relationship_entries(
    worksheet: &Worksheet,
    sheet_index: usize,
) -> Vec<String> {
    if !worksheet_uses_pictures(worksheet) {
        return Vec::new();
    }

    let drawing_relationship_id = worksheet
        .original_drawing_relationship_id
        .as_deref()
        .unwrap_or("rIdDrawing");
    let drawing_path = worksheet_drawing_part_path(worksheet, sheet_index);

    vec![format!(
        r#"<Relationship Id="{}" Type="{DRAWING_REL_TYPE}" Target="{}"/>"#,
        drawing_relationship_id,
        relationship_target_from("xl/worksheets/sheet.xml", &drawing_path)
    )]
}

pub(crate) fn worksheet_drawing_part_xml(worksheet: &Worksheet) -> Option<String> {
    if !worksheet_uses_pictures(worksheet) {
        return None;
    }

    if let Some(raw_xml) = worksheet.original_drawing_xml.as_ref() {
        if worksheet.charts_modified {
            return updated_chart_drawing(worksheet, raw_xml);
        }
        return Some(normalize_drawing_markup(raw_xml));
    }

    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><xdr:wsDr xmlns:xdr="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart">"#,
    );
    for (index, picture) in worksheet.pictures.iter().enumerate() {
        xml.push_str(&format!(
            r#"<xdr:twoCellAnchor><xdr:from><xdr:col>{}</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>{}</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:from><xdr:to><xdr:col>{}</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>{}</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:to><xdr:pic><xdr:nvPicPr><xdr:cNvPr id="{}" name="{}"/><xdr:cNvPicPr/></xdr:nvPicPr><xdr:blipFill><a:blip r:embed="rId{}"/><a:stretch><a:fillRect/></a:stretch></xdr:blipFill><xdr:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="609600" cy="190500"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></xdr:spPr></xdr:pic><xdr:clientData/></xdr:twoCellAnchor>"#,
            picture.upper_left_column,
            picture.upper_left_row,
            picture.lower_right_column,
            picture.lower_right_row,
            index + 1,
            xml_escape(&picture.name),
            index + 1
        ));
    }
    let picture_count = worksheet.pictures.len();
    for (index, shape) in worksheet.shapes.iter().enumerate() {
        let object_id = picture_count + index + 1;
        if matches!(
            shape.shape_type,
            AutoShapeType::StraightConnector
                | AutoShapeType::BentConnector
                | AutoShapeType::CurvedConnector
        ) {
            xml.push_str(&format!(
                r#"<xdr:twoCellAnchor><xdr:from><xdr:col>{}</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>{}</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:from><xdr:to><xdr:col>{}</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>{}</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:to><xdr:cxnSp><xdr:nvCxnSpPr><xdr:cNvPr id="{}" name="{}"/><xdr:cNvCxnSpPr/></xdr:nvCxnSpPr><xdr:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="609600" cy="190500"/></a:xfrm><a:prstGeom prst="{}"><a:avLst/></a:prstGeom><a:ln w="12700"><a:solidFill><a:srgbClr val="2F528F"/></a:solidFill></a:ln></xdr:spPr></xdr:cxnSp><xdr:clientData/></xdr:twoCellAnchor>"#,
                shape.upper_left_column,
                shape.upper_left_row,
                shape.lower_right_column,
                shape.lower_right_row,
                object_id,
                xml_escape(&shape.name),
                auto_shape_type_to_geometry(shape.shape_type.clone()),
            ));
        } else {
            xml.push_str(&format!(
                r#"<xdr:twoCellAnchor><xdr:from><xdr:col>{}</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>{}</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:from><xdr:to><xdr:col>{}</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>{}</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:to><xdr:sp macro="" textlink=""><xdr:nvSpPr><xdr:cNvPr id="{}" name="{}"/><xdr:cNvSpPr txBox="{}"/></xdr:nvSpPr><xdr:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="609600" cy="190500"/></a:xfrm><a:prstGeom prst="{}"><a:avLst/></a:prstGeom>{}</xdr:spPr>{}</xdr:sp><xdr:clientData/></xdr:twoCellAnchor>"#,
                shape.upper_left_column,
                shape.upper_left_row,
                shape.lower_right_column,
                shape.lower_right_row,
                object_id,
                xml_escape(&shape.name),
                if shape.shape_type == AutoShapeType::TextBox { 1 } else { 0 },
                auto_shape_type_to_geometry(shape.shape_type.clone()),
                // Text boxes stay transparent (their text is what shows); every other
                // autoshape needs an explicit fill + outline or Excel renders it invisible.
                if shape.shape_type == AutoShapeType::TextBox {
                    ""
                } else {
                    r#"<a:solidFill><a:srgbClr val="4472C4"/></a:solidFill><a:ln w="12700"><a:solidFill><a:srgbClr val="2F528F"/></a:solidFill></a:ln>"#
                },
                if shape.shape_type == AutoShapeType::TextBox {
                    r#"<xdr:txBody><a:bodyPr wrap="square"/><a:lstStyle/><a:p/></xdr:txBody>"#
                } else {
                    ""
                }
            ));
        }
    }
    let chart_base = picture_count + worksheet.shapes.len();
    for (index, chart) in worksheet.charts.iter().enumerate() {
        if let Some(raw_anchor_xml) = &chart.drawing_anchor_xml {
            xml.push_str(&normalize_drawing_markup(raw_anchor_xml));
        } else {
            let object_id = chart_base + index + 1;
            xml.push_str(&generated_chart_anchor(chart, object_id));
        }
    }
    xml.push_str("</xdr:wsDr>");
    Some(xml)
}

fn generated_chart_anchor(chart: &ChartData, object_id: usize) -> String {
    format!(
        r#"<xdr:twoCellAnchor><xdr:from><xdr:col>{}</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>{}</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:from><xdr:to><xdr:col>{}</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>{}</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:to><xdr:graphicFrame macro=""><xdr:nvGraphicFramePr><xdr:cNvPr id="{}" name="{}"/><xdr:cNvGraphicFramePr/></xdr:nvGraphicFramePr><xdr:xfrm><a:off x="0" y="0"/><a:ext cx="609600" cy="190500"/></xdr:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" r:id="{}"/></a:graphicData></a:graphic></xdr:graphicFrame><xdr:clientData/></xdr:twoCellAnchor>"#,
        chart.upper_left_column,
        chart.upper_left_row,
        chart.lower_right_column,
        chart.lower_right_row,
        object_id,
        xml_escape(&chart.name),
        chart.drawing_relationship_id
    )
}

fn updated_chart_drawing(worksheet: &Worksheet, raw_xml: &str) -> Option<String> {
    let doc = roxmltree::Document::parse(raw_xml).ok()?;
    let root = doc.root_element();
    let mut edits = Vec::new();
    let mut original_ids = std::collections::BTreeSet::new();
    for frame in root
        .descendants()
        .filter(|node| node.has_tag_name("graphicFrame"))
    {
        let Some(id) = frame
            .descendants()
            .find(|node| node.has_tag_name("chart"))
            .and_then(|node| {
                node.attribute((
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
                    "id",
                ))
            })
        else {
            continue;
        };
        original_ids.insert(id);
        if !worksheet
            .charts
            .iter()
            .any(|chart| chart.drawing_relationship_id == id)
        {
            let parent = frame.parent_element()?;
            // Keep other objects when the chart is inside a group.
            let removed = if matches!(
                parent.tag_name().name(),
                "twoCellAnchor" | "oneCellAnchor" | "absoluteAnchor"
            ) {
                parent
            } else {
                frame
            };
            edits.push((removed.range(), String::new()));
        }
    }
    let mut object_id = root
        .descendants()
        .filter(|node| node.has_tag_name("cNvPr"))
        .filter_map(|node| node.attribute("id").and_then(|id| id.parse::<usize>().ok()))
        .max()
        .unwrap_or(0);
    let mut added = String::new();
    for chart in &worksheet.charts {
        if !original_ids.contains(chart.drawing_relationship_id.as_str()) {
            object_id += 1;
            added.push_str(&generated_chart_anchor(chart, object_id).replacen(
                "<xdr:twoCellAnchor>",
                r#"<xdr:twoCellAnchor xmlns:xdr="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">"#,
                1,
            ));
        }
    }
    if !added.is_empty() {
        let end = root.range().end;
        if raw_xml[..end].ends_with("/>") {
            let start = root.range().start + 1;
            let name = raw_xml[start..]
                .split(|c: char| c.is_whitespace() || c == '/' || c == '>')
                .next()?;
            edits.push((end - 2..end, format!(">{added}</{name}>")));
        } else {
            let close = raw_xml[..end].rfind("</")?;
            edits.push((close..close, added));
        }
    }
    edits.sort_by_key(|(range, _)| range.start);
    let mut xml = raw_xml.to_string();
    for (range, replacement) in edits.into_iter().rev() {
        xml.replace_range(range, &replacement);
    }
    Some(normalize_drawing_markup(&xml))
}

pub(crate) fn worksheet_drawing_relationships_xml(
    worksheet: &Worksheet,
    sheet_index: usize,
    chart_target_paths: &[String],
) -> Result<Option<String>, CellsError> {
    if !worksheet_uses_pictures(worksheet) {
        return Ok(None);
    }

    if let Some(original_rels_xml) = worksheet.original_drawing_relationships_xml.as_ref() {
        if !worksheet.charts_modified {
            return Ok(Some(original_rels_xml.clone()));
        }
    }

    let mut body = String::new();
    let mut namespaces = String::new();
    if let Some(original) = worksheet.original_drawing_relationships_xml.as_deref() {
        let doc = roxmltree::Document::parse(original)
            .map_err(|_| CellsError::Unsupported("drawing relationships"))?;
        for namespace in doc.root_element().namespaces() {
            if let Some(prefix) = namespace.name() {
                namespaces.push_str(&format!(
                    r#" xmlns:{}="{}""#,
                    prefix,
                    xml_escape(namespace.uri())
                ));
            }
        }
        for node in doc
            .root_element()
            .children()
            .filter(roxmltree::Node::is_element)
        {
            let relationship_type = node.attribute("Type").unwrap_or_default();
            if relationship_type != CHART_REL_TYPE
                && relationship_type
                    != "http://schemas.microsoft.com/office/2014/relationships/chartEx"
            {
                body.push_str(&original[node.range()]);
            }
        }
    } else {
        for (index, picture) in worksheet.pictures.iter().enumerate() {
            body.push_str(&format!(
                r#"<Relationship Id="rId{}" Type="{IMAGE_REL_TYPE}" Target="../media/image{}_{}.{}"/>"#,
                index + 1,
                sheet_index,
                index + 1,
                normalized_picture_extension(&picture.extension)
            ));
        }
    }
    for (index, _) in worksheet.charts.iter().enumerate() {
        let chart = &worksheet.charts[index];
        if chart.drawing_relationship_id.trim().is_empty() {
            return Err(CellsError::InvalidInput(
                "Chart drawing relationship id cannot be empty during save.".to_string(),
            ));
        }
        let target_path = chart_target_paths
            .get(index)
            .cloned()
            .or_else(|| {
                if chart.target_path.is_empty() {
                    Some(chart_part_path(index + 1))
                } else {
                    Some(chart.target_path.clone())
                }
            })
            .ok_or(CellsError::Unsupported("xlsx save"))?;
        body.push_str(&format!(
            r#"<Relationship Id="{}" Type="{}" Target="{}"/>"#,
            xml_escape(&chart.drawing_relationship_id),
            if chart.relationship_type.is_empty() {
                CHART_REL_TYPE.to_string()
            } else {
                xml_escape(&chart.relationship_type)
            },
            xml_escape(&relationship_target_from(
                &worksheet_drawing_part_path(worksheet, sheet_index),
                &target_path
            ))
        ));
    }
    Ok(Some(format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"{namespaces}>{body}</Relationships>"#
    )))
}

pub(crate) fn load_pictures_for_worksheet(
    worksheet: &mut Worksheet,
    drawing_xml: Option<&str>,
    drawing_rels_xml: Option<&str>,
    mut media_loader: impl FnMut(&str) -> Option<Vec<u8>>,
    mut chart_loader: impl FnMut(&str) -> Option<LoadedChartPackage>,
) -> Result<(), CellsError> {
    worksheet.pictures.clear();
    worksheet.shapes.clear();
    worksheet.charts.clear();
    let Some(drawing_xml) = drawing_xml else {
        return Ok(());
    };
    let doc = roxmltree::Document::parse(drawing_xml)
        .map_err(|_| CellsError::Unsupported("xlsx load"))?;
    let rels = drawing_rels_xml
        .map(parse_workbook_relationships)
        .transpose()?
        .unwrap_or_default();
    let relationship_records = drawing_rels_xml
        .map(parse_relationship_records)
        .transpose()?
        .unwrap_or_default();

    for (index, anchor) in doc
        .descendants()
        .filter(|node| {
            node.has_tag_name((
                "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing",
                "twoCellAnchor",
            ))
        })
        .enumerate()
    {
        let Some(pic) = anchor.children().find(|node| {
            node.has_tag_name((
                "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing",
                "pic",
            ))
        }) else {
            continue;
        };
        let upper_left_column = anchor_cell_axis(&anchor, "from", "col").unwrap_or(0);
        let upper_left_row = anchor_cell_axis(&anchor, "from", "row").unwrap_or(0);
        let lower_right_column =
            anchor_cell_axis(&anchor, "to", "col").unwrap_or(upper_left_column);
        let lower_right_row = anchor_cell_axis(&anchor, "to", "row").unwrap_or(upper_left_row);
        let name = pic
            .descendants()
            .find(|node| {
                node.has_tag_name((
                    "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing",
                    "cNvPr",
                ))
            })
            .and_then(|node| node.attribute("name"))
            .unwrap_or("Picture")
            .to_string();
        let rid = pic
            .descendants()
            .find(|node| {
                node.has_tag_name((
                    "http://schemas.openxmlformats.org/drawingml/2006/main",
                    "blip",
                ))
            })
            .and_then(|node| {
                node.attribute((
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
                    "embed",
                ))
                .or_else(|| node.attribute("r:embed"))
            });
        let Some(target) = rid.and_then(|rid| rels.get(rid)) else {
            continue;
        };
        let Some(data) = media_loader(target) else {
            continue;
        };
        worksheet.pictures.push(PictureData {
            upper_left_row,
            upper_left_column,
            lower_right_row,
            lower_right_column,
            extension: detect_picture_extension(&data),
            data,
            name: if name.is_empty() {
                format!("Picture {}", index + 1)
            } else {
                name
            },
        });
    }

    for (index, anchor) in doc
        .descendants()
        .filter(|node| {
            node.has_tag_name((
                "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing",
                "twoCellAnchor",
            ))
        })
        .enumerate()
    {
        let shape_kind = anchor.children().find_map(|node| {
            if node.has_tag_name((
                "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing",
                "sp",
            )) {
                Some(("sp", node))
            } else if node.has_tag_name((
                "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing",
                "cxnSp",
            )) {
                Some(("cxnSp", node))
            } else {
                None
            }
        });
        let Some((kind, shape_node)) = shape_kind else {
            continue;
        };
        if kind == "sp"
            && anchor.children().any(|node| {
                node.has_tag_name((
                    "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing",
                    "pic",
                ))
            })
        {
            continue;
        }
        let upper_left_column = anchor_cell_axis(&anchor, "from", "col").unwrap_or(0);
        let upper_left_row = anchor_cell_axis(&anchor, "from", "row").unwrap_or(0);
        let lower_right_column =
            anchor_cell_axis(&anchor, "to", "col").unwrap_or(upper_left_column);
        let lower_right_row = anchor_cell_axis(&anchor, "to", "row").unwrap_or(upper_left_row);
        let name = shape_node
            .descendants()
            .find(|node| {
                node.has_tag_name((
                    "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing",
                    "cNvPr",
                ))
            })
            .and_then(|node| node.attribute("name"))
            .unwrap_or("Shape")
            .to_string();
        let prst = shape_node
            .descendants()
            .find(|node| {
                node.has_tag_name((
                    "http://schemas.openxmlformats.org/drawingml/2006/main",
                    "prstGeom",
                ))
            })
            .and_then(|node| node.attribute("prst"))
            .unwrap_or("rect");
        let mut shape_type = geometry_to_auto_shape_type(prst);
        let is_text_box = shape_node
            .descendants()
            .find(|node| {
                node.has_tag_name((
                    "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing",
                    "cNvSpPr",
                ))
            })
            .and_then(|node| node.attribute("txBox"))
            .map(|value| matches!(value, "1" | "true" | "TRUE"))
            .unwrap_or(false);
        if kind == "sp" && shape_type == AutoShapeType::Rectangle && is_text_box {
            shape_type = AutoShapeType::TextBox;
        }
        worksheet.shapes.push(ShapeData {
            upper_left_row,
            upper_left_column,
            lower_right_row,
            lower_right_column,
            shape_type,
            name: if name.is_empty() {
                format!("Shape {}", index + 1)
            } else {
                name
            },
        });
    }

    let mut chart_count = 0usize;

    for anchor in doc.descendants().filter(|node| {
        node.has_tag_name((
            "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing",
            "twoCellAnchor",
        ))
    }) {
        let upper_left_column = anchor_cell_axis(&anchor, "from", "col").unwrap_or(0);
        let upper_left_row = anchor_cell_axis(&anchor, "from", "row").unwrap_or(0);
        let lower_right_column =
            anchor_cell_axis(&anchor, "to", "col").unwrap_or(upper_left_column);
        let lower_right_row = anchor_cell_axis(&anchor, "to", "row").unwrap_or(upper_left_row);
        let anchor_xml = drawing_xml
            .get(anchor.range())
            .map(|value| value.to_string());

        for frame in anchor.descendants().filter(|node| {
            node.has_tag_name((
                "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing",
                "graphicFrame",
            ))
        }) {
            let name = frame
                .descendants()
                .find(|node| {
                    node.has_tag_name((
                        "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing",
                        "cNvPr",
                    ))
                })
                .and_then(|node| node.attribute("name"))
                .unwrap_or("Chart")
                .to_string();
            let chart_node = frame.descendants().find(|node| {
                let tag = node.tag_name();
                tag.name() == "chart"
                    && matches!(
                        tag.namespace(),
                        Some("http://schemas.openxmlformats.org/drawingml/2006/chart")
                            | Some("http://schemas.microsoft.com/office/drawing/2014/chartex")
                    )
            });
            let rid = chart_node.and_then(|node| {
                node.attribute((
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
                    "id",
                ))
                .or_else(|| node.attribute("r:id"))
            });
            let Some(rid) = rid else {
                continue;
            };
            let Some(target) = rels.get(rid) else {
                continue;
            };
            let Some(package) = chart_loader(target) else {
                continue;
            };
            let relationship_type = relationship_records
                .iter()
                .find(|record| record.id == rid)
                .map(|record| record.relationship_type.clone())
                .unwrap_or_else(|| CHART_REL_TYPE.to_string());
            worksheet.charts.push(ChartData {
                chart_type: detect_chart_type(&package.raw_xml),
                data_range: extract_chart_data_range(&package.raw_xml),
                upper_left_row,
                upper_left_column,
                lower_right_row,
                lower_right_column,
                name: if name.is_empty() {
                    format!("Chart {}", chart_count + 1)
                } else {
                    name
                },
                raw_xml: package.raw_xml,
                relationship_type,
                drawing_relationship_id: rid.to_string(),
                target_path: package.target_path,
                content_type: package.content_type,
                drawing_anchor_xml: if package.preserve_raw_anchor {
                    anchor_xml.clone()
                } else {
                    None
                },
                relationships_xml: package.relationships_xml,
                related_parts: package.related_parts,
            });
            chart_count += 1;
        }
    }

    const XDR: &str = "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing";
    for anchor in doc.descendants().filter(|node| {
        node.has_tag_name((XDR, "oneCellAnchor")) || node.has_tag_name((XDR, "absoluteAnchor"))
    }) {
        // Keep the exact anchor XML for saving. The cell model uses the same
        // approximate EMU dimensions as the one-cell extent calculation below.
        let position = anchor
            .children()
            .find(|node| node.has_tag_name((XDR, "pos")));
        let axis = |name: &str, unit: u64| {
            position
                .and_then(|node| node.attribute(name))
                .and_then(|value| value.parse::<u64>().ok())
                .and_then(|value| u32::try_from(value / unit).ok())
                .unwrap_or(0)
        };
        let upper_left_column =
            anchor_cell_axis(&anchor, "from", "col").unwrap_or_else(|| axis("x", 609_600));
        let upper_left_row =
            anchor_cell_axis(&anchor, "from", "row").unwrap_or_else(|| axis("y", 190_500));
        let extent_cx = anchor_extent_axis(&anchor, "cx").unwrap_or(0);
        let extent_cy = anchor_extent_axis(&anchor, "cy").unwrap_or(0);
        let lower_right_column = upper_left_column
            .saturating_add((extent_cx / 609_600) as u32)
            .saturating_add(1);
        let lower_right_row = upper_left_row
            .saturating_add((extent_cy / 190_500) as u32)
            .saturating_add(1);
        let anchor_xml = drawing_xml
            .get(anchor.range())
            .map(|value| value.to_string());

        for frame in anchor.descendants().filter(|node| {
            node.has_tag_name((
                "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing",
                "graphicFrame",
            ))
        }) {
            let name = frame
                .descendants()
                .find(|node| {
                    node.has_tag_name((
                        "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing",
                        "cNvPr",
                    ))
                })
                .and_then(|node| node.attribute("name"))
                .unwrap_or("Chart")
                .to_string();
            let chart_node = frame.descendants().find(|node| {
                let tag = node.tag_name();
                tag.name() == "chart"
                    && matches!(
                        tag.namespace(),
                        Some("http://schemas.openxmlformats.org/drawingml/2006/chart")
                            | Some("http://schemas.microsoft.com/office/drawing/2014/chartex")
                    )
            });
            let rid = chart_node.and_then(|node| {
                node.attribute((
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
                    "id",
                ))
                .or_else(|| node.attribute("r:id"))
            });
            let Some(rid) = rid else {
                continue;
            };
            let Some(target) = rels.get(rid) else {
                continue;
            };
            let Some(package) = chart_loader(target) else {
                continue;
            };
            let relationship_type = relationship_records
                .iter()
                .find(|record| record.id == rid)
                .map(|record| record.relationship_type.clone())
                .unwrap_or_else(|| CHART_REL_TYPE.to_string());
            worksheet.charts.push(ChartData {
                chart_type: detect_chart_type(&package.raw_xml),
                data_range: extract_chart_data_range(&package.raw_xml),
                upper_left_row,
                upper_left_column,
                lower_right_row,
                lower_right_column,
                name: if name.is_empty() {
                    format!("Chart {}", chart_count + 1)
                } else {
                    name
                },
                raw_xml: package.raw_xml,
                relationship_type,
                drawing_relationship_id: rid.to_string(),
                target_path: package.target_path,
                content_type: package.content_type,
                drawing_anchor_xml: if package.preserve_raw_anchor {
                    anchor_xml.clone()
                } else {
                    None
                },
                relationships_xml: package.relationships_xml,
                related_parts: package.related_parts,
            });
            chart_count += 1;
        }
    }

    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct LoadedChartPackage {
    pub raw_xml: String,
    pub target_path: String,
    pub content_type: String,
    pub preserve_raw_anchor: bool,
    pub relationships_xml: Option<String>,
    pub related_parts: Vec<ChartRelatedPart>,
}

pub(crate) fn relationship_target_from(source_path: &str, target_path: &str) -> String {
    let source_segments = source_path.replace('\\', "/");
    let target_segments = target_path.replace('\\', "/");
    let source_parts = source_segments.split('/').collect::<Vec<_>>();
    let target_parts = target_segments.split('/').collect::<Vec<_>>();

    let source_dir = &source_parts[..source_parts.len().saturating_sub(1)];
    let mut common_len = 0usize;
    while common_len < source_dir.len()
        && common_len < target_parts.len()
        && source_dir[common_len] == target_parts[common_len]
    {
        common_len += 1;
    }

    let mut relative = Vec::new();
    for _ in common_len..source_dir.len() {
        relative.push("..".to_string());
    }
    for segment in &target_parts[common_len..] {
        relative.push((*segment).to_string());
    }
    if relative.is_empty() {
        ".".to_string()
    } else {
        relative.join("/")
    }
}

fn normalized_picture_extension(extension: &str) -> String {
    extension.trim().to_ascii_lowercase()
}

fn normalize_drawing_markup(xml: &str) -> String {
    let with_uppercase_creation_ids = uppercase_creation_ids(xml);
    normalize_shape_transform_namespace(&with_uppercase_creation_ids)
}

fn uppercase_creation_ids(xml: &str) -> String {
    let mut output = String::with_capacity(xml.len());
    let mut cursor = 0usize;

    while let Some(relative_start) = xml[cursor..].find("<a16:creationId") {
        let start = cursor + relative_start;
        output.push_str(&xml[cursor..start]);

        let Some(relative_tag_end) = xml[start..].find('>') else {
            output.push_str(&xml[start..]);
            return output;
        };
        let tag_end = start + relative_tag_end + 1;
        let tag = &xml[start..tag_end];

        let attribute = |name: &str| {
            let (start, _) = tag
                .match_indices(name)
                .find(|(i, _)| tag[..*i].ends_with(char::is_whitespace))?;
            let (value, rest) = tag[start + name.len()..].split_once('"')?;
            Some((start, value, rest))
        };
        // Some producers write the creation GUID as a namespace declaration.
        // Never rewrite a real namespace URI as an id.
        let id = attribute(r#"id=""#).or_else(|| {
            attribute(r#"xmlns:id=""#).filter(|(_, value, _)| {
                value.len() == 38
                    && value.bytes().enumerate().all(|(i, byte)| match i {
                        0 => byte == b'{',
                        9 | 14 | 19 | 24 => byte == b'-',
                        37 => byte == b'}',
                        _ => byte.is_ascii_hexdigit(),
                    })
            })
        });
        if let Some((start, value, rest)) = id {
            output.push_str(&tag[..start]);
            output.push_str(r#"id=""#);
            output.push_str(&value.to_ascii_uppercase());
            output.push('"');
            output.push_str(rest);
        } else {
            output.push_str(tag);
        }

        cursor = tag_end;
    }

    output.push_str(&xml[cursor..]);
    output
}

fn normalize_shape_transform_namespace(xml: &str) -> String {
    let mut output = String::with_capacity(xml.len());
    let mut cursor = 0usize;

    while let Some(relative_start) = xml[cursor..].find("<xdr:spPr") {
        let start = cursor + relative_start;
        output.push_str(&xml[cursor..start]);

        let Some(relative_open_end) = xml[start..].find('>') else {
            output.push_str(&xml[start..]);
            return output;
        };
        let open_end = start + relative_open_end + 1;
        let Some(relative_close_start) = xml[open_end..].find("</xdr:spPr>") else {
            output.push_str(&xml[start..]);
            return output;
        };
        let close_start = open_end + relative_close_start;
        let close_end = close_start + "</xdr:spPr>".len();

        let segment = &xml[start..close_end];
        output.push_str(
            &segment
                .replace("<xdr:xfrm>", "<a:xfrm>")
                .replace("</xdr:xfrm>", "</a:xfrm>"),
        );
        cursor = close_end;
    }

    output.push_str(&xml[cursor..]);
    output
}

fn anchor_cell_axis(anchor: &roxmltree::Node<'_, '_>, edge: &str, axis: &str) -> Option<u32> {
    anchor
        .children()
        .find(|node| {
            node.has_tag_name((
                "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing",
                edge,
            ))
        })
        .and_then(|node| {
            node.children().find(|child| {
                child.has_tag_name((
                    "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing",
                    axis,
                ))
            })
        })
        .and_then(|node| node.text())
        .and_then(|value| value.parse::<u32>().ok())
}

fn anchor_extent_axis(anchor: &roxmltree::Node<'_, '_>, axis: &str) -> Option<u64> {
    anchor
        .children()
        .find(|node| {
            node.has_tag_name((
                "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing",
                "ext",
            ))
        })
        .and_then(|node| node.attribute(axis))
        .and_then(|value| value.parse::<u64>().ok())
}
