use super::*;

const COMMENTS_REL_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments";
const VML_DRAWING_REL_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/vmlDrawing";
const COMMENTS_CONTENT_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.comments+xml";

pub(crate) fn worksheet_uses_comments(worksheet: &Worksheet) -> bool {
    !worksheet.comments.is_empty()
        || (worksheet.original_comments.is_empty()
            && worksheet.original_comments_xml.is_some()
            && worksheet.original_comment_vml_xml.is_some())
}

fn worksheet_has_vml_controls(worksheet: &Worksheet) -> bool {
    // A background picture alone has no VML part or legacyDrawing relationship.
    let Some(xml) = worksheet.original_comment_vml_xml.as_deref() else {
        return false;
    };
    // VML text boxes may contain HTML that is not well-formed XML. A
    // standalone drawing with no imported notes can be retained verbatim.
    worksheet.original_comments.is_empty()
        || !worksheet.raw_objects_xml.is_empty()
        || roxmltree::Document::parse(xml).is_ok_and(|doc| {
            doc.descendants().any(|node| {
                node.has_tag_name("ClientData")
                    && node
                        .attribute("ObjectType")
                        .is_some_and(|kind| kind != "Note")
            })
        })
}

pub(crate) fn comment_content_type() -> &'static str {
    COMMENTS_CONTENT_TYPE
}

fn comments_part_path(sheet_index: usize) -> String {
    format!("xl/comments{sheet_index}.xml")
}

pub(crate) struct CommentPartPaths {
    pub comments: String,
    pub vml_drawing: String,
}

fn vml_drawing_part_path(sheet_index: usize) -> String {
    format!("xl/drawings/vmlDrawing{sheet_index}.vml")
}

pub(crate) fn comment_part_paths(workbook: &Workbook) -> Vec<CommentPartPaths> {
    // Reserve imported paths across all sheets before allocating either part.
    // Comments and VML may have different numbers in the source workbook.
    let mut used_paths: std::collections::BTreeSet<String> = workbook
        .worksheets()
        .iter()
        .flat_map(|sheet| {
            [
                sheet.original_comments_part_path.clone(),
                sheet.original_comment_vml_part_path.clone(),
            ]
            .into_iter()
            .flatten()
            .chain(sheet.control_parts.iter().map(|part| part.path.clone()))
        })
        .chain(
            workbook
                .preserved_package_parts
                .iter()
                .map(|part| part.path.clone()),
        )
        .collect();
    let mut allocate = |original: &Option<String>, mut number, path: fn(usize) -> String| {
        if let Some(path) = original {
            return path.clone();
        }
        loop {
            let candidate = path(number);
            if used_paths.insert(candidate.clone()) {
                return candidate;
            }
            number += 1;
        }
    };
    workbook
        .worksheets()
        .iter()
        .enumerate()
        .map(|(index, sheet)| CommentPartPaths {
            comments: allocate(
                &sheet.original_comments_part_path,
                index + 1,
                comments_part_path,
            ),
            vml_drawing: allocate(
                &sheet.original_comment_vml_part_path,
                index + 1,
                vml_drawing_part_path,
            ),
        })
        .collect()
}

pub(crate) fn worksheet_legacy_drawing_xml(worksheet: &Worksheet) -> Option<String> {
    if worksheet_uses_comments(worksheet) || worksheet_has_vml_controls(worksheet) {
        Some(format!(
            r#"<legacyDrawing r:id="{}"/>"#,
            worksheet
                .original_comment_vml_relationship_id
                .as_deref()
                .unwrap_or("rIdCommentVml")
        ))
    } else {
        None
    }
}

pub(crate) fn comment_relationship_entries(
    worksheet: &Worksheet,
    sheet_path: &str,
    paths: &CommentPartPaths,
) -> Vec<String> {
    let mut entries = Vec::new();
    if worksheet_uses_comments(worksheet) {
        entries.push(format!(
            r#"<Relationship Id="{}" Type="{COMMENTS_REL_TYPE}" Target="{}"/>"#,
            worksheet
                .original_comments_relationship_id
                .as_deref()
                .unwrap_or("rIdComments"),
            xml_escape(&relationship_target_from(sheet_path, &paths.comments))
        ));
    }
    if worksheet_legacy_drawing_xml(worksheet).is_some() {
        entries.push(format!(
            r#"<Relationship Id="{}" Type="{VML_DRAWING_REL_TYPE}" Target="{}"/>"#,
            worksheet
                .original_comment_vml_relationship_id
                .as_deref()
                .unwrap_or("rIdCommentVml"),
            xml_escape(&relationship_target_from(sheet_path, &paths.vml_drawing))
        ));
    }
    entries
}

