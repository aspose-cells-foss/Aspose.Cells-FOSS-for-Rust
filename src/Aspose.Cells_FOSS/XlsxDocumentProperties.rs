use super::*;
use chrono::{DateTime, SecondsFormat, Utc};

const CORE_TYPE: &str =
    "http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties";
const APP_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties";
const CUSTOM_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/custom-properties";
const CUSTOM_PATH: &str = "docProps/custom.xml";
const LABELS_TYPE: &str =
    "http://schemas.microsoft.com/office/2020/02/relationships/classificationlabels";
const LABELS_PATH: &str = "docMetadata/LabelInfo.xml";
const TASKPANES_TYPE: &str =
    "http://schemas.microsoft.com/office/2011/relationships/webextensiontaskpanes";
const CUSTOM_UI_TYPE: &str =
    "http://schemas.microsoft.com/office/2006/relationships/ui/extensibility";
const CUSTOM_UI_2010_TYPE: &str =
    "http://schemas.microsoft.com/office/2007/relationships/ui/extensibility";
const USER_CUSTOMIZATION_TYPE: &str =
    "http://schemas.microsoft.com/office/2006/relationships/ui/userCustomization";
const THUMBNAIL_TYPE: &str =
    "http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail";

impl Workbook {
    pub(crate) fn should_write_extended_properties(&self) -> bool {
        self.document_properties.has_extended_properties()
            || (self.raw_extended_properties_xml.is_some()
                && self.document_properties.extended == self.original_document_properties.extended)
    }

    pub(crate) fn should_write_core_properties(&self) -> bool {
        self.document_properties.has_core_properties()
            || (self.raw_core_properties_xml.is_some()
                && self.document_properties.core == self.original_document_properties.core)
    }
}

pub(crate) fn core_properties_content_type() -> &'static str {
    "application/vnd.openxmlformats-package.core-properties+xml"
}

pub(crate) fn extended_properties_content_type() -> &'static str {
    "application/vnd.openxmlformats-officedocument.extended-properties+xml"
}

pub(crate) fn root_rels_document_properties(workbook: &Workbook) -> String {
    let mut xml = String::new();
    if workbook.should_write_core_properties() {
        xml.push_str(&format!(
            r#"<Relationship Id="rIdCoreProperties" Type="{CORE_TYPE}" Target="docProps/core.xml"/>"#
        ));
    }
    if workbook.should_write_extended_properties() {
        xml.push_str(&format!(
            r#"<Relationship Id="rIdExtendedProperties" Type="{APP_TYPE}" Target="docProps/app.xml"/>"#
        ));
    }
    if let Some(path) = &workbook.web_extension_taskpanes_path {
        xml.push_str(&format!(
            r#"<Relationship Id="rIdTaskpanes" Type="{TASKPANES_TYPE}" Target="{}"/>"#,
            xml_escape(path)
        ));
    }
    for (index, rel) in workbook.custom_ui_relationships.iter().enumerate() {
        xml.push_str(&format!(
            r#"<Relationship Id="rIdCustomUI{index}" Type="{}" Target="{}"/>"#,
            xml_escape(&rel.relationship_type),
            xml_escape(&rel.target)
        ));
    }
    if workbook
        .preserved_package_parts
        .iter()
        .any(|part| part.path == LABELS_PATH)
    {
        xml.push_str(&format!(
            r#"<Relationship Id="rIdLabels" Type="{LABELS_TYPE}" Target="{LABELS_PATH}"/>"#
        ));
    }
    if workbook
        .preserved_package_parts
        .iter()
        .any(|part| part.path == CUSTOM_PATH)
    {
        xml.push_str(&format!(
            r#"<Relationship Id="rIdCustomProperties" Type="{CUSTOM_TYPE}" Target="{CUSTOM_PATH}"/>"#
        ));
    }
    if let Some(part) = workbook
        .preserved_package_parts
        .iter()
        .find(|part| part.path.starts_with("docProps/thumbnail."))
    {
        xml.push_str(&format!(
            r#"<Relationship Id="rIdThumbnail" Type="{THUMBNAIL_TYPE}" Target="{}"/>"#,
            xml_escape(&part.path)
        ));
    }
    xml
}

