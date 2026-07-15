use super::*;
use std::collections::BTreeSet;

pub(crate) fn load_workbook(path: impl AsRef<Path>) -> Result<Workbook, CellsError> {
    let file = File::open(path.as_ref()).map_err(|_| CellsError::Unsupported("xlsx load"))?;
    load_workbook_from_reader(file)
}

pub(crate) fn load_workbook_from_reader<R: Read + Seek>(reader: R) -> Result<Workbook, CellsError> {
    let mut zip = ZipArchive::new(reader).map_err(|_| CellsError::Unsupported("xlsx load"))?;

    let workbook_xml = read_zip_entry_to_string(&mut zip, "xl/workbook.xml")?;
    let workbook_rels_xml = read_zip_entry_to_string(&mut zip, "xl/_rels/workbook.xml.rels")?;
    let content_types_xml = read_zip_entry_to_string(&mut zip, "[Content_Types].xml")?;
    let styles_xml = read_zip_entry_to_string(&mut zip, "xl/styles.xml").ok();
    let shared_strings_xml = read_zip_entry_to_string(&mut zip, "xl/sharedStrings.xml").ok();
    let shared_strings = if let Some(xml) = shared_strings_xml {
        parse_shared_strings(&xml)?
    } else {
        Vec::new()
    };
    let date_system = parse_workbook_date_system(&workbook_xml)?;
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

    let rel_map = parse_workbook_relationships(&workbook_rels_xml)?;
    let workbook_relationships = parse_relationship_records(&workbook_rels_xml)?;
    let raw_theme_xml = relationship_target_by_type(
        &workbook_rels_xml,
        "http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme",
    )
    .map(|target| format!("xl/{target}"))
    .and_then(|path| read_zip_entry_to_string(&mut zip, &path).ok());
    let content_type_overrides = parse_content_type_overrides(&content_types_xml)?;
    let sheet_entries = parse_workbook_sheets(&workbook_xml)?;

    let mut worksheets = Vec::new();
    for (sheet_name, rid, sheet_id, visibility) in sheet_entries {
        let relationship = workbook_relationships
            .iter()
            .find(|relationship| relationship.id == rid)
            .ok_or(CellsError::Unsupported("xlsx load"))?;
        let target = rel_map
            .get(&rid)
            .ok_or(CellsError::Unsupported("xlsx load"))?;
        let sheet_path = format!("xl/{target}");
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
            )?;
            worksheet.default_style = default_style.clone();
            let worksheet_rels_path = worksheet_relationships_path(&sheet_path);
            let worksheet_rels_xml = read_zip_entry_to_string(&mut zip, &worksheet_rels_path).ok();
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
                    read_zip_entry_to_string(&mut zip, &path).ok()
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
            let vml_xml = worksheet_rels_xml
                .as_deref()
                .and_then(|rels_xml| {
                    relationship_target_by_type(rels_xml, vml_drawing_relationship_type())
                        .map(|target| resolve_relationship_target(&sheet_path, &target))
                })
                .and_then(|path| read_zip_entry_to_string(&mut zip, &path).ok());
            worksheet.original_comment_vml_part_path =
                worksheet_rels_xml.as_deref().and_then(|rels_xml| {
                    relationship_target_by_type(rels_xml, vml_drawing_relationship_type())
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
                worksheet.original_comment_vml_relationship_id = relationships
                    .iter()
                    .find(|relationship| {
                        relationship.relationship_type == vml_drawing_relationship_type()
                    })
                    .map(|relationship| relationship.id.clone());
            }
            load_comments_for_worksheet(
                &mut worksheet,
                comments_xml.as_deref(),
                vml_xml.as_deref(),
            )?;
            if let Some(rels_xml) = worksheet_rels_xml.as_deref() {
                if let Some(printer_settings_relationship) = parse_relationship_records(rels_xml)?
                    .into_iter()
                    .find(|relationship| {
                        relationship.relationship_type
                            == "http://schemas.openxmlformats.org/officeDocument/2006/relationships/printerSettings"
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
                                raw_data,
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
                    worksheet
                        .preserved_drawing_parts
                        .push(PreservedPackagePart {
                            path: resolved.clone(),
                            content_type: Path::new(&resolved)
                                .extension()
                                .and_then(|value| value.to_str())
                                .map(picture_content_type)
                                .unwrap_or_default()
                                .to_string(),
                            raw_data,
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
        raw_external_references_xml: workbook_xml_fragment(&workbook_xml, "externalReferences"),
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
    apply_workbook_metadata_from_workbook_xml(&mut workbook, &workbook_xml)?;
    apply_page_setup_defined_names_from_workbook_xml(&mut workbook, &workbook_xml)?;
    apply_defined_names_from_workbook_xml(&mut workbook, &workbook_xml)?;
    load_document_properties(&mut workbook, &mut zip)?;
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
    let shared_strings = collect_shared_strings(workbook);
    let shared_string_index = shared_string_index_map(&shared_strings);
    let default_style = workbook_default_style(workbook);
    let custom_styles = collect_custom_styles(workbook);
    let differential_styles = collect_differential_styles(workbook);
    let minimum_differential_style_count =
        required_differential_style_count_for_auto_filters(workbook);
    let raw_styles_can_be_reused = workbook.raw_styles_xml.is_some();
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
    let styles_xml = workbook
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

    write_zip_entry(
        &mut zip,
        "[Content_Types].xml",
        &content_types_xml(workbook),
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
        &workbook_rels_xml(workbook),
        options,
    )?;
    if let Some(theme_xml) = workbook.raw_theme_xml.as_deref() {
        write_zip_entry(&mut zip, "xl/theme/theme1.xml", theme_xml, options)?;
    }
    write_zip_entry(&mut zip, "xl/styles.xml", &styles_xml, options)?;
    write_zip_entry(
        &mut zip,
        "xl/sharedStrings.xml",
        &shared_strings_xml(&shared_strings),
        options,
    )?;
    if workbook.document_properties.has_core_properties() {
        let core_xml = if workbook.document_properties == workbook.original_document_properties {
            workbook.raw_core_properties_xml.clone().unwrap_or_else(|| {
                build_core_properties_xml(workbook.document_properties.get_core())
            })
        } else {
            build_core_properties_xml(workbook.document_properties.get_core())
        };
        write_zip_entry(&mut zip, "docProps/core.xml", &core_xml, options)?;
    }
    if workbook.document_properties.has_extended_properties() {
        let app_xml = if workbook.document_properties == workbook.original_document_properties {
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
        let sheet_path = worksheet_part_path(sheet, idx);
        let charts = if let Some(chartsheet_data) = sheet.chartsheet_data.as_ref() {
            &chartsheet_data.charts
        } else {
            &sheet.charts
        };
        let mut chart_outputs: Vec<(String, usize)> = Vec::new();
        for chart in charts {
            global_chart_number += 1;
            let path = if !chart.target_path.is_empty() {
                chart.target_path.clone()
            } else if chart.relationship_type
                == "http://schemas.microsoft.com/office/2014/relationships/chartEx"
            {
                chart_ex_part_path(global_chart_number)
            } else {
                chart_part_path(global_chart_number)
            };
            chart_outputs.push((path, global_chart_number));
        }
        let chart_target_paths = chart_outputs
            .iter()
            .map(|entry| entry.0.clone())
            .collect::<Vec<_>>();
        if let Some(chartsheet_data) = sheet.chartsheet_data.as_ref() {
            write_zip_entry(&mut zip, &sheet_path, &chartsheet_data.raw_xml, options)?;
            let drawing_path = chartsheet_data.drawing_part_path.clone();
            write_zip_entry(
                &mut zip,
                &worksheet_relationships_path(&sheet_path),
                &chartsheet_relationships_xml(&sheet_path, chartsheet_data, &drawing_path),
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
                &sheet_path,
                &sheet.to_worksheet_xml_fragment_with_index(
                    &shared_string_index,
                    workbook.date_system,
                    &style_index_map,
                    &differential_style_index_map,
                    reusable_original_styles,
                ),
                options,
            )?;
            if let Some(rels_xml) = worksheet_relationships_xml(sheet, idx + 1) {
                let rels_path = worksheet_relationships_path(&sheet_path);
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
                write_zip_entry(
                    &mut zip,
                    &table_part_path(idx + 1, table_index),
                    &worksheet_table_xml(table, assigned_table_ids[idx][table_index]),
                    options,
                )?;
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
            for part in &sheet.preserved_drawing_parts {
                if !written_preserved_drawing_paths.insert(part.path.clone()) {
                    continue;
                }
                zip.start_file(&part.path, options)
                    .map_err(|_| CellsError::Unsupported("xlsx save"))?;
                zip.write_all(&part.raw_data)
                    .map_err(|_| CellsError::Unsupported("xlsx save"))?;
            }
            if let Some(comments_xml) = worksheet_comments_xml(sheet) {
                write_zip_entry(
                    &mut zip,
                    &worksheet_comments_part_path(sheet, idx + 1),
                    &comments_xml,
                    options,
                )?;
            }
            if let Some(vml_xml) = worksheet_vml_drawing_xml(sheet) {
                write_zip_entry(
                    &mut zip,
                    &worksheet_vml_drawing_part_path(sheet, idx + 1),
                    &vml_xml,
                    options,
                )?;
            }
            if let Some(printer_settings_part) =
                sheet.page_setup.model.printer_settings_part.as_ref()
            {
                zip.start_file(&printer_settings_part.path, options)
                    .map_err(|_| CellsError::Unsupported("xlsx save"))?;
                zip.write_all(&printer_settings_part.raw_data)
                    .map_err(|_| CellsError::Unsupported("xlsx save"))?;
            }
        }
    }

    for part in &workbook.preserved_package_parts {
        zip.start_file(&part.path, options)
            .map_err(|_| CellsError::Unsupported("xlsx save"))?;
        zip.write_all(&part.raw_data)
            .map_err(|_| CellsError::Unsupported("xlsx save"))?;
    }

    zip.finish()
        .map_err(|_| CellsError::Unsupported("xlsx save"))?;
    Ok(())
}

fn build_chart_related_parts_outputs(
    chart: &ChartData,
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
                let path =
                    resolved_chart_related_part_path(part, chart_number, user_shapes_drawing_counter);
                let file_name = path
                    .rsplit('/')
                    .next()
                    .unwrap_or("drawing.xml")
                    .to_string();
                outputs.push((path, part.raw_data.clone()));
                format!("../drawings/{file_name}")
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
    let mut sanitized = raw_xml.to_string();
    remove_xml_element(&mut sanitized, "<cx:valueColors", "</cx:valueColors>");
    remove_xml_element(&mut sanitized, "<cx:valueColorPositions", "/>");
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
    if !sanitized.contains("<cellStyles") {
        let insertion = r#"<cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles>"#;
        if let Some(dxfs_start) = sanitized.find("<dxfs") {
            sanitized.insert_str(dxfs_start, insertion);
        } else if let Some(end_start) = sanitized.find("</styleSheet>") {
            sanitized.insert_str(end_start, insertion);
        }
    }
    ensure_minimum_dxfs_count(&mut sanitized, minimum_differential_style_count);
    sanitized
}

fn ensure_minimum_dxfs_count(styles_xml: &mut String, minimum_differential_style_count: usize) {
    if minimum_differential_style_count == 0 {
        return;
    }

    let Some(style_sheet_end) = styles_xml.find("</styleSheet>") else {
        return;
    };

    let Some(dxfs_start) = styles_xml.find("<dxfs") else {
        let dxfs_xml = format!(
            r#"<dxfs count="{minimum_differential_style_count}">{}</dxfs>"#,
            "<dxf/>".repeat(minimum_differential_style_count)
        );
        styles_xml.insert_str(style_sheet_end, &dxfs_xml);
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
    while let Some(relative_start) = xml[search_from..].find("<c:extLst>") {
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
    let drawing_relationship = parse_relationship_records(&chartsheet_rels_xml)?
        .into_iter()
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
        drawing_relationship_id: drawing_relationship.id,
        drawing_part_path: drawing_path,
        drawing_xml,
        charts,
    });
    Ok(worksheet)
}

fn load_drawing_assets(
    zip: &mut ZipArchive<impl Read + Seek>,
    drawing_path: Option<&str>,
    drawing_rels_xml: Option<&str>,
    content_type_overrides: &BTreeMap<String, String>,
) -> Result<DrawingAssets, CellsError> {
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
            } else if resolved.starts_with("xl/charts/")
                && matches!(
                    relationship.relationship_type.as_str(),
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart"
                        | "http://schemas.microsoft.com/office/2014/relationships/chartEx"
                )
            {
                if let Ok(chart_xml) = read_zip_entry_to_string(zip, &resolved) {
                    let chart_rels_path = chart_relationships_path(&resolved);
                    let chart_rels_xml = read_zip_entry_to_string(zip, &chart_rels_path).ok();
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

type DrawingAssets = (
    BTreeMap<String, Vec<u8>>,
    BTreeMap<String, LoadedChartPackage>,
);

fn chartsheet_relationships_xml(
    chartsheet_path: &str,
    chartsheet_data: &ChartsheetData,
    drawing_path: &str,
) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing" Target="{}"/></Relationships>"#,
        chartsheet_data.drawing_relationship_id,
        relationship_target_from(chartsheet_path, drawing_path)
    )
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
                let part_path = format!("xl/{}", relationship.target.replace('\\', "/"));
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
                    raw_data,
                });
                let rels_path = worksheet_relationships_path(&part_path);
                if let Ok(raw_rels) = read_zip_entry_to_bytes(zip, &rels_path) {
                    workbook.preserved_package_parts.push(PreservedPackagePart {
                        path: rels_path,
                        content_type: String::new(),
                        raw_data: raw_rels,
                    });
                }
            }
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/calcChain" => {
                let part_path = format!("xl/{}", relationship.target.replace('\\', "/"));
                let raw_data = read_zip_entry_to_bytes(zip, &part_path)?;
                workbook
                    .preserved_workbook_relationships
                    .push(relationship.clone());
                workbook.preserved_package_parts.push(PreservedPackagePart {
                    path: part_path,
                    content_type: content_type_overrides
                        .get(&format!("xl/{}", relationship.target.replace('\\', "/")))
                        .cloned()
                        .unwrap_or_default(),
                    raw_data,
                });
            }
            _ => {}
        }
    }
    Ok(())
}

fn workbook_xml_fragment(xml: &str, tag_name: &str) -> Option<String> {
    let doc = roxmltree::Document::parse(xml).ok()?;
    doc.descendants()
        .find(|node| node.has_tag_name(tag_name))
        .and_then(|node| xml.get(node.range()))
        .map(str::to_string)
}

fn worksheet_relationships_path(sheet_path: &str) -> String {
    let normalized = sheet_path.replace('\\', "/");
    if let Some((dir, file)) = normalized.rsplit_once('/') {
        format!("{dir}/_rels/{file}.rels")
    } else {
        format!("_rels/{normalized}.rels")
    }
}

fn worksheet_relationships_xml(worksheet: &Worksheet, sheet_index: usize) -> Option<String> {
    let mut entries = hyperlink_relationship_entries(worksheet);
    entries.extend(table_relationship_entries(worksheet, sheet_index));
    entries.extend(comment_relationship_entries(worksheet, sheet_index));
    entries.extend(picture_relationship_entries(worksheet, sheet_index));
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