fn original_comments_xml(worksheet: &Worksheet) -> Option<&str> {
    if !worksheet_uses_comments(worksheet) {
        return None;
    }

    // Box-only edits do not invalidate the imported rich text and its formatting.
    if let Some(xml) = &worksheet.original_comments_xml {
        if worksheet.comments.len() == worksheet.original_comments.len()
            && worksheet
                .comments
                .iter()
                .zip(&worksheet.original_comments)
                .all(|(current, original)| {
                    current.row == original.row
                        && current.column == original.column
                        && current.note == original.note
                        && current.author == original.author
                })
        {
            return Some(xml);
        }
    }
    None
}

pub(crate) fn comment_related_parts(worksheet: &Worksheet) -> &[PreservedPackagePart] {
    if !worksheet.comment_parts.is_empty() && original_comments_xml(worksheet).is_some() {
        &worksheet.comment_parts
    } else {
        &[]
    }
}

pub(crate) fn worksheet_comments_xml(worksheet: &Worksheet) -> Option<String> {
    if !worksheet_uses_comments(worksheet) {
        return None;
    }
    if let Some(xml) = original_comments_xml(worksheet) {
        return Some(xml.to_owned());
    }

    let comments = ordered_comments(&worksheet.comments);
    let authors = unique_authors(&comments);
    let mut author_ids = BTreeMap::new();
    for (index, author) in authors.iter().enumerate() {
        author_ids.insert(author.clone(), index);
    }

    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><comments xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><authors>"#,
    );
    for author in &authors {
        xml.push_str(&format!("<author>{}</author>", xml_escape(author)));
    }
    xml.push_str("</authors><commentList>");
    for comment in comments {
        let author_id = author_ids.get(&comment.author).copied().unwrap_or(0);
        xml.push_str(&format!(
            r#"<comment ref="{}" authorId="{}"><text><r><t>{}</t></r></text></comment>"#,
            comment_cell_name(comment),
            author_id,
            xml_escape(&comment.note)
        ));
    }
    xml.push_str("</commentList></comments>");
    Some(xml)
}

pub(crate) fn worksheet_vml_drawing_xml(worksheet: &Worksheet) -> Option<String> {
    if !worksheet_uses_comments(worksheet) && !worksheet_has_vml_controls(worksheet) {
        return None;
    }

    // Text-only edits do not invalidate the imported position, anchor or shape styles.
    if let Some(xml) = &worksheet.original_comment_vml_xml {
        if worksheet.comments.len() == worksheet.original_comments.len()
            && worksheet
                .comments
                .iter()
                .zip(&worksheet.original_comments)
                .all(|(current, original)| {
                    current.row == original.row
                        && current.column == original.column
                        && current.width == original.width
                        && current.height == original.height
                        && current.left_to_corner == original.left_to_corner
                        && current.top_to_corner == original.top_to_corner
                        && current.visible == original.visible
                })
        {
            return Some(xml.clone());
        }
    }

    let comments = ordered_comments(&worksheet.comments);
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?><xml xmlns:v="urn:schemas-microsoft-com:vml" xmlns:o="urn:schemas-microsoft-com:office:office" xmlns:x="urn:schemas-microsoft-com:office:excel"><o:shapelayout v:ext="edit"><o:idmap v:ext="edit" data="1"/></o:shapelayout><v:shapetype id="_x0000_t202" coordsize="21600,21600" o:spt="202" path="m,l,21600r21600,l21600,xe"><v:stroke joinstyle="miter"/><v:path gradientshapeok="t" o:connecttype="rect"/></v:shapetype>"#,
    );

    let first_shape_id = if worksheet_has_vml_controls(worksheet) {
        worksheet
            .original_comment_vml_xml
            .as_deref()
            .and_then(|xml| roxmltree::Document::parse(xml).ok())
            .map(|doc| {
                doc.descendants()
                    .flat_map(|node| node.attributes())
                    .filter_map(|attr| attr.value().strip_prefix("_x0000_s"))
                    .filter_map(|id| id.parse::<usize>().ok())
                    .max()
                    .unwrap_or(1024)
                    + 1
            })
            .unwrap_or(1025)
    } else {
        1025
    };
    for (index, comment) in comments.iter().enumerate() {
        let visibility = if comment.visible { "visible" } else { "hidden" };
        xml.push_str(&format!(
            r##"<v:shape id="_x0000_s{}" type="#_x0000_t202" style="position:absolute;margin-left:{}pt;margin-top:{}pt;width:{}pt;height:{}pt;z-index:1;visibility:{}" fillcolor="#ffffe1" o:insetmode="auto"><v:fill color2="#ffffe1"/><v:shadow on="t" color="black" obscured="t"/><v:path o:connecttype="none"/><v:textbox style="mso-direction-alt:auto"><div style="text-align:left"></div></v:textbox><x:ClientData ObjectType="Note"><x:MoveWithCells/><x:SizeWithCells/><x:Row>{}</x:Row><x:Column>{}</x:Column>{}</x:ClientData></v:shape>"##,
            first_shape_id + index,
            comment.left_to_corner * 0.75,
            comment.top_to_corner * 0.75,
            comment.width * 0.75,
            comment.height * 0.75,
            visibility,
            comment.row,
            comment.column,
            if comment.visible { "<x:Visible/>" } else { "" }
        ));
    }

    xml.push_str("</xml>");
    if worksheet_has_vml_controls(worksheet) {
        if let Some(original) = &worksheet.original_comment_vml_xml {
            return merge_control_and_comment_vml(original, &xml).or(Some(xml));
        }
    }
    Some(xml)
}

