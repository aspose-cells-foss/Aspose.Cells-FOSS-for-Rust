use super::*;
use std::collections::BTreeSet;

pub(crate) fn load_workbook(path: impl AsRef<Path>) -> Result<Workbook, CellsError> {
    let file = File::open(path.as_ref()).map_err(|_| CellsError::Unsupported("xlsx load"))?;
    load_workbook_from_reader(file)
}

pub(crate) fn load_workbook_from_reader<R: Read + Seek>(
    mut reader: R,
) -> Result<Workbook, CellsError> {
    let position = reader
        .stream_position()
        .map_err(|_| CellsError::Unsupported("xlsx load"))?;
    let mut signature = [0u8; 8];
    reader
        .read_exact(&mut signature)
        .map_err(|_| CellsError::Unsupported("xlsx load"))?;
    reader
        .seek(std::io::SeekFrom::Start(position))
        .map_err(|_| CellsError::Unsupported("xlsx load"))?;
    if signature == [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1] {
        // Excel opens some encrypted OOXML workbooks without a password prompt,
        // using its built-in default password. Keep this separate from ZIP parsing.
        let mut encrypted = Vec::new();
        reader
            .read_to_end(&mut encrypted)
            .map_err(|_| CellsError::Unsupported("xlsx load"))?;
        let decrypted = office_crypto::decrypt_from_bytes(encrypted, "VelvetSweatshop")
            .map_err(|error| CellsError::InvalidInput(format!(
                "Cannot open the encrypted/compound workbook with Excel's default password: {error}"
            )))?;
        if !decrypted.starts_with(b"PK\x03\x04") {
            return Err(CellsError::InvalidInput(
                "Cannot decrypt this workbook with Excel's default password; an opening password may be required."
                    .to_string(),
            ));
        }
        return load_workbook_from_zip_reader(std::io::Cursor::new(decrypted));
    }
    load_workbook_from_zip_reader(reader)
}

