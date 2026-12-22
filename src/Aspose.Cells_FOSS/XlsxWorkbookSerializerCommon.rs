use super::*;
use base64::Engine;
use sha2::{Digest, Sha512};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RelationshipRecord {
    pub id: String,
    pub relationship_type: String,
    pub target: String,
    pub external: bool,
}

pub(crate) fn write_zip_entry(
    zip: &mut ZipWriter<impl Write + Seek>,
    path: &str,
    content: &str,
    options: FileOptions,
) -> Result<(), CellsError> {
    zip.start_file(path, options)
        .map_err(|_| CellsError::Unsupported("xlsx save"))?;
    zip.write_all(content.as_bytes())
        .map_err(|_| CellsError::Unsupported("xlsx save"))?;
    Ok(())
}

pub(crate) fn read_zip_entry_to_string(
    zip: &mut ZipArchive<impl Read + Seek>,
    path: &str,
) -> Result<String, CellsError> {
    String::from_utf8(read_zip_entry_to_bytes(zip, path)?)
        .map_err(|_| CellsError::Unsupported("xlsx load"))
}

// The writer emits Transitional OOXML. Map Strict namespace declarations and
// relationship types on import, leaving cell text and link targets untouched.
fn normalize_strict_namespaces(xml: &mut String, relationships: bool) {
    const STRICT: &str = "http://purl.oclc.org/ooxml/";
    if !xml.contains(STRICT) {
        return;
    }
    let mut replacements = Vec::new();
    for (start, _) in xml.match_indices(STRICT) {
        let Some(before) = xml[..start].strip_suffix(['"', '\'']) else {
            continue;
        };
        let Some(before) = before.trim_end().strip_suffix('=') else {
            continue;
        };
        let attr = before.split_whitespace().next_back().unwrap_or_default();
        // A graphicData URI identifies the payload namespace, e.g. a SmartArt diagram.
        let graphic_uri = attr == "uri"
            && before.rsplit_once('<').is_some_and(|(_, tag)| {
                tag.split_whitespace()
                    .next()
                    .is_some_and(|name| name == "graphicData" || name.ends_with(":graphicData"))
            });
        if !(attr == "xmlns"
            || attr.starts_with("xmlns:")
            || (relationships && attr == "Type")
            || graphic_uri)
        {
            continue;
        }
        if !before
            .rfind(['<', '>'])
            .is_some_and(|i| before.as_bytes()[i] == b'<')
        {
            continue;
        }
        let tail = &xml[start + STRICT.len()..];
        // Strict uses camel case for both the property parts and their relationships.
        let uri = tail.split(['"', '\'']).next().unwrap_or_default();
        let property_uri = match uri {
            "officeDocument/extendedProperties" => {
                "http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"
            }
            "officeDocument/customProperties" => {
                "http://schemas.openxmlformats.org/officeDocument/2006/custom-properties"
            }
            "officeDocument/relationships/extendedProperties" => {
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties"
            }
            "officeDocument/relationships/customProperties" => {
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/custom-properties"
            }
            _ => "",
        };
        if !property_uri.is_empty() {
            replacements.push((start..start + STRICT.len() + uri.len(), property_uri));
            continue;
        }
        let Some((family, _)) = tail.split_once('/') else {
            continue;
        };
        let prefix = match family {
            "officeDocument" => "http://schemas.openxmlformats.org/officeDocument/2006",
            "spreadsheetml" => "http://schemas.openxmlformats.org/spreadsheetml/2006",
            "drawingml" => "http://schemas.openxmlformats.org/drawingml/2006",
            _ => continue,
        };
        replacements.push((start..start + STRICT.len() + family.len(), prefix));
    }
    for (range, prefix) in replacements.into_iter().rev() {
        xml.replace_range(range, prefix);
    }
}

pub(crate) fn read_zip_entry_to_bytes(
    zip: &mut ZipArchive<impl Read + Seek>,
    path: &str,
) -> Result<Vec<u8>, CellsError> {
    // Some producers pair Sheet1.xml with _rels/sheet1.xml.rels. Prefer the
    // exact ZIP entry and only scan for an ASCII case variant on a miss.
    let mut content = Vec::new();
    let mut read = |entry: &mut zip::read::ZipFile<'_>| {
        entry
            .read_to_end(&mut content)
            .map_err(|_| CellsError::Unsupported("xlsx load"))
    };
    let missing = match zip.by_name(path) {
        Ok(mut entry) => {
            read(&mut entry)?;
            false
        }
        Err(zip::result::ZipError::FileNotFound) => true,
        Err(_) => return Err(CellsError::Unsupported("xlsx load")),
    };
    if missing {
        let name = zip
            .file_names()
            .find(|name| name.eq_ignore_ascii_case(path))
            .ok_or(CellsError::Unsupported("xlsx load"))?
            .to_owned();
        let mut entry = zip
            .by_name(&name)
            .map_err(|_| CellsError::Unsupported("xlsx load"))?;
        read(&mut entry)?;
    }
    if path.ends_with(".xml") || path.ends_with(".rels") {
        let mut xml = match String::from_utf8(content) {
            Ok(xml) => xml,
            Err(error) => return Ok(error.into_bytes()),
        };
        normalize_strict_namespaces(&mut xml, path.ends_with(".rels"));
        return Ok(xml.into_bytes());
    }
    Ok(content)
}

pub(crate) fn parse_workbook_relationships(
    xml: &str,
) -> Result<BTreeMap<String, String>, CellsError> {
    Ok(parse_relationship_records(xml)?
        .into_iter()
        .map(|record| (record.id, record.target))
        .collect())
}

pub(crate) fn parse_relationship_records(xml: &str) -> Result<Vec<RelationshipRecord>, CellsError> {
    let doc = roxmltree::Document::parse(xml).map_err(|_| CellsError::Unsupported("xlsx load"))?;
    let mut rels = Vec::new();
    for node in doc.descendants().filter(|n| n.has_tag_name("Relationship")) {
        if let (Some(id), Some(target)) = (node.attribute("Id"), node.attribute("Target")) {
            let relationship_type = node.attribute("Type").unwrap_or_default();
            let external = node.attribute("TargetMode") == Some("External");
            // Excel can leave NULL placeholders after removing threaded comments.
            if !external
                && target == "NULL"
                && matches!(
                    relationship_type,
                    "http://schemas.microsoft.com/office/2017/10/relationships/person"
                        | "http://schemas.microsoft.com/office/2017/10/relationships/threadedComment"
                )
            {
                continue;
            }
            rels.push(RelationshipRecord {
                id: id.to_string(),
                relationship_type: relationship_type.to_string(),
                target: target.to_string(),
                external,
            });
        }
    }
    Ok(rels)
}