fn merge_control_and_comment_vml(original: &str, generated: &str) -> Option<String> {
    let original_doc = roxmltree::Document::parse(original).ok()?;
    let generated_doc = roxmltree::Document::parse(generated).ok()?;
    let mut preserved = original.to_string();
    let mut note_ranges: Vec<_> = original_doc
        .root_element()
        .children()
        .filter(|node| {
            node.has_tag_name("shape")
                && node
                    .descendants()
                    .any(|child| child.attribute("ObjectType") == Some("Note"))
        })
        .map(|node| node.range())
        .collect();
    note_ranges.sort_by_key(|range| range.start);
    for range in note_ranges.into_iter().rev() {
        preserved.replace_range(range, "");
    }
    let mut notes = String::new();
    for node in generated_doc.root_element().children().filter(|node| {
        node.has_tag_name("shape")
            || (node.has_tag_name("shapetype")
                && !original_doc
                    .descendants()
                    .any(|old| old.attribute("id") == node.attribute("id")))
    }) {
        // The original VML root may use different namespace prefixes.
        let fragment = &generated[node.range()];
        let name_end = fragment.find(' ')?;
        notes.push_str(&fragment[..name_end]);
        notes.push_str(r#" xmlns:v="urn:schemas-microsoft-com:vml" xmlns:o="urn:schemas-microsoft-com:office:office" xmlns:x="urn:schemas-microsoft-com:office:excel""#);
        notes.push_str(&fragment[name_end..]);
    }
    let end = preserved.rfind("</")?;
    preserved.insert_str(end, &notes);
    Some(preserved)
}

pub(crate) fn load_comments_for_worksheet(
    worksheet: &mut Worksheet,
    comments_xml: Option<&str>,
    vml_xml: Option<&str>,
) -> Result<(), CellsError> {
    worksheet.comments.clear();
    worksheet.original_comments.clear();
    worksheet.original_comments_xml = None;
    worksheet.original_comment_vml_xml = vml_xml.map(str::to_string);
    let Some(comments_xml) = comments_xml else {
        return Ok(());
    };

    let doc = roxmltree::Document::parse(comments_xml)
        .map_err(|_| CellsError::Unsupported("xlsx load"))?;
    let authors = doc
        .descendants()
        .filter(|n| n.has_tag_name("author"))
        .map(node_text)
        .collect::<Vec<_>>();

    for node in doc.descendants().filter(|n| n.has_tag_name("comment")) {
        let reference = node.attribute("ref").unwrap_or_default();
        // Some producers write a single-cell anchor as a degenerate range.
        let reference = match reference.split_once(':') {
            Some((start, end)) if start.eq_ignore_ascii_case(end) => start,
            _ => reference,
        };
        let (row, column) = parse_a1_address(reference)?;
        let author = node
            .attribute("authorId")
            .and_then(|value| value.parse::<usize>().ok())
            .and_then(|index| authors.get(index))
            .cloned()
            .unwrap_or_default();
        let note = node
            .descendants()
            .filter(|child| child.has_tag_name("t"))
            .map(node_text)
            .collect::<Vec<_>>()
            .join("");
        worksheet.comments.push(CommentData {
            row,
            column,
            note,
            author,
            ..Default::default()
        });
    }

    if let Some(vml_xml) = vml_xml {
        apply_vml_comment_state(&mut worksheet.comments, vml_xml)?;
    }

    worksheet.original_comments_xml = Some(comments_xml.to_string());
    worksheet.original_comment_vml_xml = vml_xml.map(str::to_string);
    worksheet.original_comments = worksheet.comments.clone();

    Ok(())
}

pub(crate) fn relationship_target_by_type(
    rels_xml: &str,
    relationship_type: &str,
) -> Option<String> {
    let doc = roxmltree::Document::parse(rels_xml).ok()?;
    doc.descendants()
        .find(|node| {
            node.has_tag_name("Relationship") && node.attribute("Type") == Some(relationship_type)
        })
        .and_then(|node| node.attribute("Target"))
        .map(|value| value.to_string())
}

pub(crate) fn comments_relationship_type() -> &'static str {
    COMMENTS_REL_TYPE
}