fn load_workbook_from_zip_reader<R: Read + Seek>(reader: R) -> Result<Workbook, CellsError> {
    let mut zip = ZipArchive::new(reader).map_err(|_| CellsError::Unsupported("xlsx load"))?;

    const WORKBOOK_PATH: &str = "xl/workbook.xml";
    let workbook_path = read_zip_entry_to_string(&mut zip, "_rels/.rels")
        .ok()
        .and_then(|xml| relationship_target_by_type(
            &xml,
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument",
        ))
        .map(|target| resolve_relationship_target("", &target))
        .unwrap_or_else(|| WORKBOOK_PATH.to_string());
    let workbook_xml = read_zip_entry_to_string(&mut zip, &workbook_path)?;
    let workbook_rels_xml =
        read_zip_entry_to_string(&mut zip, &worksheet_relationships_path(&workbook_path))?;
    let content_types_xml = read_zip_entry_to_string(&mut zip, "[Content_Types].xml")?;
    let mut workbook_relationships = parse_relationship_records(&workbook_rels_xml)?;
    // The writer emits xl/workbook.xml. Rebase relative targets once so that
    // imported parts keep their package locations after the workbook moves.
    if workbook_path != WORKBOOK_PATH {
        for rel in &mut workbook_relationships {
            if !rel.target.starts_with('/') && !rel.target.contains(':') {
                let part = resolve_relationship_target(&workbook_path, &rel.target);
                rel.target = relationship_target_from(WORKBOOK_PATH, &part);
            }
        }
    }
    let workbook_part = |kind: &str, default: &str| {
        let rel_type =
            format!("http://schemas.openxmlformats.org/officeDocument/2006/relationships/{kind}");
        workbook_relationships
            .iter()
            .find(|rel| rel.relationship_type == rel_type)
            .map_or_else(
                || default.to_string(),
                |rel| resolve_relationship_target("xl/workbook.xml", &rel.target),
            )
    };
    let styles_xml =
        read_zip_entry_to_string(&mut zip, &workbook_part("styles", "xl/styles.xml")).ok();
    let shared_strings_xml = read_zip_entry_to_string(
        &mut zip,
        &workbook_part("sharedStrings", "xl/sharedStrings.xml"),
    )
    .ok();
    let shared_strings = if let Some(xml) = shared_strings_xml {
        parse_shared_strings(&xml)?
    } else {
        Vec::new()
    };
    let (date_system, strict) = parse_workbook_date_system(&workbook_xml)?;
    let protection = parse_workbook_protection(&workbook_xml)?;
    let style_infos = if let Some(ref xml) = styles_xml {
        parse_style_infos(xml)?
    } else {
        Vec::new()
    };
    let differential_styles = if let Some(ref xml) = styles_xml {
        parse_differential_style_infos(xml)?
    } else {
        Vec::new()
    };
    let default_style = Rc::new(RefCell::new(
        style_infos
            .first()
            .map(style_from_parsed_info)
            .unwrap_or_default(),
    ));

    let raw_theme_xml = relationship_target_by_type(
        &workbook_rels_xml,
        "http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme",
    )
    .map(|target| resolve_relationship_target(&workbook_path, &target))
    .and_then(|path| read_zip_entry_to_string(&mut zip, &path).ok());
    let types = roxmltree::Document::parse(&content_types_xml)
        .map_err(|_| CellsError::Unsupported("xlsx content types"))?;
    let content_type_overrides = parse_content_type_overrides(&types);
    let binary_image_type = types
        .descendants()
        .find(|node| {
            node.has_tag_name("Default")
                && node
                    .attribute("Extension")
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("bin"))
        })
        .and_then(|node| node.attribute("ContentType"))
        .filter(|mime| mime.starts_with("image/"));
    let sheet_entries = parse_workbook_sheets(&workbook_xml)?;

    let mut worksheets = Vec::new();
    for (sheet_name, rid, sheet_id, visibility) in sheet_entries {
        // Legacy workbooks can retain very hidden module tabs with an empty
        // relationship ID. Keep the slot so sheet-scoped names and activeTab
        // still point to the same sheets. The writer assigns a new part and ID.
        if rid.is_empty() && visibility == SheetVisibility::VeryHidden {
            let mut worksheet = Worksheet::new_named(&sheet_name, default_style.clone());
            worksheet.original_sheet_id = Some(sheet_id);
            worksheet.visibility = visibility;
            worksheets.push(worksheet);
            continue;
        }
        let relationship = workbook_relationships
            .iter()
            .find(|relationship| relationship.id == rid)
            .ok_or(CellsError::Unsupported("xlsx load"))?;
        let sheet_path = resolve_relationship_target("xl/workbook.xml", &relationship.target);
        let worksheet = if relationship.relationship_type
            == "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chartsheet"
        {
            load_chartsheet_xml(
                &mut zip,
                &sheet_name,
                &sheet_path,
                &content_type_overrides,
                default_style.clone(),
            )?
        } else {
            let sheet_xml = read_zip_entry_to_string(&mut zip, &sheet_path)?;
            let mut worksheet = load_worksheet_xml(
                &sheet_name,
                &sheet_xml,
                &shared_strings,
                &style_infos,
                &differential_styles,
                date_system,
                strict,
            )?;
            worksheet.default_style = default_style.clone();
            let worksheet_rels_path = worksheet_relationships_path(&sheet_path);
            let worksheet_rels_xml = read_zip_entry_to_string(&mut zip, &worksheet_rels_path).ok();
            if let Some(xml) = worksheet_rels_xml.as_deref() {
                worksheet.pivot_table_relationships = parse_relationship_records(xml)?
                    .into_iter()
                    .filter(|rel| rel.relationship_type == PIVOT_TABLE_REL_TYPE)
                    .collect();
            }
            load_worksheet_controls(
                &mut zip,
                &mut worksheet,
                &sheet_path,
                &sheet_xml,
                worksheet_rels_xml.as_deref(),
                &content_types_xml,
            )?;
            load_hyperlinks_for_worksheet(
                &mut worksheet,
                &sheet_xml,
                worksheet_rels_xml.as_deref(),
            )?;
            load_tables_for_worksheet(
                &mut worksheet,
                &sheet_xml,
                worksheet_rels_xml.as_deref(),
                |target| {
                    let path = resolve_relationship_target(&sheet_path, target);
                    let xml = read_zip_entry_to_string(&mut zip, &path).ok()?;
                    let rels =
                        read_zip_entry_to_string(&mut zip, &worksheet_relationships_path(&path))
                            .ok();
                    Some((xml, rels))
                },
            )?;
            let comments_xml = worksheet_rels_xml
                .as_deref()
                .and_then(|rels_xml| {
                    relationship_target_by_type(rels_xml, comments_relationship_type())
                        .map(|target| resolve_relationship_target(&sheet_path, &target))
                })
                .and_then(|path| read_zip_entry_to_string(&mut zip, &path).ok());
            worksheet.original_comments_part_path =
                worksheet_rels_xml.as_deref().and_then(|rels_xml| {
                    relationship_target_by_type(rels_xml, comments_relationship_type())
                        .map(|target| resolve_relationship_target(&sheet_path, &target))
                });
            if let Some(rels_xml) = worksheet_rels_xml.as_deref() {
                let relationships = parse_relationship_records(rels_xml)?;
                worksheet.original_comments_relationship_id = relationships
                    .iter()
                    .find(|relationship| {
                        relationship.relationship_type == comments_relationship_type()
                    })
                    .map(|relationship| relationship.id.clone());
                // Header images and notes use the same relationship type but
                // distinct VML parts, in either order.
                if let Some(vml) = relationships.iter().find(|rel| {
                    rel.relationship_type == vml_drawing_relationship_type()
                        && Some(&rel.id) != worksheet.header_footer_drawing_id.as_ref()
                }) {
                    worksheet.original_comment_vml_relationship_id = Some(vml.id.clone());
                    worksheet.original_comment_vml_part_path =
                        Some(resolve_relationship_target(&sheet_path, &vml.target));
                }
            }
            let vml_xml = worksheet
                .original_comment_vml_part_path
                .as_deref()
                .and_then(|path| read_zip_entry_to_string(&mut zip, path).ok());
            load_comments_for_worksheet(
                &mut worksheet,
                comments_xml.as_deref(),
                vml_xml.as_deref(),
            )?;
            // Imported note extensions can reference metadata via commentsN.xml.rels.
            if let Some(path) = worksheet.original_comments_part_path.as_deref() {
                preserve_related_package_parts(
                    &mut zip,
                    &mut worksheet.comment_parts,
                    vec![drawing_relationships_path(path)],
                    &content_types_xml,
                )?;
            }
            // Emit a printer-settings reference only when its part is available.
            let printer_id = worksheet
                .page_setup
                .model
                .printer_settings_relationship_id
                .take();
            if let Some(rels_xml) = worksheet_rels_xml.as_deref() {
                if let Some(printer_settings_relationship) = parse_relationship_records(rels_xml)?
                    .into_iter()
                    .find(|relationship| {
                        relationship.relationship_type
                            == "http://schemas.openxmlformats.org/officeDocument/2006/relationships/printerSettings"
                            && printer_id.as_ref() == Some(&relationship.id)
                    })
                {
                    let part_path =
                        resolve_relationship_target(&sheet_path, &printer_settings_relationship.target);
                    if let Ok(raw_data) = read_zip_entry_to_bytes(&mut zip, &part_path) {
                        worksheet.page_setup.model.printer_settings_relationship_id =
                            Some(printer_settings_relationship.id);
                        worksheet.page_setup.model.printer_settings_part =
                            Some(PreservedPackagePart {
                                path: part_path.clone(),
                                content_type: content_type_overrides
                                    .get(&part_path)
                                    .cloned()
                                    .unwrap_or_default(),
                                data: PreservedPartData::Bytes(raw_data),
                            });
                    }
                }
            }
            let drawing_xml = worksheet_rels_xml
                .as_deref()
                .and_then(|rels_xml| {
                    relationship_target_by_type(
                        rels_xml,
                        "http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing",
                    )
                    .map(|target| resolve_relationship_target(&sheet_path, &target))
                })
                .and_then(|path| read_zip_entry_to_string(&mut zip, &path).ok());
            let drawing_rels_xml = drawing_xml.as_ref().and_then(|_| {
                worksheet_rels_xml
                    .as_deref()
                    .and_then(|rels_xml| {
                        relationship_target_by_type(
                            rels_xml,
                            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing",
                        )
                        .map(|target| resolve_relationship_target(&sheet_path, &target))
                    })
                    .map(|path| drawing_relationships_path(&path))
                    .and_then(|path| read_zip_entry_to_string(&mut zip, &path).ok())
            });
            let drawing_path = worksheet_rels_xml.as_deref().and_then(|rels_xml| {
                relationship_target_by_type(
                    rels_xml,
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing",
                )
                .map(|target| resolve_relationship_target(&sheet_path, &target))
            });
            worksheet.original_drawing_relationship_id = worksheet_rels_xml
                .as_deref()
                .and_then(|rels_xml| {
                    parse_relationship_records(rels_xml).ok().and_then(|relationships| {
                        relationships.into_iter().find(|relationship| {
                            relationship.relationship_type
                                == "http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing"
                        })
                    })
                })
                .map(|relationship| relationship.id);
            worksheet.original_drawing_part_path = drawing_path.clone();
            worksheet.original_drawing_xml = drawing_xml.clone();
            worksheet.original_drawing_relationships_xml = drawing_rels_xml.clone();
            let (drawing_media, drawing_charts) = load_drawing_assets(
                &mut zip,
                drawing_path.as_deref(),
                drawing_rels_xml.as_deref(),
                &content_type_overrides,
            )?;
            if let (Some(path), Some(rels_xml)) =
                (drawing_path.as_deref(), drawing_rels_xml.as_deref())
            {
                for relationship in parse_relationship_records(rels_xml)? {
                    let resolved = resolve_relationship_target(path, &relationship.target);
                    if !resolved.starts_with("xl/media/") {
                        continue;
                    }
                    let Some(raw_data) = drawing_media.get(&relationship.target).cloned() else {
                        continue;
                    };
                    let extension = Path::new(&resolved)
                        .extension()
                        .and_then(|value| value.to_str())
                        .unwrap_or_default();
                    let content_type = if extension.eq_ignore_ascii_case("bin") {
                        content_type_overrides
                            .get(&resolved)
                            .map(String::as_str)
                            .or(binary_image_type)
                            .unwrap_or_else(|| picture_content_type(extension))
                    } else {
                        picture_content_type(extension)
                    };
                    worksheet
                        .preserved_drawing_parts
                        .push(PreservedPackagePart {
                            path: resolved,
                            content_type: content_type.to_string(),
                            data: PreservedPartData::Bytes(raw_data),
                        });
                }
            }
            load_pictures_for_worksheet(
                &mut worksheet,
                drawing_xml.as_deref(),
                drawing_rels_xml.as_deref(),
                |target| drawing_media.get(target).cloned(),
                |target| drawing_charts.get(target).cloned(),
            )?;
            worksheet
        };
        let mut worksheet = worksheet;
        worksheet.original_sheet_id = Some(sheet_id);
        worksheet.original_relationship_id = Some(rid.clone());
        worksheet.original_part_path = Some(sheet_path.clone());
        worksheet.original_relationship_type = Some(relationship.relationship_type.clone());
        worksheet.visibility = visibility;
        worksheets.push(worksheet);
    }

    if worksheets.is_empty() {
        return Ok(Workbook::new());
    }
    let mut workbook = Workbook {
        worksheets,
        default_style,
        date_system,
        display_culture: "InvariantCulture".to_string(),
        protection,
        defined_names: Vec::new(),
        properties: WorkbookProperties::default(),
        document_properties: DocumentProperties::default(),
        original_document_properties: DocumentProperties::default(),
        raw_core_properties_xml: None,
        raw_extended_properties_xml: None,
        web_extension_taskpanes_path: None,
        custom_ui_relationships: Vec::new(),
        raw_theme_xml,
        original_theme_relationship_id: workbook_relationships
            .iter()
            .find(|relationship| {
                relationship.relationship_type
                    == "http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme"
            })
            .map(|relationship| relationship.id.clone()),
        original_styles_relationship_id: workbook_relationships
            .iter()
            .find(|relationship| {
                relationship.relationship_type
                    == "http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles"
            })
            .map(|relationship| relationship.id.clone()),
        original_shared_strings_relationship_id: workbook_relationships
            .iter()
            .find(|relationship| {
                relationship.relationship_type
                    == "http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings"
            })
            .map(|relationship| relationship.id.clone()),
        raw_file_version_xml: workbook_xml_fragment(&workbook_xml, "fileVersion"),
        raw_file_sharing_xml: workbook_xml_fragment(&workbook_xml, "fileSharing"),
        web_publishing_xml: workbook_xml_fragment(&workbook_xml, "webPublishing"),
        smart_tag_properties_xml: workbook_xml_fragment(&workbook_xml, "smartTagPr"),
        ole_size_xml: workbook_xml_fragment(&workbook_xml, "oleSize"),
        file_recovery_xml: workbook_xml_fragment(&workbook_xml, "fileRecoveryPr"),
        raw_external_link_base_xml: None,
        raw_external_references_xml: workbook_xml_fragment(&workbook_xml, "externalReferences"),
        raw_pivot_caches_xml: None,
        custom_workbook_views_xml: None,
        global_builtin_names_xml: String::new(),
        raw_workbook_extensions_xml: None,
        preserved_workbook_relationships: Vec::new(),
        preserved_package_parts: Vec::new(),
        raw_styles_xml: styles_xml,
        original_styles: style_infos.iter().map(style_from_parsed_info).collect(),
        original_differential_styles: differential_styles.clone(),
        load_diagnostics: LoadDiagnostics::default(),
    };
    preserve_workbook_level_parts(
        &mut workbook,
        &mut zip,
        &workbook_relationships,
        &content_type_overrides,
    )?;
    preserve_pivot_parts(
        &mut workbook,
        &mut zip,
        &workbook_xml,
        &workbook_relationships,
        &content_types_xml,
    )?;
    apply_workbook_metadata_from_workbook_xml(&mut workbook, &workbook_xml)?;
    apply_defined_names_from_workbook_xml(&mut workbook, &workbook_xml)?;
    apply_page_setup_defined_names_from_workbook_xml(&mut workbook, &workbook_xml)?;
    load_document_properties(&mut workbook, &mut zip, &content_types_xml)?;
    Ok(workbook)
}

pub(crate) fn save_workbook(workbook: &Workbook, path: impl AsRef<Path>) -> Result<(), CellsError> {
    let file = File::create(path.as_ref()).map_err(|_| CellsError::Unsupported("xlsx save"))?;
    save_workbook_to_writer(workbook, file)
}