pub(crate) fn build_core_properties_xml(props: &CoreDocumentProperties) -> String {
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">"#,
    );
    push_tag(&mut xml, "dc:title", props.get_title());
    push_tag(&mut xml, "dc:subject", props.get_subject());
    push_tag(&mut xml, "dc:creator", props.get_creator());
    push_tag(&mut xml, "cp:keywords", props.get_keywords());
    push_tag(&mut xml, "dc:description", props.get_description());
    push_tag(&mut xml, "cp:lastModifiedBy", props.get_last_modified_by());
    push_tag(&mut xml, "cp:revision", props.get_revision());
    push_tag(&mut xml, "cp:category", props.get_category());
    push_tag(&mut xml, "cp:contentStatus", props.get_content_status());
    push_date_tag(&mut xml, "dcterms:created", props.get_created());
    push_date_tag(&mut xml, "dcterms:modified", props.get_modified());
    xml.push_str("</cp:coreProperties>");
    xml
}

pub(crate) fn build_extended_properties_xml(props: &ExtendedDocumentProperties) -> String {
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties">"#,
    );
    push_tag(&mut xml, "Application", props.get_application());
    push_tag(&mut xml, "AppVersion", props.get_app_version());
    push_tag(&mut xml, "Company", props.get_company());
    push_tag(&mut xml, "Manager", props.get_manager());
    if let Some(value) = props.get_doc_security() {
        xml.push_str(&format!("<DocSecurity>{value}</DocSecurity>"));
    }
    push_tag(&mut xml, "HyperlinkBase", props.get_hyperlink_base());
    if let Some(value) = props.get_scale_crop() {
        xml.push_str(&format!("<ScaleCrop>{}</ScaleCrop>", bool_text(value)));
    }
    if let Some(value) = props.get_links_up_to_date() {
        xml.push_str(&format!(
            "<LinksUpToDate>{}</LinksUpToDate>",
            bool_text(value)
        ));
    }
    if let Some(value) = props.get_shared_doc() {
        xml.push_str(&format!("<SharedDoc>{}</SharedDoc>", bool_text(value)));
    }
    xml.push_str("</Properties>");
    xml
}

pub(crate) fn load_document_properties(
    workbook: &mut Workbook,
    zip: &mut ZipArchive<impl Read + Seek>,
    content_types_xml: &str,
) -> Result<(), CellsError> {
    let root_rels = read_zip_entry_to_string(zip, "_rels/.rels").ok();
    let Some(root_rels) = root_rels else {
        return Ok(());
    };
    for rel in parse_relationship_records(&root_rels)? {
        let target = rel.target.trim_start_matches('/');
        if rel.relationship_type == THUMBNAIL_TYPE {
            if let Some(ext) = Path::new(target).extension().and_then(|ext| ext.to_str()) {
                let content_type = picture_content_type(ext);
                if content_type.starts_with("image/") {
                    if let Ok(raw_data) = read_zip_entry_to_bytes(zip, target) {
                        workbook.preserved_package_parts.push(PreservedPackagePart {
                            path: format!("docProps/thumbnail.{ext}"),
                            content_type: content_type.to_string(),
                            data: PreservedPartData::Bytes(raw_data),
                        });
                    }
                }
            }
        } else if !rel.external
            && matches!(
                rel.relationship_type.as_str(),
                TASKPANES_TYPE | CUSTOM_UI_TYPE | CUSTOM_UI_2010_TYPE | USER_CUSTOMIZATION_TYPE
            )
        {
            // Some workbooks retain the ribbon relationship after removing its XML.
            if rel.relationship_type != TASKPANES_TYPE
                && !zip
                    .file_names()
                    .any(|name| name.eq_ignore_ascii_case(target))
            {
                continue;
            }
            xlsx_workbook_serializer::preserve_related_package_parts(
                zip,
                &mut workbook.preserved_package_parts,
                vec![target.to_string()],
                content_types_xml,
            )?;
            if rel.relationship_type == TASKPANES_TYPE {
                workbook.web_extension_taskpanes_path = Some(target.to_string());
            } else {
                workbook.custom_ui_relationships.push(rel);
            }
        } else if rel.relationship_type == LABELS_TYPE {
            workbook.preserved_package_parts.push(PreservedPackagePart {
                path: LABELS_PATH.into(),
                content_type: "application/vnd.ms-office.classificationlabels+xml".into(),
                data: PreservedPartData::Bytes(read_zip_entry_to_bytes(zip, target)?),
            });
        } else if rel.relationship_type == CUSTOM_TYPE {
            if let Ok(raw_data) = read_zip_entry_to_bytes(zip, target) {
                workbook.preserved_package_parts.push(PreservedPackagePart {
                    path: CUSTOM_PATH.into(),
                    content_type: "application/vnd.openxmlformats-officedocument.custom-properties+xml".into(),
                    data: PreservedPartData::Bytes(raw_data),
                });
            }
        } else if target == "docProps/core.xml" {
            let xml = read_zip_entry_to_string(zip, target)?;
            workbook.raw_core_properties_xml = Some(apply_core_properties_from_xml(
                &mut workbook.document_properties.core,
                &xml,
            )?);
        } else if target == "docProps/app.xml" {
            let xml = read_zip_entry_to_string(zip, target)?;
            workbook.raw_extended_properties_xml = Some(xml.clone());
            apply_extended_properties_from_xml(&mut workbook.document_properties.extended, &xml)?;
        }
    }
    workbook.original_document_properties = workbook.document_properties.clone();
    Ok(())
}