pub(crate) fn parse_content_type_overrides(
    doc: &roxmltree::Document<'_>,
) -> BTreeMap<String, String> {
    let mut overrides = BTreeMap::new();
    for node in doc.descendants().filter(|n| n.has_tag_name("Override")) {
        if let (Some(part_name), Some(content_type)) =
            (node.attribute("PartName"), node.attribute("ContentType"))
        {
            overrides.insert(
                part_name.trim_start_matches('/').to_string(),
                content_type.to_string(),
            );
        }
    }
    overrides
}

pub(crate) fn parse_workbook_sheets(
    xml: &str,
) -> Result<Vec<(String, String, u32, SheetVisibility)>, CellsError> {
    let doc = roxmltree::Document::parse(xml).map_err(|_| CellsError::Unsupported("xlsx load"))?;
    let mut sheets = Vec::new();
    for node in doc.descendants().filter(|n| n.has_tag_name("sheet")) {
        let name = node
            .attribute("name")
            .ok_or(CellsError::Unsupported("xlsx load"))?;
        let rid = node
            .attribute((
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
                "id",
            ))
            .or_else(|| node.attribute("r:id"))
            .ok_or(CellsError::Unsupported("xlsx load"))?;
        let sheet_id = node
            .attribute("sheetId")
            .and_then(|value| value.parse::<u32>().ok())
            .ok_or(CellsError::Unsupported("xlsx load"))?;
        let visibility = match node.attribute("state").unwrap_or_default() {
            "hidden" => SheetVisibility::Hidden,
            "veryHidden" => SheetVisibility::VeryHidden,
            _ => SheetVisibility::Visible,
        };
        sheets.push((name.to_string(), rid.to_string(), sheet_id, visibility));
    }
    Ok(sheets)
}

pub(crate) fn preserve_original_sheet_identity(workbook: &Workbook) -> bool {
    if workbook.worksheets().is_empty() {
        return false;
    }

    let mut sheet_ids = std::collections::BTreeSet::new();
    let mut relationship_ids = std::collections::BTreeSet::new();
    let mut part_paths = std::collections::BTreeSet::new();

    for worksheet in workbook.worksheets() {
        let Some(sheet_id) = worksheet.original_sheet_id else {
            return false;
        };
        let Some(relationship_id) = worksheet.original_relationship_id.as_ref() else {
            return false;
        };
        let Some(part_path) = worksheet.original_part_path.as_ref() else {
            return false;
        };

        if !sheet_ids.insert(sheet_id)
            || !relationship_ids.insert(relationship_id.clone())
            || !part_paths.insert(part_path.clone())
        {
            return false;
        }
    }

    true
}

pub(crate) fn worksheet_part_paths(workbook: &Workbook) -> Vec<String> {
    // Reserve every imported path before assigning paths to new worksheets.
    let mut used_paths: std::collections::BTreeSet<String> = workbook
        .worksheets()
        .iter()
        .filter_map(|worksheet| worksheet.original_part_path.clone())
        .chain(
            workbook
                .preserved_package_parts
                .iter()
                .map(|part| part.path.clone()),
        )
        .collect();

    workbook
        .worksheets()
        .iter()
        .enumerate()
        .map(|(index, worksheet)| {
            if let Some(path) = &worksheet.original_part_path {
                return path.clone();
            }
            let directory = if worksheet.is_chartsheet() {
                "chartsheets"
            } else {
                "worksheets"
            };
            let mut number = index + 1;
            loop {
                let path = format!("xl/{directory}/sheet{number}.xml");
                if used_paths.insert(path.clone()) {
                    return path;
                }
                number += 1;
            }
        })
        .collect()
}

pub(crate) fn parse_workbook_date_system(xml: &str) -> Result<(DateSystem, bool), CellsError> {
    let doc = roxmltree::Document::parse(xml).map_err(|_| CellsError::Unsupported("xlsx load"))?;
    let uses_1904 = doc
        .descendants()
        .find(|n| n.has_tag_name("workbookPr"))
        .and_then(|node| node.attribute("date1904"))
        .map(|v| matches!(v, "1" | "true" | "TRUE"))
        .unwrap_or(false);
    let system = if uses_1904 {
        DateSystem::Mac1904
    } else {
        DateSystem::Windows1900
    };
    let strict = doc.root_element().attribute("conformance") == Some("strict");
    Ok((system, strict))
}

pub(crate) fn parse_workbook_protection(
    xml: &str,
) -> Result<Option<WorkbookProtection>, CellsError> {
    let doc = roxmltree::Document::parse(xml).map_err(|_| CellsError::Unsupported("xlsx load"))?;
    let protection = doc
        .descendants()
        .find(|n| n.has_tag_name("workbookProtection"))
        .map(|node| {
            let mut protection = WorkbookProtection {
                structure: node
                    .attribute("lockStructure")
                    .map(|v| matches!(v, "1" | "true" | "TRUE"))
                    .unwrap_or(false),
                windows: node
                    .attribute("lockWindows")
                    .map(|v| matches!(v, "1" | "true" | "TRUE"))
                    .unwrap_or(false),
                revision: node
                    .attribute("lockRevision")
                    .map(|v| matches!(v, "1" | "true" | "TRUE"))
                    .unwrap_or(false),
                workbook_password: String::new(),
                revisions_password: String::new(),
                workbook_algorithm_name: node
                    .attribute("workbookAlgorithmName")
                    .unwrap_or_default()
                    .to_string(),
                workbook_hash_value: node
                    .attribute("workbookHashValue")
                    .unwrap_or_default()
                    .to_string(),
                workbook_salt_value: node
                    .attribute("workbookSaltValue")
                    .unwrap_or_default()
                    .to_string(),
                workbook_spin_count: node
                    .attribute("workbookSpinCount")
                    .and_then(|value| value.parse::<u32>().ok()),
                revisions_algorithm_name: node
                    .attribute("revisionsAlgorithmName")
                    .unwrap_or_default()
                    .to_string(),
                revisions_hash_value: node
                    .attribute("revisionsHashValue")
                    .unwrap_or_default()
                    .to_string(),
                revisions_salt_value: node
                    .attribute("revisionsSaltValue")
                    .unwrap_or_default()
                    .to_string(),
                revisions_spin_count: node
                    .attribute("revisionsSpinCount")
                    .and_then(|value| value.parse::<u32>().ok()),
                ..WorkbookProtection::default()
            };
            protection.set_workbook_password_legacy_hash(
                node.attribute("workbookPassword").unwrap_or_default(),
            );
            protection.set_revisions_password_legacy_hash(
                node.attribute("revisionsPassword").unwrap_or_default(),
            );
            protection
        });
    Ok(protection)
}