pub(crate) fn save_workbook_to_writer<W: Write + Seek>(
    workbook: &Workbook,
    writer: W,
) -> Result<(), CellsError> {
    let mut zip = ZipWriter::new(writer);
    let options = FileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let sheet_paths = worksheet_part_paths(workbook);
    let chart_paths = chart_part_paths(workbook);
    let comment_paths = comment_part_paths(workbook);
    let shared_strings = collect_shared_strings(workbook);
    let shared_string_index = shared_string_index_map(&shared_strings);
    let default_style = workbook_default_style(workbook);
    let custom_styles = collect_custom_styles(workbook);
    let differential_styles = collect_differential_styles(workbook);
    let minimum_differential_style_count =
        required_differential_style_count_for_auto_filters(workbook);
    let raw_styles_can_be_reused = workbook.raw_styles_xml.is_some();
    // Without a styles part Excel uses its local default font for automatic
    // row heights. Generating a Normal style would change those heights.
    // Dates (including formula caches) need the generated number format at s=1.
    let write_styles = raw_styles_can_be_reused
        || workbook
            .worksheets()
            .iter()
            .all(|ws| ws.original_part_path.is_none())
        || default_style != CellStyle::default()
        || !custom_styles.is_empty()
        || !differential_styles.is_empty()
        || minimum_differential_style_count > 0
        || workbook.worksheets().iter().any(|ws| {
            ws.cells
                .values()
                .chain(ws.formula_cached_values.values())
                .any(|value| matches!(value, CellValue::DateTime(_)))
        });
    let reused_style_index_map = if raw_styles_can_be_reused {
        Some(
            custom_styles
                .iter()
                .filter_map(|style| {
                    workbook
                        .original_styles
                        .iter()
                        .position(|candidate| candidate == style)
                        .map(|index| (style.clone(), index))
                })
                .collect::<HashMap<_, _>>(),
        )
    } else {
        None
    };
    let style_index_map = reused_style_index_map
        .clone()
        .unwrap_or_else(|| custom_style_index_map(&custom_styles));
    let differential_style_index_map = differential_style_index_map(&differential_styles);
    let reusable_original_styles = if reused_style_index_map.is_some() {
        workbook.original_styles.as_slice()
    } else {
        &[]
    };
    let mut styles_xml = workbook
        .raw_styles_xml
        .clone()
        .filter(|_| raw_styles_can_be_reused)
        .map(|xml| {
            sanitize_styles_xml_for_schema_compatibility(&xml, minimum_differential_style_count)
        })
        .unwrap_or_else(|| {
            styles_xml(
                &default_style,
                &custom_styles,
                &differential_styles,
                minimum_differential_style_count,
            )
        });
    if raw_styles_can_be_reused
        && differential_styles.len() > workbook.original_differential_styles.len()
    {
        append_differential_styles(
            &mut styles_xml,
            &default_style,
            &differential_styles[workbook.original_differential_styles.len()..],
        )?;
    }

    write_zip_entry(
        &mut zip,
        "[Content_Types].xml",
        &content_types_xml(
            workbook,
            &sheet_paths,
            &chart_paths,
            &comment_paths,
            write_styles,
        ),
        options,
    )?;
    write_zip_entry(&mut zip, "_rels/.rels", &root_rels_xml(workbook), options)?;
    write_zip_entry(
        &mut zip,
        "xl/workbook.xml",
        &workbook_xml(workbook)?,
        options,
    )?;
    write_zip_entry(
        &mut zip,
        "xl/_rels/workbook.xml.rels",
        &workbook_rels_xml(workbook, &sheet_paths, write_styles),
        options,
    )?;
    if let Some(theme_xml) = workbook.raw_theme_xml.as_deref() {
        write_zip_entry(&mut zip, "xl/theme/theme1.xml", theme_xml, options)?;
    }
    if write_styles {
        write_zip_entry(&mut zip, "xl/styles.xml", &styles_xml, options)?;
    }
    write_zip_entry(
        &mut zip,
        "xl/sharedStrings.xml",
        &shared_strings_xml(&shared_strings),
        options,
    )?;
    if workbook.should_write_core_properties() {
        let core_xml =
            if workbook.document_properties.core == workbook.original_document_properties.core {
                workbook.raw_core_properties_xml.clone().unwrap_or_else(|| {
                    build_core_properties_xml(workbook.document_properties.get_core())
                })
            } else {
                build_core_properties_xml(workbook.document_properties.get_core())
            };
        write_zip_entry(&mut zip, "docProps/core.xml", &core_xml, options)?;
    }
    if workbook.should_write_extended_properties() {
        let app_xml = if workbook.document_properties.extended
            == workbook.original_document_properties.extended
        {
            workbook
                .raw_extended_properties_xml
                .clone()
                .unwrap_or_else(|| {
                    build_extended_properties_xml(workbook.document_properties.get_extended())
                })
        } else {
            build_extended_properties_xml(workbook.document_properties.get_extended())
        };
        write_zip_entry(&mut zip, "docProps/app.xml", &app_xml, options)?;
    }
    let mut global_chart_number = 0usize;
    let mut user_shapes_drawing_counter = workbook.worksheets.len();
    let mut written_preserved_drawing_paths = BTreeSet::new();
    let mut assigned_table_ids = Vec::with_capacity(workbook.worksheets.len());
    let mut used_table_ids = BTreeSet::new();
    let mut next_table_id = 1usize;

    for worksheet in &workbook.worksheets {
        let mut table_ids = Vec::with_capacity(worksheet.tables.len());
        for table in &worksheet.tables {
            let table_id = if let Some(original_id) = table.original_table_id {
                if original_id > 0 && used_table_ids.insert(original_id) {
                    original_id
                } else {
                    while used_table_ids.contains(&next_table_id) {
                        next_table_id += 1;
                    }
                    let generated_id = next_table_id;
                    used_table_ids.insert(generated_id);
                    next_table_id += 1;
                    generated_id
                }
            } else {
                while used_table_ids.contains(&next_table_id) {
                    next_table_id += 1;
                }
                let generated_id = next_table_id;
                used_table_ids.insert(generated_id);
                next_table_id += 1;
                generated_id
            };
            table_ids.push(table_id);
        }
        assigned_table_ids.push(table_ids);
    }

    for (idx, sheet) in workbook.worksheets.iter().enumerate() {
        let sheet_path = &sheet_paths[idx];
        let charts = if let Some(chartsheet_data) = sheet.chartsheet_data.as_ref() {
            &chartsheet_data.charts
        } else {
            &sheet.charts
        };
        let mut chart_outputs: Vec<(String, usize)> = Vec::new();
        for path in &chart_paths[idx] {
            global_chart_number += 1;
            chart_outputs.push((path.clone(), global_chart_number));
        }
        let chart_target_paths = chart_outputs
            .iter()
            .map(|entry| entry.0.clone())
            .collect::<Vec<_>>();
        if let Some(chartsheet_data) = sheet.chartsheet_data.as_ref() {
            write_zip_entry(&mut zip, sheet_path, &chartsheet_data.raw_xml, options)?;
            let drawing_path = chartsheet_data.drawing_part_path.clone();
            write_zip_entry(
                &mut zip,
                &worksheet_relationships_path(sheet_path),
                &chartsheet_relationships_xml(sheet_path, chartsheet_data, &drawing_path),
                options,
            )?;
            write_zip_entry(
                &mut zip,
                &drawing_path,
                &chartsheet_data.drawing_xml,
                options,
            )?;
            write_zip_entry(
                &mut zip,
                &drawing_relationships_path(&drawing_path),
                &chartsheet_drawing_relationships_xml(
                    chartsheet_data,
                    &drawing_path,
                    &chart_target_paths,
                ),
                options,
            )?;
        } else {
            let drawing_path = worksheet_drawing_part_path(sheet, idx + 1);
            write_zip_entry(
                &mut zip,
                sheet_path,
                &sheet.to_worksheet_xml_fragment_with_index(
                    &shared_string_index,
                    workbook.date_system,
                    &style_index_map,
                    &differential_style_index_map,
                    reusable_original_styles,
                ),
                options,
            )?;
            if let Some(rels_xml) =
                worksheet_relationships_xml(sheet, idx + 1, sheet_path, &comment_paths[idx])
            {
                let rels_path = worksheet_relationships_path(sheet_path);
                write_zip_entry(&mut zip, &rels_path, &rels_xml, options)?;
            }
            if let Some(drawing_xml) = worksheet_drawing_part_xml(sheet) {
                write_zip_entry(&mut zip, &drawing_path, &drawing_xml, options)?;
            }
            if let Some(drawing_rels_xml) =
                worksheet_drawing_relationships_xml(sheet, idx + 1, &chart_target_paths)?
            {
                write_zip_entry(
                    &mut zip,
                    &drawing_relationships_path(&drawing_path),
                    &drawing_rels_xml,
                    options,
                )?;
            }
        }
        for (chart_index, chart) in charts.iter().enumerate() {
            let (chart_path, chart_number) =
                chart_outputs.get(chart_index).cloned().unwrap_or_else(|| {
                    let chart_number = chart_index + 1;
                    let chart_path = if chart.relationship_type
                        == "http://schemas.microsoft.com/office/2014/relationships/chartEx"
                    {
                        chart_ex_part_path(chart_number)
                    } else {
                        chart_part_path(chart_number)
                    };
                    (chart_path, chart_number)
                });
            let chart_xml = sanitized_chart_xml_for_save(chart);
            write_zip_entry(&mut zip, &chart_path, &chart_xml, options)?;
            if !chart.related_parts.is_empty() {
                let (chart_rels_xml, resolved_parts) = build_chart_related_parts_outputs(
                    chart,
                    &chart_path,
                    chart_number,
                    &mut user_shapes_drawing_counter,
                );
                write_zip_entry(
                    &mut zip,
                    &chart_relationships_path(&chart_path),
                    &chart_rels_xml,
                    options,
                )?;
                for (path, raw_data) in resolved_parts {
                    // Multiple chart relationships can refer to the same image.
                    if !written_preserved_drawing_paths.insert(path.clone()) {
                        continue;
                    }
                    zip.start_file(&path, options)
                        .map_err(|_| CellsError::Unsupported("xlsx save"))?;
                    zip.write_all(&raw_data)
                        .map_err(|_| CellsError::Unsupported("xlsx save"))?;
                }
            } else if let Some(chart_rels_xml) = &chart.relationships_xml {
                write_zip_entry(
                    &mut zip,
                    &chart_relationships_path(&chart_path),
                    chart_rels_xml,
                    options,
                )?;
            }
        }
        if sheet.chartsheet_data.is_none() {
            for (table_index, table) in sheet.tables.iter().enumerate() {
                let path = table_part_path(idx + 1, table_index);
                write_zip_entry(
                    &mut zip,
                    &path,
                    &worksheet_table_xml(table, assigned_table_ids[idx][table_index]),
                    options,
                )?;
                if let Some(rel) = &table.query_relationship {
                    let rels = format!(
                        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="{}" Type="{}" Target="{}"/></Relationships>"#,
                        xml_escape(&rel.id),
                        xml_escape(&rel.relationship_type),
                        xml_escape(&rel.target)
                    );
                    write_zip_entry(
                        &mut zip,
                        &worksheet_relationships_path(&path),
                        &rels,
                        options,
                    )?;
                }
            }
            if sheet.original_drawing_xml.is_none() {
                for (picture_index, picture) in sheet.pictures.iter().enumerate() {
                    let media_path = media_part_path(idx + 1, picture_index, &picture.extension);
                    zip.start_file(&media_path, options)
                        .map_err(|_| CellsError::Unsupported("xlsx save"))?;
                    zip.write_all(&picture.data)
                        .map_err(|_| CellsError::Unsupported("xlsx save"))?;
                }
            }
            for part in sheet
                .preserved_drawing_parts
                .iter()
                .chain(&sheet.control_parts)
                .chain(xlsx_workbook_comments::comment_related_parts(sheet))
            {
                if !written_preserved_drawing_paths.insert(part.path.clone()) {
                    continue;
                }
                write_preserved_part(&mut zip, part, options)?;
            }
            if let Some(comments_xml) = worksheet_comments_xml(sheet) {
                write_zip_entry(
                    &mut zip,
                    &comment_paths[idx].comments,
                    &comments_xml,
                    options,
                )?;
            }
            if let Some(vml_xml) = worksheet_vml_drawing_xml(sheet) {
                write_zip_entry(&mut zip, &comment_paths[idx].vml_drawing, &vml_xml, options)?;
            }
            if let Some(printer_settings_part) =
                sheet.page_setup.model.printer_settings_part.as_ref()
            {
                write_preserved_part(&mut zip, printer_settings_part, options)?;
            }
        }
    }

    for part in &workbook.preserved_package_parts {
        // A theme and a sheet drawing can reference the same image.
        if !written_preserved_drawing_paths.insert(part.path.clone()) {
            continue;
        }
        write_preserved_part(&mut zip, part, options)?;
    }

    zip.finish()
        .map_err(|_| CellsError::Unsupported("xlsx save"))?;
    Ok(())
}