pub(crate) fn vml_drawing_relationship_type() -> &'static str {
    VML_DRAWING_REL_TYPE
}

fn ordered_comments(comments: &[CommentData]) -> Vec<&CommentData> {
    let mut comments = comments.iter().collect::<Vec<_>>();
    comments.sort_by_key(|comment| (comment.row, comment.column));
    comments
}

fn unique_authors(comments: &[&CommentData]) -> Vec<String> {
    let mut authors = Vec::new();
    for comment in comments {
        if !authors.iter().any(|author| author == &comment.author) {
            authors.push(comment.author.clone());
        }
    }
    if authors.is_empty() {
        authors.push(String::new());
    }
    authors
}

fn node_text(node: roxmltree::Node<'_, '_>) -> String {
    node.text().unwrap_or_default().to_string()
}

fn apply_vml_comment_state(comments: &mut [CommentData], vml_xml: &str) -> Result<(), CellsError> {
    let doc =
        roxmltree::Document::parse(vml_xml).map_err(|_| CellsError::Unsupported("xlsx load"))?;
    for shape in doc.descendants().filter(|node| node.has_tag_name("shape")) {
        let Some(client_data) = shape.descendants().find(|node| {
            node.has_tag_name("ClientData") && node.attribute("ObjectType") == Some("Note")
        }) else {
            continue;
        };
        let Some(row) = client_data
            .descendants()
            .find(|node| node.has_tag_name("Row"))
            .and_then(|node| node.text())
            .and_then(|value| value.parse::<u32>().ok())
        else {
            continue;
        };
        let Some(column) = client_data
            .descendants()
            .find(|node| node.has_tag_name("Column"))
            .and_then(|node| node.text())
            .and_then(|value| value.parse::<u32>().ok())
        else {
            continue;
        };
        let Some(comment) = comments
            .iter_mut()
            .find(|comment| comment.row == row && comment.column == column)
        else {
            continue;
        };

        let style = shape.attribute("style").unwrap_or_default();
        if let Some(width) = vml_style_dimension(style, "width").filter(|value| *value > 0.0) {
            comment.width = width;
        }
        if let Some(height) = vml_style_dimension(style, "height").filter(|value| *value > 0.0) {
            comment.height = height;
        }
        if let Some(left) = vml_style_dimension(style, "margin-left") {
            comment.left_to_corner = left;
        }
        if let Some(top) = vml_style_dimension(style, "margin-top") {
            comment.top_to_corner = top;
        }
        comment.visible = client_data
            .descendants()
            .any(|node| node.has_tag_name("Visible"))
            || style.contains("visibility:visible");
    }
    Ok(())
}

fn vml_style_dimension(style: &str, key: &str) -> Option<f64> {
    style.split(';').find_map(|entry| {
        let (name, value) = entry.split_once(':')?;
        if name.trim() != key {
            return None;
        }
        // VML lengths use points, while the public comment API uses pixels at 96 DPI.
        let value = value.trim();
        let (number, scale) = [
            ("pt", 96.0 / 72.0),
            ("px", 1.0),
            ("in", 96.0),
            ("cm", 96.0 / 2.54),
            ("mm", 96.0 / 25.4),
            ("pc", 16.0),
        ]
        .into_iter()
        .find_map(|(unit, scale)| value.strip_suffix(unit).map(|number| (number, scale)))
        .unwrap_or((value, 96.0 / 72.0));
        let pixels = number.trim().parse::<f64>().ok()? * scale;
        pixels.is_finite().then_some(pixels)
    })
}