pub(crate) fn apply_workbook_metadata_from_workbook_xml(
    workbook: &mut Workbook,
    xml: &str,
) -> Result<(), CellsError> {
    let doc = roxmltree::Document::parse(xml).map_err(|_| CellsError::Unsupported("xlsx load"))?;
    // Excel can resolve relative external links against the saved absPath.
    // Keep its compatibility wrapper, including inherited prefixes in Requires.
    if workbook.raw_external_references_xml.is_some() {
        const MC: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";
        const X15AC: &str = "http://schemas.microsoft.com/office/spreadsheetml/2010/11/ac";
        if let Some(base) = doc.root_element().children().find(|node| {
            node.has_tag_name((MC, "AlternateContent"))
                && node
                    .descendants()
                    .any(|n| n.has_tag_name((X15AC, "absPath")))
        }) {
            workbook.raw_external_link_base_xml = Some(
                xlsx_workbook_serializer::namespaced_xml_fragment(xml, base)?,
            );
        }
    }
    if let Some(node) = doc.descendants().find(|n| n.has_tag_name("workbookPr")) {
        workbook.properties.code_name = node.attribute("codeName").unwrap_or_default().to_string();
        workbook.properties.date_compatibility = node
            .attribute("dateCompatibility")
            .map(parse_bool_attr_value);
        workbook.properties.show_objects = node
            .attribute("showObjects")
            .unwrap_or_default()
            .to_string();
        workbook.properties.filter_privacy = attr_bool(node, "filterPrivacy");
        workbook.properties.show_border_unselected_tables =
            attr_bool(node, "showBorderUnselectedTables");
        workbook.properties.show_ink_annotation = node
            .attribute("showInkAnnotation")
            .map(parse_bool_attr_value);
        workbook.properties.backup_file = attr_bool(node, "backupFile");
        workbook.properties.save_external_link_values = node
            .attribute("saveExternalLinkValues")
            .map(parse_bool_attr_value);
        workbook.properties.refresh_all_connections = node
            .attribute("refreshAllConnections")
            .map(parse_bool_attr_value);
        workbook.properties.update_links = node
            .attribute("updateLinks")
            .unwrap_or_default()
            .to_string();
        workbook.properties.hide_pivot_field_list = attr_bool(node, "hidePivotFieldList");
        workbook.properties.auto_compress_pictures = node
            .attribute("autoCompressPictures")
            .map(|_| attr_bool(node, "autoCompressPictures"));
        workbook.properties.default_theme_version = node
            .attribute("defaultThemeVersion")
            .and_then(|v| v.parse::<u32>().ok());
    }
    let mut views = doc
        .root_element()
        .children()
        .filter(|node| node.has_tag_name("bookViews"))
        .flat_map(|node| node.children())
        .filter(|node| node.has_tag_name("workbookView"));
    if let Some(node) = views.next() {
        for view in views {
            workbook.properties.view.additional_views_xml.push_str(
                &xlsx_workbook_serializer::namespaced_xml_fragment(xml, view)?,
            );
        }
        workbook.properties.view.x_window = node.attribute("xWindow").and_then(window_integer);
        workbook.properties.view.y_window = node.attribute("yWindow").and_then(window_integer);
        workbook.properties.view.window_width =
            node.attribute("windowWidth").and_then(window_integer);
        workbook.properties.view.window_height =
            node.attribute("windowHeight").and_then(window_integer);
        workbook.properties.view.active_tab = node
            .attribute("activeTab")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        workbook.properties.view.first_sheet =
            node.attribute("firstSheet").and_then(|v| v.parse().ok());
        workbook.properties.view.show_horizontal_scroll = node
            .attribute("showHorizontalScroll")
            .map(parse_bool_attr_value);
        workbook.properties.view.show_vertical_scroll = node
            .attribute("showVerticalScroll")
            .map(parse_bool_attr_value);
        workbook.properties.view.show_sheet_tabs =
            node.attribute("showSheetTabs").map(parse_bool_attr_value);
        workbook.properties.view.tab_ratio =
            node.attribute("tabRatio").and_then(|v| v.parse().ok());
        workbook.properties.view.visibility =
            node.attribute("visibility").unwrap_or_default().to_string();
        workbook.properties.view.minimized = attr_bool(node, "minimized");
        workbook.properties.view.auto_filter_date_grouping = node
            .attribute("autoFilterDateGrouping")
            .map(parse_bool_attr_value);
    }
    if let Some(node) = doc.descendants().find(|n| n.has_tag_name("calcPr")) {
        workbook.properties.calculation.calculation_id =
            node.attribute("calcId").and_then(|v| v.parse().ok());
        workbook.properties.calculation.calculation_mode =
            node.attribute("calcMode").unwrap_or_default().to_string();
        workbook.properties.calculation.full_calculation_on_load =
            attr_bool(node, "fullCalcOnLoad");
        workbook.properties.calculation.reference_mode =
            node.attribute("refMode").unwrap_or_default().to_string();
        workbook.properties.calculation.iterate = attr_bool(node, "iterate");
        workbook.properties.calculation.iterate_count =
            node.attribute("iterateCount").and_then(|v| v.parse().ok());
        workbook.properties.calculation.iterate_delta =
            node.attribute("iterateDelta").and_then(|v| v.parse().ok());
        workbook.properties.calculation.full_precision =
            node.attribute("fullPrecision").map(parse_bool_attr_value);
        workbook.properties.calculation.calculation_completed =
            node.attribute("calcCompleted").map(parse_bool_attr_value);
        workbook.properties.calculation.calculation_on_save =
            node.attribute("calcOnSave").map(parse_bool_attr_value);
        workbook.properties.calculation.concurrent_calculation =
            node.attribute("concurrentCalc").map(parse_bool_attr_value);
        workbook.properties.calculation.force_full_calculation = attr_bool(node, "forceFullCalc");
    }
    Ok(())
}