fn write_preserved_part(
    zip: &mut ZipWriter<impl Write + Seek>,
    part: &PreservedPackagePart,
    options: FileOptions,
) -> Result<(), CellsError> {
    match &part.data {
        PreservedPartData::Bytes(bytes) => {
            zip.start_file(&part.path, options)
                .map_err(|_| CellsError::Unsupported("xlsx save"))?;
            zip.write_all(bytes)
                .map_err(|_| CellsError::Unsupported("xlsx save"))
        }
        PreservedPartData::Archived(bytes) => {
            let mut archive = ZipArchive::new(std::io::Cursor::new(bytes))
                .map_err(|_| CellsError::Unsupported("preserved ZIP entry"))?;
            let entry = archive
                .by_name(&part.path)
                .map_err(|_| CellsError::Unsupported("preserved ZIP entry"))?;
            zip.raw_copy_file(entry)
                .map_err(|_| CellsError::Unsupported("xlsx save"))
        }
    }
}

fn build_chart_related_parts_outputs(
    chart: &ChartData,
    chart_path: &str,
    chart_number: usize,
    user_shapes_drawing_counter: &mut usize,
) -> (String, Vec<(String, Vec<u8>)>) {
    let mut rels_body = String::new();
    let mut outputs = Vec::new();
    for part in &chart.related_parts {
        let rel_target = if part.target.contains('/') || part.target.contains('\\') {
            if part.relationship_type
                == "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chartUserShapes"
            {
                let path = resolved_chart_related_part_path(
                    part,
                    chart_number,
                    user_shapes_drawing_counter,
                );
                let target = relationship_target_from(chart_path, &path);
                outputs.push((path, part.raw_data.clone()));
                target
            } else {
                outputs.push((part.resolved_path.clone(), part.raw_data.clone()));
                part.target.replace('\\', "/")
            }
        } else {
            let renumbered_target = renumber_chart_companion_target(&part.target, chart_number);
            let path = resolve_chart_companion_path(&renumbered_target);
            outputs.push((path, part.raw_data.clone()));
            renumbered_target
        };
        rels_body.push_str(&format!(
            r#"<Relationship Id="{}" Type="{}" Target="{}"/>"#,
            part.relationship_id, part.relationship_type, rel_target
        ));
    }
    (
        format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels_body}</Relationships>"#
        ),
        outputs,
    )
}