fn apply_core_properties_from_xml(
    props: &mut CoreDocumentProperties,
    xml: &str,
) -> Result<String, CellsError> {
    let doc = roxmltree::Document::parse(xml).map_err(|_| CellsError::Unsupported("xlsx load"))?;
    props.title = read_tag_text(&doc, "title");
    props.subject = read_tag_text(&doc, "subject");
    props.creator = read_tag_text(&doc, "creator");
    props.keywords = read_tag_text(&doc, "keywords");
    props.description = read_tag_text(&doc, "description");
    props.last_modified_by = read_tag_text(&doc, "lastModifiedBy");
    props.revision = read_tag_text(&doc, "revision");
    props.category = read_tag_text(&doc, "category");
    props.content_status = read_tag_text(&doc, "contentStatus");
    props.created = read_tag_datetime(&doc, "created");
    props.modified = read_tag_datetime(&doc, "modified");

    // Some producers rebind the cp prefix to a different namespace on
    // individual properties. Excel rejects those when loading the core part.
    // Repair just the affected text elements, keeping other metadata intact.
    let mut saved = xml.to_string();
    let root = doc.root_element();
    for node in root.children().rev().filter(|n| n.is_element()) {
        let tag = node.tag_name();
        if matches!(tag.name(), "lastModifiedBy" | "revision")
            && tag.namespace() != root.tag_name().namespace()
        {
            let name = tag.name();
            let text = xml_escape(node.text().unwrap_or_default());
            saved.replace_range(node.range(), &format!(
                r#"<cp:{name} xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties">{text}</cp:{name}>"#
            ));
        }
    }
    Ok(saved)
}

fn apply_extended_properties_from_xml(
    props: &mut ExtendedDocumentProperties,
    xml: &str,
) -> Result<(), CellsError> {
    let doc = roxmltree::Document::parse(xml).map_err(|_| CellsError::Unsupported("xlsx load"))?;
    props.application = read_tag_text(&doc, "Application");
    props.app_version = read_tag_text(&doc, "AppVersion");
    props.company = read_tag_text(&doc, "Company");
    props.manager = read_tag_text(&doc, "Manager");
    props.doc_security = read_tag_text(&doc, "DocSecurity").parse::<u32>().ok();
    props.hyperlink_base = read_tag_text(&doc, "HyperlinkBase");
    props.scale_crop = parse_bool_text(&read_tag_text(&doc, "ScaleCrop"));
    props.links_up_to_date = parse_bool_text(&read_tag_text(&doc, "LinksUpToDate"));
    props.shared_doc = parse_bool_text(&read_tag_text(&doc, "SharedDoc"));
    Ok(())
}

fn push_tag(xml: &mut String, tag: &str, value: &str) {
    if value.is_empty() {
        return;
    }
    xml.push_str(&format!("<{tag}>{}</{tag}>", xml_escape(value)));
}

fn push_date_tag(xml: &mut String, tag: &str, value: Option<DateTime<Utc>>) {
    let Some(value) = value else {
        return;
    };
    let formatted = value.to_rfc3339_opts(SecondsFormat::Secs, true);
    xml.push_str(&format!(
        r#"<{tag} xsi:type="dcterms:W3CDTF">{formatted}</{tag}>"#
    ));
}

fn read_tag_text(doc: &roxmltree::Document<'_>, local_name: &str) -> String {
    doc.descendants()
        .find(|n| n.tag_name().name() == local_name)
        .and_then(|n| n.text())
        .unwrap_or_default()
        .to_string()
}

fn read_tag_datetime(doc: &roxmltree::Document<'_>, local_name: &str) -> Option<DateTime<Utc>> {
    let text = read_tag_text(doc, local_name);
    if text.is_empty() {
        return None;
    }
    DateTime::parse_from_rfc3339(&text)
        .ok()
        .map(|value| value.with_timezone(&Utc))
}

fn bool_text(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}

fn parse_bool_text(value: &str) -> Option<bool> {
    match value {
        "1" | "true" | "TRUE" => Some(true),
        "0" | "false" | "FALSE" => Some(false),
        _ if value.is_empty() => None,
        _ => None,
    }
}