pub(crate) fn content_types_xml(
    workbook: &Workbook,
    sheet_paths: &[String],
    chart_paths: &[Vec<String>],
    comment_paths: &[CommentPartPaths],
    write_styles: bool,
) -> String {
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">"#,
    );
    xml.push_str(r#"<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>"#);
    xml.push_str(r#"<Default Extension="xml" ContentType="application/xml"/>"#);
    let has_binary_default = workbook
        .worksheets()
        .iter()
        .any(|worksheet| worksheet.page_setup.model.printer_settings_part.is_some())
        || workbook
            .preserved_package_parts
            .iter()
            .any(|part| part.path.ends_with(".bin"));
    if has_binary_default {
        xml.push_str(
            r#"<Default Extension="bin" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.printerSettings"/>"#,
        );
    }
    let mut picture_extensions = workbook
        .worksheets()
        .iter()
        // Original drawings use preserved media paths, not regenerated pictures.
        // Do not declare formats for picture models that are not written out.
        .filter(|worksheet| worksheet.original_drawing_xml.is_none())
        .flat_map(|worksheet| {
            worksheet
                .pictures
                .iter()
                .map(|picture| picture.extension.clone())
        })
        .collect::<Vec<_>>();
    picture_extensions.extend(
        workbook
            .worksheets()
            .iter()
            .flat_map(|worksheet| worksheet.preserved_drawing_parts.iter())
            .filter_map(|part| {
                Path::new(&part.path)
                    .extension()
                    .and_then(|value| value.to_str())
                    .map(str::to_ascii_lowercase)
            }),
    );
    picture_extensions.extend(
        workbook
            .worksheets()
            .iter()
            .flat_map(|worksheet| worksheet.charts.iter())
            .flat_map(|chart| chart.related_parts.iter())
            .filter(|part| {
                part.relationship_type
                    == "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image"
            })
            .filter_map(|part| {
                Path::new(&part.resolved_path)
                    .extension()
                    .and_then(|value| value.to_str())
                    .map(str::to_ascii_lowercase)
            }),
    );
    picture_extensions.sort();
    picture_extensions.dedup();
    for extension in picture_extensions {
        if extension == "bin" && has_binary_default {
            continue;
        }
        xml.push_str(&format!(
            r#"<Default Extension="{}" ContentType="{}"/>"#,
            extension,
            picture_content_type(&extension)
        ));
    }
    if workbook
        .worksheets()
        .iter()
        .any(|sheet| worksheet_legacy_drawing_xml(sheet).is_some())
    {
        xml.push_str(
            r#"<Default Extension="vml" ContentType="application/vnd.openxmlformats-officedocument.vmlDrawing"/>"#,
        );
    }
    xml.push_str(r#"<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>"#);
    if workbook.raw_theme_xml.is_some() {
        xml.push_str(
            r#"<Override PartName="/xl/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/>"#,
        );
    }
    if write_styles {
        xml.push_str(r#"<Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>"#);
    }
    xml.push_str(r#"<Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/>"#);
    if workbook.should_write_core_properties() {
        xml.push_str(&format!(
            r#"<Override PartName="/docProps/core.xml" ContentType="{}"/>"#,
            core_properties_content_type()
        ));
    }
    if workbook.should_write_extended_properties() {
        xml.push_str(&format!(
            r#"<Override PartName="/docProps/app.xml" ContentType="{}"/>"#,
            extended_properties_content_type()
        ));
    }
    let mut global_chart_number = 0usize;
    let mut preserved_paths = std::collections::BTreeSet::new();
    let sheet_parts = workbook.worksheets().iter().flat_map(|sheet| {
        // A binary picture may share its extension with printer settings.
        sheet
            .control_parts
            .iter()
            .chain(xlsx_workbook_comments::comment_related_parts(sheet))
            .chain(sheet.preserved_drawing_parts.iter().filter(|part| {
                Path::new(&part.path)
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("bin"))
            }))
    });
    for part in workbook.preserved_package_parts.iter().chain(sheet_parts) {
        if !part.content_type.is_empty() && preserved_paths.insert(part.path.clone()) {
            xml.push_str(&format!(
                r#"<Override PartName="/{}" ContentType="{}"/>"#,
                xml_escape(&part.path),
                xml_escape(&part.content_type),
            ));
        }
    }
    let mut user_shapes_counter = workbook.worksheets().len();
    for i in 0..workbook.worksheets().len() {
        let worksheet = &workbook.worksheets()[i];
        let part_path = &sheet_paths[i];
        let content_type = if worksheet.is_chartsheet() {
            "application/vnd.openxmlformats-officedocument.spreadsheetml.chartsheet+xml"
        } else {
            "application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"
        };
        xml.push_str(&format!(
            r#"<Override PartName="/{}" ContentType="{}"/>"#,
            part_path, content_type
        ));
        if worksheet_uses_pictures(worksheet) || worksheet.is_chartsheet() {
            xml.push_str(&format!(
                r#"<Override PartName="/{}" ContentType="{}"/>"#,
                worksheet_drawing_part_path(worksheet, i + 1),
                drawing_content_type()
            ));
            let charts = if let Some(chartsheet_data) = worksheet.chartsheet_data.as_ref() {
                &chartsheet_data.charts
            } else {
                &worksheet.charts
            };
            for (chart_index, chart) in charts.iter().enumerate() {
                global_chart_number += 1;
                let part_name = &chart_paths[i][chart_index];
                let content_type = if chart.content_type.is_empty() {
                    if chart.relationship_type
                        == "http://schemas.microsoft.com/office/2014/relationships/chartEx"
                    {
                        chart_ex_content_type().to_string()
                    } else {
                        chart_content_type().to_string()
                    }
                } else {
                    chart.content_type.clone()
                };
                xml.push_str(&format!(
                    r#"<Override PartName="/{}" ContentType="{}"/>"#,
                    part_name, content_type
                ));
                for related_part in resolved_chart_related_parts(
                    chart,
                    global_chart_number,
                    &mut user_shapes_counter,
                ) {
                    if !related_part.1.is_empty() && preserved_paths.insert(related_part.0.clone())
                    {
                        xml.push_str(&format!(
                            r#"<Override PartName="/{}" ContentType="{}"/>"#,
                            related_part.0, related_part.1
                        ));
                    }
                }
            }
        }
        if worksheet_uses_tables(&workbook.worksheets()[i]) {
            for table_index in 0..workbook.worksheets()[i].tables.len() {
                xml.push_str(&format!(
                    r#"<Override PartName="/xl/tables/table{}_{}.xml" ContentType="{}"/>"#,
                    i + 1,
                    table_index + 1,
                    table_content_type()
                ));
            }
        }
        if worksheet_uses_comments(&workbook.worksheets()[i]) {
            xml.push_str(&format!(
                r#"<Override PartName="/{}" ContentType="{}"/>"#,
                xml_escape(&comment_paths[i].comments),
                comment_content_type()
            ));
        }
    }
    xml.push_str("</Types>");
    xml
}

fn worksheet_relationship_ids(workbook: &Workbook) -> Vec<String> {
    let mut used: std::collections::BTreeSet<String> = workbook
        .preserved_workbook_relationships
        .iter()
        .map(|rel| rel.id.clone())
        .chain(workbook.original_shared_strings_relationship_id.clone())
        .chain(workbook.original_styles_relationship_id.clone())
        .chain(workbook.original_theme_relationship_id.clone())
        .chain(
            workbook
                .worksheets()
                .iter()
                .filter_map(|ws| ws.original_relationship_id.clone()),
        )
        .collect();
    workbook
        .worksheets()
        .iter()
        .enumerate()
        .map(|(index, worksheet)| {
            if let Some(id) = &worksheet.original_relationship_id {
                return id.clone();
            }
            let mut number = index + 1;
            loop {
                let id = format!("rId{number}");
                if used.insert(id.clone()) {
                    return id;
                }
                number += 1;
            }
        })
        .collect()
}

pub(crate) fn workbook_xml(workbook: &Workbook) -> Result<String, CellsError> {
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">"#,
    );
    if let Some(file_version) = workbook.raw_file_version_xml.as_deref() {
        xml.push_str(file_version);
    }
    if let Some(file_sharing) = workbook.raw_file_sharing_xml.as_deref() {
        xml.push_str(file_sharing);
    }
    if let Some(workbook_pr) = workbook_properties_xml(workbook) {
        xml.push_str(&workbook_pr);
    }
    if let Some(base) = &workbook.raw_external_link_base_xml {
        xml.push_str(base);
    }
    let protection = workbook.protection();
    if protection.get_is_protected() {
        xml.push_str(&workbook_protection_xml(protection)?);
    }
    if let Some(book_views) = workbook_views_xml(workbook) {
        xml.push_str(&book_views);
    }
    xml.push_str("<sheets>");
    let preserve_identity = preserve_original_sheet_identity(workbook);
    let relationship_ids = worksheet_relationship_ids(workbook);
    for (idx, sheet) in workbook.worksheets().iter().enumerate() {
        let state_attr = match sheet.visibility {
            SheetVisibility::Visible => String::new(),
            SheetVisibility::Hidden => r#" state="hidden""#.to_string(),
            SheetVisibility::VeryHidden => r#" state="veryHidden""#.to_string(),
        };
        let sheet_id = if preserve_identity {
            sheet.original_sheet_id.unwrap_or((idx + 1) as u32)
        } else {
            (idx + 1) as u32
        };
        let relationship_id = &relationship_ids[idx];
        xml.push_str(&format!(
            r#"<sheet name="{}" sheetId="{}"{} r:id="{}"/>"#,
            xml_escape(sheet.name()),
            sheet_id,
            state_attr,
            relationship_id
        ));
    }
    xml.push_str("</sheets>");
    if let Some(external_references) = workbook.raw_external_references_xml.as_deref() {
        xml.push_str(external_references);
    }
    if let Some(defined_names) = workbook_defined_names_xml(workbook)? {
        xml.push_str(&defined_names);
    }
    if let Some(calc_pr) = calculation_properties_xml(workbook) {
        xml.push_str(&calc_pr);
    }
    if let Some(views) = &workbook.custom_workbook_views_xml {
        xml.push_str(views);
    }
    if let Some(pivot_caches) = workbook.raw_pivot_caches_xml.as_deref() {
        xml.push_str(pivot_caches);
    }
    if let Some(properties) = &workbook.smart_tag_properties_xml {
        xml.push_str(properties);
    }
    if let Some(size) = &workbook.ole_size_xml {
        xml.push_str(size);
    }
    if let Some(settings) = &workbook.web_publishing_xml {
        xml.push_str(settings);
    }
    if let Some(recovery) = &workbook.file_recovery_xml {
        xml.push_str(recovery);
    }
    if let Some(extensions) = workbook.raw_workbook_extensions_xml.as_deref() {
        xml.push_str(extensions);
    }
    xml.push_str("</workbook>");
    Ok(xml)
}

pub(crate) fn root_rels_xml(workbook: &Workbook) -> String {
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
    );
    xml.push_str(
        r#"<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>"#,
    );
    xml.push_str(&root_rels_document_properties(workbook));
    xml.push_str("</Relationships>");
    xml
}

pub(crate) fn workbook_rels_xml(
    workbook: &Workbook,
    sheet_paths: &[String],
    write_styles: bool,
) -> String {
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
    );
    xml.push_str(
        &format!(
            r#"<Relationship Id="{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml"/>"#,
            workbook
                .original_shared_strings_relationship_id
                .as_deref()
                .unwrap_or("rIdSharedStrings")
        ),
    );
    if write_styles {
        xml.push_str(&format!(
            r#"<Relationship Id="{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>"#,
            workbook
                .original_styles_relationship_id
                .as_deref()
                .unwrap_or("rIdStyles")
        ));
    }
    if workbook.raw_theme_xml.is_some() {
        xml.push_str(&format!(
            r#"<Relationship Id="{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="theme/theme1.xml"/>"#,
            workbook
                .original_theme_relationship_id
                .as_deref()
                .unwrap_or("rIdTheme")
        ));
    }
    let relationship_ids = worksheet_relationship_ids(workbook);
    for i in 0..workbook.worksheets().len() {
        let worksheet = &workbook.worksheets()[i];
        let relationship_id = &relationship_ids[i];
        let relationship_type = worksheet.original_relationship_type.as_deref().unwrap_or(
            if worksheet.is_chartsheet() {
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chartsheet"
            } else {
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet"
            },
        );
        xml.push_str(&format!(
            r#"<Relationship Id="{}" Type="{}" Target="{}"/>"#,
            relationship_id,
            relationship_type,
            xml_escape(&relationship_target_from(
                "xl/workbook.xml",
                &sheet_paths[i]
            ))
        ));
    }
    for relationship in &workbook.preserved_workbook_relationships {
        xml.push_str(&format!(
            r#"<Relationship Id="{}" Type="{}" Target="{}"/>"#,
            relationship.id, relationship.relationship_type, relationship.target
        ));
    }
    xml.push_str("</Relationships>");
    xml
}