fn sanitized_chart_xml_for_save(chart: &ChartData) -> String {
    if chart.relationship_type == "http://schemas.microsoft.com/office/2014/relationships/chartEx"
        && chart.raw_xml.contains(r#"layoutId="regionMap""#)
    {
        sanitize_region_map_chart_ex_xml(&chart.raw_xml)
    } else if chart.relationship_type
        != "http://schemas.microsoft.com/office/2014/relationships/chartEx"
    {
        sanitize_chart_xml_for_schema_compatibility(&chart.raw_xml)
    } else {
        chart.raw_xml.clone()
    }
}

fn sanitize_region_map_chart_ex_xml(raw_xml: &str) -> String {
    const CX: &str = "http://schemas.microsoft.com/office/drawing/2014/chartex";
    let Ok(doc) = roxmltree::Document::parse(raw_xml) else {
        return raw_xml.to_string();
    };
    let mut remove = Vec::new();
    for series in doc
        .descendants()
        .filter(|n| n.has_tag_name((CX, "series")) && n.attribute("layoutId") == Some("regionMap"))
    {
        // Excel can store a complete color scale with nested position elements.
        // Only strip incomplete scales, keeping the colors and positions together.
        if series.children().any(|n| {
            n.has_tag_name((CX, "valueColorPositions")) && n.children().any(|c| c.is_element())
        }) {
            continue;
        }
        for node in series.children().filter(|n| {
            n.has_tag_name((CX, "valueColors")) || n.has_tag_name((CX, "valueColorPositions"))
        }) {
            remove.push(node.range());
        }
    }
    let mut sanitized = raw_xml.to_string();
    for range in remove.into_iter().rev() {
        sanitized.replace_range(range, "");
    }
    sanitized
}

fn sanitize_chart_xml_for_schema_compatibility(raw_xml: &str) -> String {
    let mut sanitized = raw_xml.to_string();
    if sanitized.contains("<c:surfaceChart") || sanitized.contains("<c:surface3DChart") {
        remove_xml_element(&mut sanitized, r#"<c:varyColors"#, "/>");
    }
    remove_chart_extension_by_uri(&mut sanitized, "{56B9EC1D-385E-4148-901F-78D8002777C0}");
    remove_chart_extension_by_uri(&mut sanitized, "{CE6537A1-D6FC-4f65-9D91-7224C49458BB}");
    remove_xml_element(&mut sanitized, r#"<c:showDLblsOverMax"#, "/>");
    remove_empty_chart_ext_lists(&mut sanitized);
    sanitized
}

fn sanitize_styles_xml_for_schema_compatibility(
    raw_xml: &str,
    minimum_differential_style_count: usize,
) -> String {
    let mut sanitized = raw_xml.to_string();
    if !sanitized.contains("<cellStyleXfs") {
        let insertion = r#"<cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs>"#;
        if let Some(cell_xfs_start) = sanitized.find("<cellXfs") {
            sanitized.insert_str(cell_xfs_start, insertion);
        }
    }
    // A table-only stylesheet has no base XF for a generated Normal style.
    if sanitized.contains("<cellStyleXfs") && !sanitized.contains("<cellStyles") {
        let insertion = r#"<cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles>"#;
        let following = ["dxfs", "tableStyles", "colors", "extLst"];
        if let Some(position) = style_section_position(&sanitized, &following) {
            sanitized.insert_str(position, insertion);
        }
    }
    ensure_minimum_dxfs_count(&mut sanitized, minimum_differential_style_count);
    sanitized
}

// Only direct children participate in CT_Stylesheet order. Nested extLst
// elements may occur much earlier, including inside individual styles.
fn style_section_position(xml: &str, following: &[&str]) -> Option<usize> {
    let doc = roxmltree::Document::parse(xml).ok()?;
    let root = doc.root_element();
    root.children()
        .find(|n| n.is_element() && following.contains(&n.tag_name().name()))
        .map(|n| n.range().start)
        .or_else(|| xml[..root.range().end].rfind("</"))
}

fn append_differential_styles(
    xml: &mut String,
    default_style: &CellStyle,
    added: &[CellStyle],
) -> Result<(), CellsError> {
    let generated = styles_xml(default_style, &[], added, 0);
    let generated_doc = roxmltree::Document::parse(&generated)
        .map_err(|_| CellsError::Unsupported("differential styles"))?;
    let doc = roxmltree::Document::parse(xml)
        .map_err(|_| CellsError::Unsupported("differential styles"))?;
    let dxfs = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name("dxfs"));
    let mut entries = String::new();
    let mut count = 0;
    if let Some(node) = dxfs {
        for child in node.children().filter(roxmltree::Node::is_element) {
            entries.push_str(&xml[child.range()]);
            count += 1;
        }
    }
    for node in generated_doc
        .descendants()
        .filter(|n| n.has_tag_name("dxf"))
    {
        entries.push_str(&generated[node.range()]);
        count += 1;
    }
    let replacement = format!(
        r#"<dxfs xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="{count}">{entries}</dxfs>"#
    );
    let range = if let Some(node) = dxfs {
        node.range()
    } else {
        let position = doc
            .root_element()
            .children()
            .find(|n| {
                n.has_tag_name("tableStyles")
                    || n.has_tag_name("colors")
                    || n.has_tag_name("extLst")
            })
            .map(|n| n.range().start)
            .or_else(|| xml.rfind("</"))
            .ok_or(CellsError::Unsupported("differential styles"))?;
        position..position
    };
    xml.replace_range(range, &replacement);
    Ok(())
}

fn ensure_minimum_dxfs_count(styles_xml: &mut String, minimum_differential_style_count: usize) {
    if minimum_differential_style_count == 0 {
        return;
    }

    let Some(dxfs_start) = styles_xml.find("<dxfs") else {
        let dxfs_xml = format!(
            r#"<dxfs count="{minimum_differential_style_count}">{}</dxfs>"#,
            "<dxf/>".repeat(minimum_differential_style_count)
        );
        let following = ["tableStyles", "colors", "extLst"];
        if let Some(position) = style_section_position(styles_xml, &following) {
            styles_xml.insert_str(position, &dxfs_xml);
        }
        return;
    };

    let Some(dxfs_open_end_relative) = styles_xml[dxfs_start..].find('>') else {
        return;
    };
    let dxfs_open_end = dxfs_start + dxfs_open_end_relative + 1;
    let Some(dxfs_end_relative) = styles_xml[dxfs_open_end..].find("</dxfs>") else {
        return;
    };
    let dxfs_end = dxfs_open_end + dxfs_end_relative;
    let current_count = styles_xml[dxfs_start..dxfs_open_end]
        .split("count=\"")
        .nth(1)
        .and_then(|tail| tail.split('"').next())
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0);
    let current_entries = styles_xml[dxfs_open_end..dxfs_end].matches("<dxf").count();
    let target_count = minimum_differential_style_count
        .max(current_count)
        .max(current_entries);

    if current_entries < target_count {
        styles_xml.insert_str(dxfs_end, &"<dxf/>".repeat(target_count - current_entries));
    }
    if current_count != target_count {
        let dxfs_open_tag = &styles_xml[dxfs_start..dxfs_open_end];
        let updated_dxfs_open_tag = if dxfs_open_tag.contains("count=\"") {
            let prefix = dxfs_open_tag
                .split("count=\"")
                .next()
                .unwrap_or(dxfs_open_tag);
            let suffix = dxfs_open_tag
                .split("count=\"")
                .nth(1)
                .and_then(|tail| tail.split_once('"'))
                .map(|(_, rest)| rest)
                .unwrap_or(">");
            format!(r#"{prefix}count="{target_count}"{suffix}"#)
        } else {
            dxfs_open_tag.replacen('>', &format!(r#" count="{target_count}">"#), 1)
        };
        styles_xml.replace_range(dxfs_start..dxfs_open_end, &updated_dxfs_open_tag);
    }
}

fn remove_xml_element(xml: &mut String, start_marker: &str, end_marker: &str) {
    while let Some(start) = xml.find(start_marker) {
        let Some(relative_end) = xml[start..].find(end_marker) else {
            break;
        };
        let end = start + relative_end + end_marker.len();
        xml.replace_range(start..end, "");
    }
}

fn remove_chart_extension_by_uri(xml: &mut String, uri: &str) {
    let marker = format!(r#"<c:ext uri="{uri}""#);
    while let Some(start) = xml.find(&marker) {
        let Some(relative_tag_end) = xml[start..].find('>') else {
            break;
        };
        let tag_end = start + relative_tag_end + 1;
        let opening_tag = &xml[start..tag_end];
        if opening_tag.ends_with("/>") {
            xml.replace_range(start..tag_end, "");
            continue;
        }

        let Some(relative_close_start) = xml[tag_end..].find("</c:ext>") else {
            break;
        };
        let close_start = tag_end + relative_close_start;
        let close_end = close_start + "</c:ext>".len();
        xml.replace_range(start..close_end, "");
    }
}

fn remove_empty_chart_ext_lists(xml: &mut String) {
    let mut search_from = 0usize;
    loop {
        let Some(relative_start) = xml[search_from..].find("<c:extLst>") else {
            break;
        };
        let start = search_from + relative_start;
        let Some(relative_end) = xml[start..].find("</c:extLst>") else {
            break;
        };
        let end = start + relative_end + "</c:extLst>".len();
        let block = &xml[start..end];
        if block.contains("<c:ext") {
            search_from = end;
            continue;
        }
        xml.replace_range(start..end, "");
        search_from = start;
    }
}

fn load_chartsheet_xml(
    zip: &mut ZipArchive<impl Read + Seek>,
    sheet_name: &str,
    sheet_path: &str,
    content_type_overrides: &BTreeMap<String, String>,
    default_style: Rc<RefCell<CellStyle>>,
) -> Result<Worksheet, CellsError> {
    let chartsheet_xml = read_zip_entry_to_string(zip, sheet_path)?;
    let chartsheet_rels_path = worksheet_relationships_path(sheet_path);
    let chartsheet_rels_xml = read_zip_entry_to_string(zip, &chartsheet_rels_path)?;
    let relationships = parse_relationship_records(&chartsheet_rels_xml)?;
    let drawing_relationship = relationships
        .iter()
        .find(|relationship| {
            relationship.relationship_type
                == "http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing"
        })
        .ok_or(CellsError::Unsupported("xlsx load"))?;
    let drawing_path = resolve_relationship_target(sheet_path, &drawing_relationship.target);
    let drawing_xml = read_zip_entry_to_string(zip, &drawing_path)?;
    let drawing_rels_path = drawing_relationships_path(&drawing_path);
    let drawing_rels_xml = read_zip_entry_to_string(zip, &drawing_rels_path).ok();
    let (_, drawing_charts) = load_drawing_assets(
        zip,
        Some(drawing_path.as_str()),
        drawing_rels_xml.as_deref(),
        content_type_overrides,
    )?;
    let drawing_rels = drawing_rels_xml
        .as_deref()
        .map(parse_relationship_records)
        .transpose()?
        .unwrap_or_default();

    let mut charts = Vec::new();
    for relationship in drawing_rels {
        if !matches!(
            relationship.relationship_type.as_str(),
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart"
                | "http://schemas.microsoft.com/office/2014/relationships/chartEx"
        ) {
            continue;
        }
        let Some(package) = drawing_charts.get(&relationship.target) else {
            continue;
        };
        charts.push(ChartData {
            chart_type: detect_chart_type(&package.raw_xml),
            data_range: extract_chart_data_range(&package.raw_xml),
            upper_left_row: 0,
            upper_left_column: 0,
            lower_right_row: 0,
            lower_right_column: 0,
            name: "Chart".to_string(),
            raw_xml: package.raw_xml.clone(),
            relationship_type: relationship.relationship_type.clone(),
            drawing_relationship_id: relationship.id.clone(),
            target_path: package.target_path.clone(),
            content_type: package.content_type.clone(),
            drawing_anchor_xml: None,
            relationships_xml: package.relationships_xml.clone(),
            related_parts: package.related_parts.clone(),
        });
    }

    let mut worksheet = Worksheet::new_named(sheet_name, default_style);
    worksheet.chartsheet_data = Some(ChartsheetData {
        raw_xml: chartsheet_xml,
        drawing_relationship_id: drawing_relationship.id.clone(),
        auxiliary_relationships: relationships
            .into_iter()
            .filter(|rel| {
                !rel.external
                    && (rel.relationship_type.ends_with("/printerSettings")
                        || rel.relationship_type == vml_drawing_relationship_type())
            })
            .collect(),
        drawing_part_path: drawing_path,
        drawing_xml,
        charts,
    });
    Ok(worksheet)
}

fn repair_chart_user_shapes(data: &mut Vec<u8>) {
    let Ok(xml) = std::str::from_utf8(data) else {
        return;
    };
    // Some exporters append an unbound worksheet-only element to chart anchors.
    // Keep well-formed drawings and any non-empty client data untouched.
    if !xml.contains("<xdr:clientData") || roxmltree::Document::parse(xml).is_ok() {
        return;
    }
    let repaired = xml
        .replace("<xdr:clientData></xdr:clientData>", "")
        .replace("<xdr:clientData/>", "")
        .replace("<xdr:clientData />", "");
    if roxmltree::Document::parse(&repaired)
        .is_ok_and(|doc| doc.root_element().has_tag_name("userShapes"))
    {
        *data = repaired.into_bytes();
    }
}

fn load_drawing_assets(
    zip: &mut ZipArchive<impl Read + Seek>,
    drawing_path: Option<&str>,
    drawing_rels_xml: Option<&str>,
    content_type_overrides: &BTreeMap<String, String>,
) -> Result<
    (
        BTreeMap<String, Vec<u8>>,
        BTreeMap<String, LoadedChartPackage>,
    ),
    CellsError,
> {
    let mut drawing_media = BTreeMap::new();
    let mut drawing_charts = BTreeMap::new();
    if let (Some(drawing_path), Some(drawing_rels_xml)) = (drawing_path, drawing_rels_xml) {
        let drawing_rels = parse_relationship_records(drawing_rels_xml)?;
        for relationship in drawing_rels {
            let resolved = resolve_relationship_target(drawing_path, &relationship.target);
            if resolved.starts_with("xl/media/") {
                let mut bytes = Vec::new();
                if let Ok(mut entry) = zip.by_name(&resolved) {
                    entry
                        .read_to_end(&mut bytes)
                        .map_err(|_| CellsError::Unsupported("xlsx load"))?;
                    drawing_media.insert(relationship.target.clone(), bytes);
                }
            } else if !relationship.external
                && matches!(
                    relationship.relationship_type.as_str(),
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart"
                        | "http://schemas.microsoft.com/office/2014/relationships/chartEx"
                )
            {
                if let Ok(chart_xml) = read_zip_entry_to_string(zip, &resolved) {
                    let chart_rels_path = chart_relationships_path(&resolved);
                    let chart_rels_xml = read_zip_entry_to_string(zip, &chart_rels_path)
                        .ok()
                        .filter(|xml| !xml.trim().is_empty());
                    let mut related_parts = Vec::new();
                    if let Some(rels_xml) = chart_rels_xml.as_deref() {
                        for part_rel in parse_relationship_records(rels_xml)? {
                            let related_resolved =
                                resolve_relationship_target(&resolved, &part_rel.target);
                            let mut raw_data = Vec::new();
                            if let Ok(mut entry) = zip.by_name(&related_resolved) {
                                entry
                                    .read_to_end(&mut raw_data)
                                    .map_err(|_| CellsError::Unsupported("xlsx load"))?;
                            }
                            if !raw_data.is_empty() {
                                if part_rel.relationship_type.ends_with("/chartUserShapes") {
                                    repair_chart_user_shapes(&mut raw_data);
                                }
                                let content_type = content_type_overrides
                                    .get(&related_resolved)
                                    .cloned()
                                    .filter(|value| !value.is_empty())
                                    .unwrap_or_else(|| {
                                        if part_rel.relationship_type
                                            == "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image"
                                        {
                                            Path::new(&related_resolved)
                                                .extension()
                                                .and_then(|value| value.to_str())
                                                .map(picture_content_type)
                                                .unwrap_or_default()
                                                .to_string()
                                        } else {
                                            String::new()
                                        }
                                    });
                                related_parts.push(ChartRelatedPart {
                                    relationship_id: part_rel.id,
                                    relationship_type: part_rel.relationship_type,
                                    target: part_rel.target,
                                    resolved_path: related_resolved,
                                    content_type,
                                    raw_data,
                                });
                            }
                        }
                    }
                    drawing_charts.insert(
                        relationship.target.clone(),
                        LoadedChartPackage {
                            raw_xml: chart_xml,
                            target_path: resolved.clone(),
                            content_type: content_type_overrides
                                .get(&resolved)
                                .cloned()
                                .unwrap_or_else(|| chart_content_type().to_string()),
                            preserve_raw_anchor: true,
                            relationships_xml: chart_rels_xml,
                            related_parts,
                        },
                    );
                }
            }
        }
    }
    Ok((drawing_media, drawing_charts))
}

fn chartsheet_relationships_xml(
    chartsheet_path: &str,
    chartsheet_data: &ChartsheetData,
    drawing_path: &str,
) -> String {
    let mut xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing" Target="{}"/>"#,
        xml_escape(&chartsheet_data.drawing_relationship_id),
        xml_escape(&relationship_target_from(chartsheet_path, drawing_path))
    );
    for rel in &chartsheet_data.auxiliary_relationships {
        xml.push_str(&format!(
            r#"<Relationship Id="{}" Type="{}" Target="{}"/>"#,
            xml_escape(&rel.id),
            xml_escape(&rel.relationship_type),
            xml_escape(&rel.target)
        ));
    }
    xml.push_str("</Relationships>");
    xml
}

fn chartsheet_drawing_relationships_xml(
    chartsheet_data: &ChartsheetData,
    drawing_path: &str,
    chart_target_paths: &[String],
) -> String {
    let mut body = String::new();
    for (index, chart) in chartsheet_data.charts.iter().enumerate() {
        let target_path = chart_target_paths
            .get(index)
            .cloned()
            .unwrap_or_else(|| chart_part_path(index + 1));
        body.push_str(&format!(
            r#"<Relationship Id="{}" Type="{}" Target="{}"/>"#,
            chart.drawing_relationship_id,
            if chart.relationship_type.is_empty() {
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart"
            } else {
                &chart.relationship_type
            },
            relationship_target_from(drawing_path, &target_path)
        ));
    }
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{body}</Relationships>"#
    )
}

fn preserve_workbook_level_parts(
    workbook: &mut Workbook,
    zip: &mut ZipArchive<impl Read + Seek>,
    workbook_relationships: &[RelationshipRecord],
    content_type_overrides: &BTreeMap<String, String>,
) -> Result<(), CellsError> {
    for relationship in workbook_relationships {
        match relationship.relationship_type.as_str() {
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/externalLink" => {
                let part_path =
                    resolve_relationship_target("xl/workbook.xml", &relationship.target);
                let raw_data = read_zip_entry_to_bytes(zip, &part_path)?;
                workbook
                    .preserved_workbook_relationships
                    .push(relationship.clone());
                workbook.preserved_package_parts.push(PreservedPackagePart {
                    path: part_path.clone(),
                    content_type: content_type_overrides
                        .get(&part_path)
                        .cloned()
                        .unwrap_or_default(),
                    data: PreservedPartData::Bytes(raw_data),
                });
                let rels_path = worksheet_relationships_path(&part_path);
                if let Ok(raw_rels) = read_zip_entry_to_bytes(zip, &rels_path) {
                    workbook.preserved_package_parts.push(PreservedPackagePart {
                        path: rels_path,
                        content_type: String::new(),
                        data: PreservedPartData::Bytes(raw_rels),
                    });
                }
            }
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/calcChain" => {
                let part_path =
                    resolve_relationship_target("xl/workbook.xml", &relationship.target);
                // The calculation chain is optional; Excel rebuilds it from the
                // formulas. Some workbooks retain a relationship after deleting it.
                if !zip.file_names().any(|name| name == part_path) {
                    continue;
                }
                let raw_data = read_zip_entry_to_bytes(zip, &part_path)?;
                workbook
                    .preserved_workbook_relationships
                    .push(relationship.clone());
                workbook.preserved_package_parts.push(PreservedPackagePart {
                    path: part_path.clone(),
                    content_type: content_type_overrides
                        .get(&part_path)
                        .cloned()
                        .unwrap_or_default(),
                    data: PreservedPartData::Bytes(raw_data),
                });
            }
            _ => {}
        }
    }
    Ok(())
}

const PIVOT_TABLE_REL_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotTable";
const PIVOT_CACHE_REL_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotCacheDefinition";

fn preserve_pivot_parts<R: Read + Seek>(
    workbook: &mut Workbook,
    zip: &mut ZipArchive<R>,
    workbook_xml: &str,
    relationships: &[RelationshipRecord],
    content_types_xml: &str,
) -> Result<(), CellsError> {
    let doc = roxmltree::Document::parse(workbook_xml)
        .map_err(|_| CellsError::Unsupported("workbook pivot caches"))?;
    if let Some(views) = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name("customWorkbookViews"))
    {
        workbook.custom_workbook_views_xml = Some(namespaced_xml_fragment(workbook_xml, views)?);
    }
    if let Some(node) = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name("pivotCaches"))
    {
        workbook.raw_pivot_caches_xml = Some(namespaced_xml_fragment(workbook_xml, node)?);
    }
    let extensions = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name("extLst"));
    let mut extension_relationship_ids = BTreeSet::new();
    if let Some(node) = extensions {
        workbook.raw_workbook_extensions_xml = Some(namespaced_xml_fragment(workbook_xml, node)?);
        for attribute in node.descendants().flat_map(|n| n.attributes()) {
            if attribute.namespace()
                == Some("http://schemas.openxmlformats.org/officeDocument/2006/relationships")
            {
                extension_relationship_ids.insert(attribute.value());
            }
        }
    }
    let mut pending = Vec::new();
    if workbook.raw_theme_xml.is_some() {
        // The theme XML is written separately. Follow its image relationships
        // even when no drawing on a worksheet uses the same image.
        pending.push(drawing_relationships_path("xl/theme/theme1.xml"));
    }
    for relationship in relationships {
        // Data-model caches refer to connections by numeric ID, not by a package
        // relationship. The model and its custom XML metadata are workbook parts.
        if matches!(
            relationship.relationship_type.as_str(),
            PIVOT_CACHE_REL_TYPE
                | PIVOT_TABLE_REL_TYPE
                | "http://schemas.openxmlformats.org/officeDocument/2006/relationships/connections"
                | "http://schemas.openxmlformats.org/officeDocument/2006/relationships/powerPivotData"
                | "http://schemas.microsoft.com/office/2007/relationships/customDataProps"
                | "http://schemas.openxmlformats.org/officeDocument/2006/relationships/customXml"
                | "http://schemas.openxmlformats.org/officeDocument/2006/relationships/sheetMetadata"
                | "http://schemas.openxmlformats.org/officeDocument/2006/relationships/volatileDependencies"
                | "http://schemas.openxmlformats.org/officeDocument/2006/relationships/xmlMaps"
                | "http://schemas.openxmlformats.org/officeDocument/2006/relationships/revisionHeaders"
                | "http://schemas.openxmlformats.org/officeDocument/2006/relationships/usernames"
                | "http://schemas.microsoft.com/office/2017/10/relationships/person"
                // Cells reference these parts indirectly via metadata or formulas.
                | "http://schemas.microsoft.com/office/2017/06/relationships/rdArray"
                | "http://schemas.microsoft.com/office/2017/06/relationships/rdRichValue"
                | "http://schemas.microsoft.com/office/2017/06/relationships/rdRichValueTypes"
                | "http://schemas.microsoft.com/office/2017/06/relationships/rdRichValueStructure"
                | "http://schemas.microsoft.com/office/2017/06/relationships/rdSupportingPropertyBag"
                | "http://schemas.microsoft.com/office/2017/06/relationships/rdSupportingPropertyBagStructure"
                | "http://schemas.microsoft.com/office/2017/06/relationships/richStyles"
                | "http://schemas.microsoft.com/office/2020/07/relationships/rdRichValueWebImage"
                | "http://schemas.microsoft.com/office/2022/10/relationships/richValueRel"
                // Checkbox cell styles reference the property bag by index.
                | "http://schemas.microsoft.com/office/2022/11/relationships/FeaturePropertyBag"
                | "http://schemas.microsoft.com/office/2023/09/relationships/Python"
                | "http://www.wps.cn/officeDocument/2020/cellImage"
        ) || extension_relationship_ids.contains(relationship.id.as_str())
        {
            pending.push(resolve_relationship_target(
                "xl/workbook.xml",
                &relationship.target,
            ));
            if !workbook
                .preserved_workbook_relationships
                .iter()
                .any(|saved| saved.id == relationship.id)
            {
                workbook
                    .preserved_workbook_relationships
                    .push(relationship.clone());
            }
        }
    }
    for worksheet in &workbook.worksheets {
        // Chart user shapes can themselves contain charts and images. The chart
        // writer owns the drawing, so follow only its outgoing relationships.
        let charts = worksheet
            .chartsheet_data
            .as_ref()
            .map_or(&worksheet.charts, |sheet| &sheet.charts);
        for part in charts.iter().flat_map(|chart| &chart.related_parts) {
            if part.relationship_type.ends_with("/chartUserShapes") {
                pending.push(drawing_relationships_path(&part.resolved_path));
            }
        }
        for table in &worksheet.tables {
            if let Some(rel) = &table.query_relationship {
                pending.push(resolve_relationship_target(
                    "xl/tables/table.xml",
                    &rel.target,
                ));
            }
        }
        if let (Some(path), Some(rels)) = (
            worksheet.original_drawing_part_path.as_deref(),
            worksheet.original_drawing_relationships_xml.as_deref(),
        ) {
            const WEB_EXTENSION: &str =
                "http://schemas.microsoft.com/office/2011/relationships/webextension";
            for rel in parse_relationship_records(rels)? {
                if rel.external {
                    continue;
                }
                let target = resolve_relationship_target(path, &rel.target);
                if target.starts_with("xl/diagrams/")
                    || target.starts_with("xl/ink/")
                    || rel.relationship_type == WEB_EXTENSION
                {
                    pending.push(target);
                }
            }
        }
        if let Some(path) = worksheet.original_part_path.as_deref() {
            if let Some(chart) = &worksheet.chartsheet_data {
                for rel in &chart.auxiliary_relationships {
                    pending.push(resolve_relationship_target(path, &rel.target));
                }
            }
            for relationship in &worksheet.pivot_table_relationships {
                pending.push(resolve_relationship_target(path, &relationship.target));
            }
        }
    }
    // Tables can share caches. Keep the complete relationship graph once,
    // including cache records, without following external data sources.
    preserve_related_package_parts(
        zip,
        &mut workbook.preserved_package_parts,
        pending,
        content_types_xml,
    )
}

