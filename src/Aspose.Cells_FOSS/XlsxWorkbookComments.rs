use super::*;

const COMMENTS_REL_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments";
const VML_DRAWING_REL_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/vmlDrawing";
const COMMENTS_CONTENT_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.comments+xml";

pub(crate) fn worksheet_uses_comments(worksheet: &Worksheet) -> bool {
    !worksheet.comments.is_empty()
}

pub(crate) fn comment_content_type() -> &'static str {
    COMMENTS_CONTENT_TYPE
}

pub(crate) fn comments_part_path(sheet_index: usize) -> String {
    format!("xl/comments{sheet_index}.xml")
}

pub(crate) fn worksheet_comments_part_path(worksheet: &Worksheet, sheet_index: usize) -> String {
    worksheet
        .original_comments_part_path
        .clone()
        .unwrap_or_else(|| comments_part_path(sheet_index))
}

pub(crate) fn vml_drawing_part_path(sheet_index: usize) -> String {
    format!("xl/drawings/vmlDrawing{sheet_index}.vml")
}

pub(crate) fn worksheet_vml_drawing_part_path(worksheet: &Worksheet, sheet_index: usize) -> String {
    worksheet
        .original_comment_vml_part_path
        .clone()
        .unwrap_or_else(|| vml_drawing_part_path(sheet_index))
}

pub(crate) fn worksheet_legacy_drawing_xml(worksheet: &Worksheet) -> Option<String> {
    if worksheet_uses_comments(worksheet) {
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
    sheet_index: usize,
) -> Vec<String> {
    if !worksheet_uses_comments(worksheet) {
        return Vec::new();
    }

    vec![
        format!(
            r#"<Relationship Id="{}" Type="{COMMENTS_REL_TYPE}" Target="{}"/>"#,
            worksheet
                .original_comments_relationship_id
                .as_deref()
                .unwrap_or("rIdComments"),
            relationship_target_from(
                "xl/worksheets/sheet.xml",
                &worksheet_comments_part_path(worksheet, sheet_index),
            )
        ),
        format!(
            r#"<Relationship Id="{}" Type="{VML_DRAWING_REL_TYPE}" Target="{}"/>"#,
            worksheet
                .original_comment_vml_relationship_id
                .as_deref()
                .unwrap_or("rIdCommentVml"),
            relationship_target_from(
                "xl/worksheets/sheet.xml",
                &worksheet_vml_drawing_part_path(worksheet, sheet_index),
            )
        ),
    ]
}

pub(crate) fn worksheet_comments_xml(worksheet: &Worksheet) -> Option<String> {
    if !worksheet_uses_comments(worksheet) {
        return None;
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
    if !worksheet_uses_comments(worksheet) {
        return None;
    }

    let comments = ordered_comments(&worksheet.comments);
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?><xml xmlns:v="urn:schemas-microsoft-com:vml" xmlns:o="urn:schemas-microsoft-com:office:office" xmlns:x="urn:schemas-microsoft-com:office:excel"><o:shapelayout v:ext="edit"><o:idmap v:ext="edit" data="1"/></o:shapelayout><v:shapetype id="_x0000_t202" coordsize="21600,21600" o:spt="202" path="m,l,21600r21600,l21600,xe"><v:stroke joinstyle="miter"/><v:path gradientshapeok="t" o:connecttype="rect"/></v:shapetype>"#,
    );

    for (index, comment) in comments.iter().enumerate() {
        let visibility = if comment.visible { "visible" } else { "hidden" };
        xml.push_str(&format!(
            r##"<v:shape id="_x0000_s{}" type="#_x0000_t202" style="position:absolute;margin-left:59.25pt;margin-top:1.5pt;width:{}pt;height:{}pt;z-index:1;visibility:{}" fillcolor="#ffffe1" o:insetmode="auto"><v:fill color2="#ffffe1"/><v:shadow on="t" color="black" obscured="t"/><v:path o:connecttype="none"/><v:textbox style="mso-direction-alt:auto"><div style="text-align:left"></div></v:textbox><x:ClientData ObjectType="Note"><x:MoveWithCells/><x:SizeWithCells/><x:Row>{}</x:Row><x:Column>{}</x:Column>{}</x:ClientData></v:shape>"##,
            1025 + index,
            comment.width,
            comment.height,
            visibility,
            comment.row,
            comment.column,
            if comment.visible { "<x:Visible/>" } else { "" }
        ));
    }

    xml.push_str("</xml>");
    Some(xml)
}

pub(crate) fn load_comments_for_worksheet(
    worksheet: &mut Worksheet,
    comments_xml: Option<&str>,
    vml_xml: Option<&str>,
) -> Result<(), CellsError> {
    worksheet.comments.clear();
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
        if let Some(width) = vml_style_dimension(style, "width") {
            comment.width = width;
        }
        if let Some(height) = vml_style_dimension(style, "height") {
            comment.height = height;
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
        let value = value.trim().strip_suffix("pt").unwrap_or(value.trim());
        value.parse::<f64>().ok()
    })
}