pub(crate) fn collect_shared_strings(workbook: &Workbook) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashMap::<String, usize>::new();
    for ws in workbook.worksheets() {
        for value in ws.cells.values() {
            if let CellValue::String(s) = value {
                if !seen.contains_key(s) {
                    let idx = out.len();
                    out.push(s.clone());
                    seen.insert(s.clone(), idx);
                }
            }
        }
        for value in super::worksheet::synthetic_table_cells(ws).values() {
            if let CellValue::String(s) = value {
                if !seen.contains_key(s.as_str()) {
                    let idx = out.len();
                    out.push(s.clone());
                    seen.insert(s.clone(), idx);
                }
            }
        }
    }
    out
}

pub(crate) fn shared_string_index_map(shared_strings: &[String]) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for (idx, s) in shared_strings.iter().enumerate() {
        map.insert(s.clone(), idx);
    }
    map
}

pub(crate) fn shared_strings_xml(values: &[String]) -> String {
    let mut xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="{0}" uniqueCount="{0}">"#,
        values.len()
    );
    for v in values {
        xml.push_str("<si>");
        xml.push_str(&shared_string_text_node(v));
        xml.push_str("</si>");
    }
    xml.push_str("</sst>");
    xml
}

pub(crate) fn parse_shared_strings(xml: &str) -> Result<Vec<(String, Option<String>)>, CellsError> {
    let doc = roxmltree::Document::parse(xml).map_err(|_| CellsError::Unsupported("xlsx load"))?;
    let mut out = Vec::new();
    for si in doc.descendants().filter(|n| n.has_tag_name("si")) {
        out.push((extract_visible_text(si), rich_inline_string_xml(si)));
    }
    Ok(out)
}