fn load_worksheet_controls<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    worksheet: &mut Worksheet,
    sheet_path: &str,
    sheet_xml: &str,
    rels_xml: Option<&str>,
    content_types_xml: &str,
) -> Result<(), CellsError> {
    let doc = roxmltree::Document::parse(sheet_xml)
        .map_err(|_| CellsError::Unsupported("worksheet controls"))?;
    // A worksheet background precedes OLE objects and controls. Keep the
    // outer compatibility wrapper and follow references to their media.
    let objects = doc
        .root_element()
        .children()
        .filter(|node| {
            let is_object = |n: roxmltree::Node<'_, '_>| {
                n.has_tag_name("controls") || n.has_tag_name("oleObjects")
            };
            node.has_tag_name("picture")
                || is_object(*node)
                || (node.has_tag_name("AlternateContent") && node.descendants().any(is_object))
        })
        .collect::<Vec<_>>();
    for &node in &objects {
        worksheet
            .raw_objects_xml
            .push_str(&namespaced_xml_fragment(sheet_xml, node)?);
    }

    // Consolidation dataRef entries may reference another workbook by r:id.
    let consolidation = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name("dataConsolidate"));
    if let Some(node) = consolidation {
        worksheet.data_consolidate_xml = Some(namespaced_xml_fragment(sheet_xml, node)?);
    }
    let custom_views = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name("customSheetViews"));
    if let Some(views) = custom_views {
        worksheet.custom_sheet_views_xml = Some(namespaced_xml_fragment(sheet_xml, views)?);
    }
    let custom_properties = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name("customProperties"));
    if let Some(node) = custom_properties {
        worksheet.custom_properties_xml = Some(namespaced_xml_fragment(sheet_xml, node)?);
    }
    const X15: &str = "http://schemas.microsoft.com/office/spreadsheetml/2010/11/main";
    let extensions = doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("extLst"))
        .flat_map(|n| n.children())
        .filter(|n| {
            n.has_tag_name("ext")
                && n.children().any(|child| {
                    child.has_tag_name("slicerList")
                        || child.has_tag_name((X15, "webExtensions"))
                        || child.has_tag_name((X15, "timelineRefs"))
                        || child.has_tag_name((
                            "http://schemas.microsoft.com/office/mac/excel/2008/main",
                            "PLV",
                        ))
                })
        })
        .collect::<Vec<_>>();
    for &ext in &extensions {
        worksheet
            .preserved_extensions_xml
            .push_str(&namespaced_xml_fragment(sheet_xml, ext)?);
    }
    let Some(rels_xml) = rels_xml else {
        let has_controls = extensions.iter().any(|n| {
            n.children()
                .any(|c| c.has_tag_name("slicerList") || c.has_tag_name("timelineRefs"))
        });
        return if !objects.is_empty() || has_controls {
            Err(CellsError::Unsupported("worksheet control relationships"))
        } else {
            Ok(())
        };
    };
    let referenced_ids: BTreeSet<_> = objects
        .into_iter()
        .chain(consolidation)
        .chain(custom_views)
        .chain(custom_properties)
        .chain(extensions)
        .flat_map(|node| node.descendants())
        .flat_map(|node| node.attributes())
        .filter(|attribute| {
            attribute.namespace()
                == Some("http://schemas.openxmlformats.org/officeDocument/2006/relationships")
        })
        .map(|attribute| attribute.value())
        .collect();
    let mut pending = Vec::new();
    let header_footer_id = doc
        .root_element()
        .children()
        .find(|node| node.has_tag_name("legacyDrawingHF"))
        .and_then(|node| {
            node.attribute((
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
                "id",
            ))
        });
    for relationship in parse_relationship_records(rels_xml)? {
        if worksheet
            .page_setup
            .model
            .printer_settings_relationship_id
            .as_ref()
            == Some(&relationship.id)
        {
            continue;
        }
        let target = resolve_relationship_target(sheet_path, &relationship.target);
        let header_footer = relationship.relationship_type == vml_drawing_relationship_type()
            && header_footer_id == Some(relationship.id.as_str());
        if header_footer {
            worksheet.header_footer_drawing_id = Some(relationship.id.clone());
        }
        // Threaded comments and worksheet-level queries have no r:id in
        // the sheet XML. Legacy notes alone do not contain the thread.
        if header_footer
            || referenced_ids.contains(relationship.id.as_str())
            || relationship.relationship_type.ends_with("/threadedComment")
            || relationship.relationship_type.ends_with("/ctrlProp")
            || relationship.relationship_type.ends_with("/queryTable")
            || relationship
                .relationship_type
                .ends_with("/tableSingleCells")
        {
            if !relationship.external {
                pending.push(target);
            }
            worksheet.control_relationships.push(relationship);
        } else if relationship.relationship_type == vml_drawing_relationship_type() {
            // VML itself is emitted by the comments/VML writer. Its images and
            // relationship part must also survive when there are no comments.
            pending.push(drawing_relationships_path(&target));
        }
    }
    preserve_related_package_parts(
        zip,
        &mut worksheet.control_parts,
        pending,
        content_types_xml,
    )
}

pub(super) fn namespaced_xml_fragment(
    xml: &str,
    node: roxmltree::Node<'_, '_>,
) -> Result<String, CellsError> {
    // Bind inherited prefixes locally because the containing root is regenerated.
    let raw = &xml[node.range()];
    let name_end = raw
        .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
        .ok_or(CellsError::Unsupported("preserved XML fragment"))?;
    let mut fragment = raw[..name_end].to_string();
    for namespace in node.namespaces() {
        let name = namespace
            .name()
            .map(|prefix| format!(":{prefix}"))
            .unwrap_or_default();
        fragment.push_str(&format!(
            r#" xmlns{name}="{}""#,
            xml_escape(namespace.uri())
        ));
    }
    for attribute in node.attributes() {
        let prefix = attribute
            .namespace()
            .and_then(|ns| node.lookup_prefix(ns))
            .map(|prefix| format!("{prefix}:"))
            .unwrap_or_default();
        fragment.push_str(&format!(
            r#" {prefix}{}="{}""#,
            attribute.name(),
            xml_escape(attribute.value())
        ));
    }
    let opening_end = raw
        .find('>')
        .ok_or(CellsError::Unsupported("preserved XML fragment"))?;
    fragment.push_str(if raw[..opening_end].ends_with('/') {
        "/>"
    } else {
        ">"
    });
    fragment.push_str(&raw[opening_end + 1..]);
    Ok(fragment)
}