pub(crate) fn rich_inline_string_xml(node: roxmltree::Node<'_, '_>) -> Option<String> {
    if !node.children().any(|child| {
        child.has_tag_name("r") || child.has_tag_name("rPh") || child.has_tag_name("phoneticPr")
    }) {
        return None;
    }
    // Shared and inline strings use the same children. Keep namespace bindings
    // when moving the original runs into the regenerated worksheet.
    let mut xml = String::from("<is");
    for namespace in node.namespaces() {
        match namespace.name() {
            Some(prefix) => xml.push_str(&format!(
                r#" xmlns:{prefix}="{}""#,
                xml_escape(namespace.uri())
            )),
            None => xml.push_str(&format!(r#" xmlns="{}""#, xml_escape(namespace.uri()))),
        }
    }
    xml.push('>');
    for child in node.children().filter(roxmltree::Node::is_element) {
        // Excel can refuse to open a sheet containing repeated empty phonetic
        // guides over a zero-length span. Keep the text and all real guides.
        if child.has_tag_name("rPh")
            && child
                .attribute("sb")
                .is_some_and(|start| Some(start) == child.attribute("eb"))
            && !child
                .children()
                .any(|n| n.has_tag_name("t") && n.text().is_some())
        {
            continue;
        }
        xml.push_str(&node.document().input_text()[child.range()]);
    }
    xml.push_str("</is>");
    Some(xml)
}

pub(crate) fn extract_inline_string(cell_node: roxmltree::Node<'_, '_>) -> String {
    extract_visible_text(cell_node)
}

fn extract_visible_text(node: roxmltree::Node<'_, '_>) -> String {
    let mut text = String::new();
    for t_node in node.descendants().filter(|n| n.has_tag_name("t")) {
        if t_node
            .ancestors()
            .skip(1)
            .any(|ancestor| ancestor.has_tag_name("rPh") || ancestor.has_tag_name("phoneticPr"))
        {
            continue;
        }
        if let Some(t) = t_node.text() {
            text.push_str(t);
        }
    }
    text
}

pub(crate) fn shared_string_text_node(value: &str) -> String {
    let escaped = xml_escape(value);
    if needs_xml_space_preserve(value) {
        format!("<t xml:space=\"preserve\">{escaped}</t>")
    } else {
        format!("<t>{escaped}</t>")
    }
}

pub(crate) fn needs_xml_space_preserve(value: &str) -> bool {
    value.starts_with([' ', '\t', '\n', '\r']) || value.ends_with([' ', '\t', '\n', '\r'])
}

pub(crate) fn workbook_protection_xml(
    protection: WorkbookProtection,
) -> Result<String, CellsError> {
    let mut attrs = String::new();
    if protection.structure {
        attrs.push_str(r#" lockStructure="1""#);
    }
    if protection.windows {
        attrs.push_str(r#" lockWindows="1""#);
    }
    if protection.revision {
        attrs.push_str(r#" lockRevision="1""#);
    }
    let workbook_verifier = saved_password_verifier(
        &protection.workbook_password,
        protection.workbook_password_is_legacy_hash,
        &protection.workbook_algorithm_name,
        &protection.workbook_hash_value,
        &protection.workbook_salt_value,
        protection.workbook_spin_count,
    )?;
    let revisions_verifier = saved_password_verifier(
        &protection.revisions_password,
        protection.revisions_password_is_legacy_hash,
        &protection.revisions_algorithm_name,
        &protection.revisions_hash_value,
        &protection.revisions_salt_value,
        protection.revisions_spin_count,
    )?;

    if let Some(legacy_hash) = workbook_verifier.legacy_hash.as_deref() {
        attrs.push_str(&format!(
            r#" workbookPassword="{}""#,
            xml_escape(legacy_hash)
        ));
    }
    if !workbook_verifier.algorithm_name.is_empty() {
        attrs.push_str(&format!(
            r#" workbookAlgorithmName="{}""#,
            xml_escape(&workbook_verifier.algorithm_name)
        ));
    }
    if !workbook_verifier.hash_value.is_empty() {
        attrs.push_str(&format!(
            r#" workbookHashValue="{}""#,
            xml_escape(&workbook_verifier.hash_value)
        ));
    }
    if !workbook_verifier.salt_value.is_empty() {
        attrs.push_str(&format!(
            r#" workbookSaltValue="{}""#,
            xml_escape(&workbook_verifier.salt_value)
        ));
    }
    if let Some(spin_count) = workbook_verifier.spin_count {
        attrs.push_str(&format!(r#" workbookSpinCount="{spin_count}""#));
    }
    if let Some(legacy_hash) = revisions_verifier.legacy_hash.as_deref() {
        attrs.push_str(&format!(
            r#" revisionsPassword="{}""#,
            xml_escape(legacy_hash)
        ));
    }
    if !revisions_verifier.algorithm_name.is_empty() {
        attrs.push_str(&format!(
            r#" revisionsAlgorithmName="{}""#,
            xml_escape(&revisions_verifier.algorithm_name)
        ));
    }
    if !revisions_verifier.hash_value.is_empty() {
        attrs.push_str(&format!(
            r#" revisionsHashValue="{}""#,
            xml_escape(&revisions_verifier.hash_value)
        ));
    }
    if !revisions_verifier.salt_value.is_empty() {
        attrs.push_str(&format!(
            r#" revisionsSaltValue="{}""#,
            xml_escape(&revisions_verifier.salt_value)
        ));
    }
    if let Some(spin_count) = revisions_verifier.spin_count {
        attrs.push_str(&format!(r#" revisionsSpinCount="{spin_count}""#));
    }
    Ok(format!(r#"<workbookProtection{attrs}/>"#))
}

#[derive(Debug, Clone)]
struct SavedPasswordVerifier {
    legacy_hash: Option<String>,
    algorithm_name: String,
    hash_value: String,
    salt_value: String,
    spin_count: Option<u32>,
}

fn saved_password_verifier(
    password: &str,
    password_is_legacy_hash: bool,
    algorithm_name: &str,
    hash_value: &str,
    salt_value: &str,
    spin_count: Option<u32>,
) -> Result<SavedPasswordVerifier, CellsError> {
    if !algorithm_name.is_empty()
        || !hash_value.is_empty()
        || !salt_value.is_empty()
        || spin_count.is_some()
    {
        return Ok(SavedPasswordVerifier {
            legacy_hash: None,
            algorithm_name: algorithm_name.to_string(),
            hash_value: hash_value.to_string(),
            salt_value: salt_value.to_string(),
            spin_count,
        });
    }

    if password.is_empty() {
        return Ok(SavedPasswordVerifier {
            legacy_hash: None,
            algorithm_name: String::new(),
            hash_value: String::new(),
            salt_value: String::new(),
            spin_count: None,
        });
    }

    if password_is_legacy_hash {
        return Ok(SavedPasswordVerifier {
            legacy_hash: Some(password.to_string()),
            algorithm_name: String::new(),
            hash_value: String::new(),
            salt_value: String::new(),
            spin_count: None,
        });
    }

    let spin_count = 100_000;
    let salt = random_verifier_salt()?;
    Ok(SavedPasswordVerifier {
        legacy_hash: None,
        algorithm_name: "SHA-512".to_string(),
        hash_value: iso_password_hash_sha512(password, &salt, spin_count),
        salt_value: base64::engine::general_purpose::STANDARD.encode(salt),
        spin_count: Some(spin_count),
    })
}

fn random_verifier_salt() -> Result<[u8; 16], CellsError> {
    let mut salt = [0_u8; 16];
    getrandom::fill(&mut salt).map_err(|_| CellsError::Unsupported("xlsx save"))?;
    Ok(salt)
}

fn iso_password_hash_sha512(password: &str, salt: &[u8], spin_count: u32) -> String {
    let password_bytes = iso_password_bytes(password);
    let mut hash = Sha512::digest([salt, password_bytes.as_slice()].concat()).to_vec();
    for count in 0..spin_count {
        let mut hasher = Sha512::new();
        hasher.update(&hash);
        hasher.update(count.to_le_bytes());
        hash = hasher.finalize().to_vec();
    }
    base64::engine::general_purpose::STANDARD.encode(hash)
}

fn iso_password_bytes(password: &str) -> Vec<u8> {
    let truncated: String = password.chars().take(255).collect();
    let mut utf16: Vec<u16> = truncated.encode_utf16().collect();
    if utf16.first() == Some(&0xFEFF) {
        utf16.remove(0);
    }
    utf16.into_iter().flat_map(u16::to_le_bytes).collect()
}

// Some producers write integral window coordinates in scientific notation.
fn window_integer<T: TryFrom<i64>>(text: &str) -> Option<T> {
    let value = text.parse::<f64>().ok()?;
    if value.fract() != 0.0 {
        return None;
    }
    T::try_from(value as i64).ok()
}

fn attr_bool(node: roxmltree::Node<'_, '_>, name: &str) -> bool {
    node.attribute(name)
        .map(parse_bool_attr_value)
        .unwrap_or(false)
}

fn parse_bool_attr_value(value: &str) -> bool {
    matches!(value, "1" | "true" | "TRUE")
}

fn workbook_properties_xml(workbook: &Workbook) -> Option<String> {
    let properties = workbook.properties();
    let mut attrs = String::new();
    if workbook.date_system() == DateSystem::Mac1904 {
        attrs.push_str(r#" date1904="1""#);
    }
    if let Some(value) = properties.date_compatibility {
        attrs.push_str(&format!(r#" dateCompatibility="{}""#, u8::from(value)));
    }
    if !properties.get_code_name().is_empty() {
        attrs.push_str(&format!(
            r#" codeName="{}""#,
            xml_escape(properties.get_code_name())
        ));
    }
    if properties.get_show_objects() != "all" || !properties.show_objects.is_empty() {
        attrs.push_str(&format!(
            r#" showObjects="{}""#,
            properties.get_show_objects()
        ));
    }
    if properties.get_filter_privacy() {
        attrs.push_str(r#" filterPrivacy="1""#);
    }
    if properties.get_show_border_unselected_tables() {
        attrs.push_str(r#" showBorderUnselectedTables="1""#);
    }
    if let Some(value) = properties.show_ink_annotation {
        attrs.push_str(&format!(r#" showInkAnnotation="{}""#, u8::from(value)));
    }
    if properties.get_backup_file() {
        attrs.push_str(r#" backupFile="1""#);
    }
    if let Some(value) = properties.save_external_link_values {
        attrs.push_str(&format!(r#" saveExternalLinkValues="{}""#, u8::from(value)));
    }
    if let Some(value) = properties.refresh_all_connections {
        attrs.push_str(&format!(r#" refreshAllConnections="{}""#, u8::from(value)));
    }
    if properties.get_update_links() != "userSet" || !properties.update_links.is_empty() {
        attrs.push_str(&format!(
            r#" updateLinks="{}""#,
            properties.get_update_links()
        ));
    }
    if properties.get_hide_pivot_field_list() {
        attrs.push_str(r#" hidePivotFieldList="1""#);
    }
    if let Some(value) = properties.get_default_theme_version() {
        attrs.push_str(&format!(r#" defaultThemeVersion="{value}""#));
    }
    if let Some(value) = properties.auto_compress_pictures {
        attrs.push_str(&format!(r#" autoCompressPictures="{}""#, u8::from(value)));
    }
    if attrs.is_empty() {
        None
    } else {
        Some(format!("<workbookPr{attrs}/>"))
    }
}

fn workbook_views_xml(workbook: &Workbook) -> Option<String> {
    let view = workbook.properties().get_view();
    if view.is_default() {
        return None;
    }
    let mut attrs = String::new();
    if view.x_window.is_some() {
        attrs.push_str(&format!(r#" xWindow="{}""#, view.get_x_window()));
    }
    if view.y_window.is_some() {
        attrs.push_str(&format!(r#" yWindow="{}""#, view.get_y_window()));
    }
    if view.window_width.is_some() {
        attrs.push_str(&format!(r#" windowWidth="{}""#, view.get_window_width()));
    }
    if view.window_height.is_some() {
        attrs.push_str(&format!(r#" windowHeight="{}""#, view.get_window_height()));
    }
    if view.get_active_tab() != 0 {
        attrs.push_str(&format!(r#" activeTab="{}""#, view.get_active_tab()));
    }
    if view.first_sheet.is_some() {
        attrs.push_str(&format!(r#" firstSheet="{}""#, view.get_first_sheet()));
    }
    if !view.get_show_horizontal_scroll() {
        attrs.push_str(r#" showHorizontalScroll="0""#);
    }
    if !view.get_show_vertical_scroll() {
        attrs.push_str(r#" showVerticalScroll="0""#);
    }
    if !view.get_show_sheet_tabs() {
        attrs.push_str(r#" showSheetTabs="0""#);
    }
    if view.tab_ratio.is_some() {
        attrs.push_str(&format!(r#" tabRatio="{}""#, view.get_tab_ratio()));
    }
    if !view.visibility.is_empty() {
        attrs.push_str(&format!(r#" visibility="{}""#, view.get_visibility()));
    }
    if view.get_minimized() {
        attrs.push_str(r#" minimized="1""#);
    }
    if view.auto_filter_date_grouping == Some(false) {
        attrs.push_str(r#" autoFilterDateGrouping="0""#);
    }
    Some(format!(
        "<bookViews><workbookView{attrs}/>{}</bookViews>",
        view.additional_views_xml
    ))
}

fn calculation_properties_xml(workbook: &Workbook) -> Option<String> {
    let calc = workbook.properties().get_calculation();
    if calc.is_default() {
        return Some(r#"<calcPr calcId="0"/>"#.to_string());
    }
    let mut attrs = String::new();
    if let Some(value) = calc.get_calculation_id() {
        attrs.push_str(&format!(r#" calcId="{value}""#));
    }
    if !calc.calculation_mode.is_empty() {
        attrs.push_str(&format!(r#" calcMode="{}""#, calc.get_calculation_mode()));
    }
    if calc.get_full_calculation_on_load() {
        attrs.push_str(r#" fullCalcOnLoad="1""#);
    }
    if !calc.reference_mode.is_empty() {
        attrs.push_str(&format!(r#" refMode="{}""#, calc.get_reference_mode()));
    }
    if calc.get_iterate() {
        attrs.push_str(r#" iterate="1""#);
    }
    if calc.iterate_count.is_some() {
        attrs.push_str(&format!(r#" iterateCount="{}""#, calc.get_iterate_count()));
    }
    if calc.iterate_delta.is_some() {
        attrs.push_str(&format!(r#" iterateDelta="{}""#, calc.get_iterate_delta()));
    }
    if calc.full_precision == Some(false) {
        attrs.push_str(r#" fullPrecision="0""#);
    }
    if calc.calculation_completed == Some(false) {
        attrs.push_str(r#" calcCompleted="0""#);
    }
    if calc.calculation_on_save == Some(false) {
        attrs.push_str(r#" calcOnSave="0""#);
    }
    if calc.concurrent_calculation == Some(false) {
        attrs.push_str(r#" concurrentCalc="0""#);
    }
    if calc.get_force_full_calculation() {
        attrs.push_str(r#" forceFullCalc="1""#);
    }
    Some(format!(r#"<calcPr{attrs}/>"#))
}

fn resolved_chart_related_parts(
    chart: &ChartData,
    chart_number: usize,
    user_shapes_counter: &mut usize,
) -> Vec<(String, String)> {
    chart.related_parts
        .iter()
        .map(|part| {
            let path = if part.target.contains('/') || part.target.contains('\\') {
                if part.relationship_type
                    == "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chartUserShapes"
                {
                    resolved_chart_related_part_path(part, chart_number, user_shapes_counter)
                } else {
                    part.resolved_path.clone()
                }
            } else {
                resolved_chart_related_part_path(part, chart_number, user_shapes_counter)
            };
            (path, part.content_type.clone())
        })
        .collect()
}

pub(crate) fn renumber_chart_companion_target(
    original_target: &str,
    chart_number: usize,
) -> String {
    if original_target.contains('/') || original_target.contains('\\') {
        return original_target.replace('\\', "/");
    }

    let Some(dot_index) = original_target.rfind('.') else {
        return original_target.to_string();
    };
    let (base, suffix) = original_target.split_at(dot_index);
    let trimmed = base.trim_end_matches(|ch: char| ch.is_ascii_digit());
    if trimmed.is_empty() || trimmed == base {
        original_target.to_string()
    } else {
        format!("{trimmed}{chart_number}{suffix}")
    }
}

pub(crate) fn resolve_chart_companion_path(target: &str) -> String {
    let mut parts = Vec::new();
    for segment in format!("xl/charts/{}", target.replace('\\', "/")).split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            value => parts.push(value.to_string()),
        }
    }
    parts.join("/")
}

pub(crate) fn resolved_chart_related_part_path(
    part: &ChartRelatedPart,
    chart_number: usize,
    user_shapes_counter: &mut usize,
) -> String {
    if part.target.contains('/') || part.target.contains('\\') {
        if part.relationship_type
            == "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chartUserShapes"
            && !part.resolved_path.is_empty()
        {
            part.resolved_path.clone()
        } else {
            *user_shapes_counter += 1;
            format!("xl/drawings/drawing{}.xml", *user_shapes_counter)
        }
    } else {
        let renumbered = renumber_chart_companion_target(&part.target, chart_number);
        resolve_chart_companion_path(&renumbered)
    }
}