// Some producers write the one-based worksheet origin into all three
// location offsets. Only repair this signature when it exceeds the pivot
// range. Valid custom layouts must keep their original offsets.
fn repair_pivot_location(data: &[u8]) -> Option<Vec<u8>> {
    let xml = std::str::from_utf8(data).ok()?;
    let doc = roxmltree::Document::parse(xml).ok()?;
    let root = doc.root_element();
    let location = root.children().find(|n| n.has_tag_name("location"))?;
    let area = parse_a1_range(location.attribute("ref")?).ok()?;
    let height = area.end.row - area.start.row + 1;
    let width = area.end.column - area.start.column + 1;
    let header = location.attribute_node("firstHeaderRow")?;
    let row = location.attribute_node("firstDataRow")?;
    let col = location.attribute_node("firstDataCol")?;
    let origin_row = area.start.row + 1;
    let origin_col = area.start.column + 1;
    if (origin_row <= height && origin_col <= width)
        || header.value().parse::<u32>().ok()? != origin_row
        || row.value().parse::<u32>().ok()? != origin_row
        || col.value().parse::<u32>().ok()? != origin_col
    {
        return None;
    }

    let field_count = |tag: &str| {
        root.children()
            .find(|n| n.has_tag_name(tag))
            .map_or(0, |n| {
                n.children().filter(|f| f.has_tag_name("field")).count() as u32
            })
    };
    let first_row = 1 + field_count("colFields");
    let first_col = if matches!(root.attribute("compact"), Some("0" | "false")) {
        field_count("rowFields").max(1)
    } else {
        1
    };
    if first_row >= height || first_col >= width {
        return None;
    }
    let mut offsets = [(header, 1), (row, first_row), (col, first_col)];
    offsets.sort_by_key(|(attr, _)| std::cmp::Reverse(attr.range_value().start));
    let mut result = xml.to_owned();
    for (attr, offset) in offsets {
        result.replace_range(attr.range_value(), &offset.to_string());
    }
    Some(result.into_bytes())
}

// Pivot records are opaque and may expand to gigabytes. Validate the stream
// without materializing it, then retain its compressed bytes for later saves.
fn archive_large_pivot_records(
    zip: &mut ZipArchive<impl Read + Seek>,
    path: &str,
) -> Result<Option<PreservedPartData>, CellsError> {
    let Ok(mut entry) = zip.by_name(path) else {
        return Ok(None);
    };
    if entry.size() < 8 * 1024 * 1024 || entry.compression() != zip::CompressionMethod::Deflated {
        return Ok(None);
    }
    let error = || CellsError::Unsupported("pivot cache records");
    let mut prefix = [0; 1024];
    entry.read_exact(&mut prefix).map_err(|_| error())?;
    // Strict SpreadsheetML still needs the usual namespace conversion.
    const MAIN: &[u8] = b"http://schemas.openxmlformats.org/spreadsheetml/2006/main";
    if !prefix.windows(MAIN.len()).any(|bytes| bytes == MAIN) {
        return Ok(None);
    }
    let size = std::io::copy(&mut entry, &mut std::io::sink()).map_err(|_| error())?;
    if size + prefix.len() as u64 != entry.size() {
        return Err(error());
    }
    drop(entry);
    let mut archive = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let entry = zip.by_name(path).map_err(|_| error())?;
    archive.raw_copy_file(entry).map_err(|_| error())?;
    let bytes = archive.finish().map_err(|_| error())?.into_inner();
    Ok(Some(PreservedPartData::Archived(bytes)))
}

pub(super) fn preserve_related_package_parts<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    parts: &mut Vec<PreservedPackagePart>,
    mut pending: Vec<String>,
    content_types_xml: &str,
) -> Result<(), CellsError> {
    let types = roxmltree::Document::parse(content_types_xml)
        .map_err(|_| CellsError::Unsupported("preserved part content types"))?;
    let overrides = parse_content_type_overrides(&types);
    let mut seen: BTreeSet<_> = parts.iter().map(|part| part.path.clone()).collect();
    while let Some(path) = pending.pop() {
        if !seen.insert(path.clone()) {
            continue;
        }
        let extension = Path::new(&path)
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        let content_type = overrides
            .get(&path)
            .cloned()
            .or_else(|| {
                types
                    .descendants()
                    .find(|node| {
                        node.has_tag_name("Default")
                            && node.attribute("Extension") == Some(extension)
                    })
                    .and_then(|node| node.attribute("ContentType"))
                    .map(str::to_string)
            })
            .unwrap_or_default();
        const RECORDS: &str =
            "application/vnd.openxmlformats-officedocument.spreadsheetml.pivotCacheRecords+xml";
        const TABLE: &str =
            "application/vnd.openxmlformats-officedocument.spreadsheetml.pivotTable+xml";
        if content_type == RECORDS {
            if let Some(data) = archive_large_pivot_records(zip, &path)? {
                pending.push(drawing_relationships_path(&path));
                parts.push(PreservedPackagePart {
                    path,
                    content_type,
                    data,
                });
                continue;
            }
        }
        let mut raw_data = match read_zip_entry_to_bytes(zip, &path) {
            Ok(data) => data,
            Err(_) if path.ends_with(".rels") => continue,
            Err(error) => return Err(error),
        };
        if content_type == TABLE {
            if let Some(repaired) = repair_pivot_location(&raw_data) {
                raw_data = repaired;
            }
        }
        if path.ends_with(".rels") {
            let xml = std::str::from_utf8(&raw_data)
                .map_err(|_| CellsError::Unsupported("preserved part relationships"))?;
            let relationships = roxmltree::Document::parse(xml)
                .map_err(|_| CellsError::Unsupported("preserved part relationships"))?;
            let source = path
                .replace("/_rels/", "/")
                .trim_end_matches(".rels")
                .to_string();
            for node in relationships
                .descendants()
                .filter(|n| n.has_tag_name("Relationship"))
            {
                if node.attribute("TargetMode") == Some("External") {
                    continue;
                }
                // A SmartArt link such as #Sheet1!A1 has no separate package part.
                // Keep the original target in the relationship XML.
                if let Some(target) = node.attribute("Target") {
                    let path = target.split('#').next().unwrap_or_default();
                    if !path.is_empty() {
                        pending.push(resolve_relationship_target(&source, path));
                    }
                }
            }
        } else {
            pending.push(drawing_relationships_path(&path));
        }
        parts.push(PreservedPackagePart {
            path,
            content_type,
            data: PreservedPartData::Bytes(raw_data),
        });
    }
    Ok(())
}

fn workbook_xml_fragment(xml: &str, tag_name: &str) -> Option<String> {
    let doc = roxmltree::Document::parse(xml).ok()?;
    doc.descendants()
        .find(|node| node.has_tag_name(tag_name))
        .and_then(|node| {
            let raw = &xml[node.range()];
            // The generated workbook root only binds the default and r namespaces.
            if node.namespaces().any(|ns| {
                ns.name()
                    .is_some_and(|p| p != "r" && raw.contains(&format!("{p}:")))
            }) {
                namespaced_xml_fragment(xml, node).ok()
            } else {
                Some(raw.to_string())
            }
        })
}

fn worksheet_relationships_path(sheet_path: &str) -> String {
    let normalized = sheet_path.replace('\\', "/");
    if let Some((dir, file)) = normalized.rsplit_once('/') {
        format!("{dir}/_rels/{file}.rels")
    } else {
        format!("_rels/{normalized}.rels")
    }
}

fn worksheet_relationships_xml(
    worksheet: &Worksheet,
    sheet_index: usize,
    sheet_path: &str,
    comment_paths: &CommentPartPaths,
) -> Option<String> {
    let mut entries = hyperlink_relationship_entries(worksheet);
    entries.extend(table_relationship_entries(worksheet, sheet_index));
    entries.extend(comment_relationship_entries(
        worksheet,
        sheet_path,
        comment_paths,
    ));
    entries.extend(picture_relationship_entries(worksheet, sheet_index));
    for relationship in worksheet
        .control_relationships
        .iter()
        .chain(&worksheet.pivot_table_relationships)
    {
        let mode = if relationship.external {
            r#" TargetMode="External""#
        } else {
            ""
        };
        entries.push(format!(
            r#"<Relationship Id="{}" Type="{}" Target="{}"{mode}/>"#,
            xml_escape(&relationship.id),
            xml_escape(&relationship.relationship_type),
            xml_escape(&relationship.target),
        ));
    }
    if let (Some(relationship_id), Some(part)) = (
        worksheet
            .page_setup
            .model
            .printer_settings_relationship_id
            .as_deref(),
        worksheet.page_setup.model.printer_settings_part.as_ref(),
    ) {
        entries.push(format!(
            r#"<Relationship Id="{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/printerSettings" Target="{}"/>"#,
            relationship_id,
            relationship_target_from(
                &format!("xl/worksheets/sheet{sheet_index}.xml"),
                &part.path
            )
        ));
    }
    if entries.is_empty() {
        None
    } else {
        Some(format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{}</Relationships>"#,
            entries.join("")
        ))
    }
}

fn drawing_relationships_path(drawing_path: &str) -> String {
    let normalized = drawing_path.replace('\\', "/");
    if let Some((dir, file)) = normalized.rsplit_once('/') {
        format!("{dir}/_rels/{file}.rels")
    } else {
        format!("_rels/{normalized}.rels")
    }
}

fn resolve_relationship_target(source_path: &str, target: &str) -> String {
    if target.contains(':') {
        return target.to_string();
    }
    if target.starts_with('/') {
        return target.trim_start_matches('/').replace('\\', "/");
    }

    let mut parts = source_path
        .replace('\\', "/")
        .split('/')
        .map(str::to_string)
        .collect::<Vec<_>>();
    parts.pop();

    for segment in target.replace('\\', "/").split('/') {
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
