use super::*;

pub(crate) struct BuiltChartPackage {
    pub raw_xml: String,
    pub related_parts: Vec<ChartRelatedPart>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ChartRelatedPart {
    pub relationship_id: String,
    pub relationship_type: String,
    pub target: String,
    pub resolved_path: String,
    pub content_type: String,
    pub raw_data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ChartData {
    pub chart_type: ChartType,
    pub data_range: String,
    pub upper_left_row: u32,
    pub upper_left_column: u32,
    pub lower_right_row: u32,
    pub lower_right_column: u32,
    pub name: String,
    pub raw_xml: String,
    pub relationship_type: String,
    pub drawing_relationship_id: String,
    pub target_path: String,
    pub content_type: String,
    pub drawing_anchor_xml: Option<String>,
    pub relationships_xml: Option<String>,
    pub related_parts: Vec<ChartRelatedPart>,
}

pub(crate) fn build_chart_package(
    worksheet: &Worksheet,
    chart_type: &ChartType,
    data_range: &str,
    chart_title: &str,
) -> Result<BuiltChartPackage, CellsError> {
    match chart_type {
        ChartType::Column => {
            if let Some(package) =
                build_default_clustered_column_chart_package(worksheet, data_range, chart_title)?
            {
                return Ok(package);
            }
        }
        ChartType::ColumnStacked => {
            if let Some(package) = build_default_column_variant_chart_package(
                worksheet,
                data_range,
                chart_title,
                ColumnVariantKind::TwoD {
                    grouping: "stacked",
                    overlap: Some("100"),
                },
            )? {
                return Ok(package);
            }
        }
        ChartType::Column100PercentStacked => {
            if let Some(package) = build_default_column_variant_chart_package(
                worksheet,
                data_range,
                chart_title,
                ColumnVariantKind::TwoD {
                    grouping: "percentStacked",
                    overlap: Some("100"),
                },
            )? {
                return Ok(package);
            }
        }
        ChartType::Column3DClustered => {
            if let Some(package) = build_default_column_variant_chart_package(
                worksheet,
                data_range,
                chart_title,
                ColumnVariantKind::ThreeD {
                    grouping: "clustered",
                    include_series_axis: false,
                },
            )? {
                return Ok(package);
            }
        }
        ChartType::Column3DStacked => {
            if let Some(package) = build_default_column_variant_chart_package(
                worksheet,
                data_range,
                chart_title,
                ColumnVariantKind::ThreeD {
                    grouping: "stacked",
                    include_series_axis: false,
                },
            )? {
                return Ok(package);
            }
        }
        ChartType::Column3D100PercentStacked => {
            if let Some(package) = build_default_column_variant_chart_package(
                worksheet,
                data_range,
                chart_title,
                ColumnVariantKind::ThreeD {
                    grouping: "percentStacked",
                    include_series_axis: false,
                },
            )? {
                return Ok(package);
            }
        }
        ChartType::Column3D => {
            if let Some(package) = build_default_column_variant_chart_package(
                worksheet,
                data_range,
                chart_title,
                ColumnVariantKind::ThreeD {
                    grouping: "standard",
                    include_series_axis: true,
                },
            )? {
                return Ok(package);
            }
        }
        _ => {}
    }

    Ok(BuiltChartPackage {
        raw_xml: build_chart_xml(chart_type, data_range, chart_title)?,
        related_parts: Vec::new(),
    })
}

pub(crate) fn build_chart_xml(
    chart_type: &ChartType,
    data_range: &str,
    chart_title: &str,
) -> Result<String, CellsError> {
    let escaped_title = xml_escape(chart_title);
    let escaped_range = xml_escape(data_range);
    let custom_type_ext = chart_type_marker(chart_type)
        .map(|name| {
            format!(
                r#"<c:extLst><c:ext uri="{{urn:aspose-cells-foss:chart-type}}"><ac:chartType val="{name}"/></c:ext></c:extLst>"#
            )
        })
        .unwrap_or_default();
    let body = chart_body_xml(chart_type, &escaped_range)?;
    let view_3d = if is_3d_chart(chart_type) {
        r#"<c:view3D><c:rotX val="15"/><c:rotY val="20"/><c:perspective val="30"/></c:view3D>"#
    } else {
        ""
    };

    Ok(format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:ac="urn:aspose-cells-foss:chart"><c:lang val="en-US"/><c:chart><c:title><c:tx><c:rich><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>{escaped_title}</a:t></a:r></a:p></c:rich></c:tx><c:overlay val="0"/></c:title>{view_3d}<c:plotArea><c:layout/>{body}</c:plotArea><c:legend><c:legendPos val="b"/></c:legend><c:plotVisOnly val="1"/></c:chart>{custom_type_ext}</c:chartSpace>"#
    ))
}

pub(crate) fn update_chart_title_xml(raw_xml: &str, chart_title: &str) -> String {
    let title_xml = simple_chart_title_xml(chart_title);
    let auto_title_xml = if chart_title.is_empty() {
        r#"<c:autoTitleDeleted val="1"/>"#
    } else {
        r#"<c:autoTitleDeleted val="0"/>"#
    };

    let mut updated = raw_xml.to_string();
    if let Some(start) = updated.find("<c:title>") {
        if let Some(relative_end) = updated[start..].find("</c:title>") {
            let end = start + relative_end + "</c:title>".len();
            updated.replace_range(start..end, &title_xml);
        }
    } else if let Some(chart_start) = updated.find("<c:chart>") {
        let insert_at = chart_start + "<c:chart>".len();
        updated.insert_str(insert_at, &title_xml);
    }

    if let Some(start) = updated.find("<c:autoTitleDeleted") {
        if let Some(relative_end) = updated[start..].find("/>") {
            let end = start + relative_end + 2;
            updated.replace_range(start..end, auto_title_xml);
        }
    } else if let Some(title_end) = updated.find("</c:title>") {
        updated.insert_str(title_end + "</c:title>".len(), auto_title_xml);
    }

    updated
}

const DEFAULT_CLUSTERED_COLUMN_CHART_STYLE_XML: &str =
    include_str!("ChartDefaults/clustered_column_style.xml");
const DEFAULT_CLUSTERED_COLUMN_CHART_COLOR_XML: &str =
    include_str!("ChartDefaults/clustered_column_colors.xml");

pub(crate) fn detect_chart_type(raw_xml: &str) -> ChartType {
    if let Some(chart_type) = detect_custom_chart_type(raw_xml) {
        return chart_type;
    }

    if raw_xml.contains("<c:barChart>") {
        if raw_xml.contains(r#"barDir val="bar""#) {
            ChartType::Bar
        } else {
            ChartType::Column
        }
    } else if raw_xml.contains("<c:lineChart>") {
        ChartType::Line
    } else if raw_xml.contains("<c:areaChart>") {
        ChartType::Area
    } else if raw_xml.contains("<c:pieChart>") {
        ChartType::Pie
    } else if raw_xml.contains("<c:doughnutChart>") {
        ChartType::Doughnut
    } else if raw_xml.contains("<c:scatterChart>") {
        ChartType::Scatter
    } else if raw_xml.contains("<c:radarChart>") {
        ChartType::Radar
    } else if raw_xml.contains("<c:bubbleChart>") {
        ChartType::Bubble
    } else if raw_xml.contains("<c:stockChart>") {
        ChartType::Stock
    } else if raw_xml.contains("<c:bar3DChart>") {
        if raw_xml.contains(r#"barDir val="bar""#) {
            ChartType::Bar3D
        } else {
            ChartType::Column3D
        }
    } else if raw_xml.contains("<c:line3DChart>") {
        ChartType::Line3D
    } else if raw_xml.contains("<c:area3DChart>") {
        ChartType::Area3D
    } else if raw_xml.contains("<c:pie3DChart>") {
        ChartType::Pie3D
    } else if raw_xml.contains("<c:surface3DChart>") {
        if raw_xml.contains(r#"wireframe val="1""#) {
            ChartType::SurfaceWireframe3D
        } else {
            ChartType::Surface3D
        }
    } else if raw_xml.contains("<c:surfaceChart>") {
        if raw_xml.contains(r#"wireframe val="1""#) {
            ChartType::SurfaceContourWireframe
        } else {
            ChartType::SurfaceContour
        }
    } else if raw_xml.contains(r#"layoutId="clusteredColumn""#) && raw_xml.contains("<cx:binning") {
        // Excel stores histogram chartEx samples as clusteredColumn series with cx:binning metadata.
        ChartType::Histogram
    } else if raw_xml.contains(r#"layoutId="boxWhisker""#) {
        ChartType::BoxWhisker
    } else if raw_xml.contains(r#"layoutId="sunburst""#) {
        ChartType::Sunburst
    } else if raw_xml.contains(r#"layoutId="treemap""#) {
        ChartType::Treemap
    } else if raw_xml.contains(r#"layoutId="funnel""#) {
        ChartType::Funnel
    } else if raw_xml.contains(r#"layoutId="waterfall""#) {
        ChartType::Waterfall
    } else if raw_xml.contains(r#"layoutId="regionMap""#) {
        ChartType::Map
    } else if raw_xml.contains(r#"layoutId="histogram""#) {
        ChartType::Histogram
    } else {
        ChartType::Unknown
    }
}

pub(crate) fn extract_chart_data_range(raw_xml: &str) -> String {
    let markers = ["<c:f>", "<c:yVal><c:numRef><c:f>"];
    for marker in markers {
        if let Some(start) = raw_xml.find(marker) {
            let from = start + marker.len();
            if let Some(end) = raw_xml[from..].find("</c:f>") {
                return raw_xml[from..from + end].to_string();
            }
        }
    }
    String::new()
}

fn detect_custom_chart_type(raw_xml: &str) -> Option<ChartType> {
    for (name, chart_type) in custom_chart_type_mappings() {
        let marker = format!(r#"<ac:chartType val="{name}"/>"#);
        if raw_xml.contains(&marker) {
            return Some(chart_type.clone());
        }
    }
    None
}

fn chart_type_marker(chart_type: &ChartType) -> Option<&'static str> {
    Some(match chart_type {
        ChartType::Area => "Area",
        ChartType::AreaStacked => "AreaStacked",
        ChartType::Area100PercentStacked => "Area100PercentStacked",
        ChartType::Area3D => "Area3D",
        ChartType::Area3DStacked => "Area3DStacked",
        ChartType::Area3D100PercentStacked => "Area3D100PercentStacked",
        ChartType::Bar => "Bar",
        ChartType::BarStacked => "BarStacked",
        ChartType::Bar100PercentStacked => "Bar100PercentStacked",
        ChartType::Bar3D => "Bar3D",
        ChartType::Bar3DClustered => "Bar3DClustered",
        ChartType::Bar3DStacked => "Bar3DStacked",
        ChartType::Bar3D100PercentStacked => "Bar3D100PercentStacked",
        ChartType::Bubble => "Bubble",
        ChartType::Bubble3D => "Bubble3D",
        ChartType::Column => "Column",
        ChartType::ColumnStacked => "ColumnStacked",
        ChartType::Column100PercentStacked => "Column100PercentStacked",
        ChartType::Column3D => "Column3D",
        ChartType::Column3DClustered => "Column3DClustered",
        ChartType::Column3DStacked => "Column3DStacked",
        ChartType::Column3D100PercentStacked => "Column3D100PercentStacked",
        ChartType::Cone => "Cone",
        ChartType::ConeStacked => "ConeStacked",
        ChartType::Cone100PercentStacked => "Cone100PercentStacked",
        ChartType::ConicalBar => "ConicalBar",
        ChartType::ConicalBarStacked => "ConicalBarStacked",
        ChartType::ConicalBar100PercentStacked => "ConicalBar100PercentStacked",
        ChartType::ConicalColumn3D => "ConicalColumn3D",
        ChartType::Cylinder => "Cylinder",
        ChartType::CylinderStacked => "CylinderStacked",
        ChartType::Cylinder100PercentStacked => "Cylinder100PercentStacked",
        ChartType::CylindricalBar => "CylindricalBar",
        ChartType::CylindricalBarStacked => "CylindricalBarStacked",
        ChartType::CylindricalBar100PercentStacked => "CylindricalBar100PercentStacked",
        ChartType::CylindricalColumn3D => "CylindricalColumn3D",
        ChartType::Doughnut => "Doughnut",
        ChartType::DoughnutExploded => "DoughnutExploded",
        ChartType::Line => "Line",
        ChartType::LineStacked => "LineStacked",
        ChartType::Line100PercentStacked => "Line100PercentStacked",
        ChartType::LineWithDataMarkers => "LineWithDataMarkers",
        ChartType::LineStackedWithDataMarkers => "LineStackedWithDataMarkers",
        ChartType::Line100PercentStackedWithDataMarkers => "Line100PercentStackedWithDataMarkers",
        ChartType::Line3D => "Line3D",
        ChartType::Pie => "Pie",
        ChartType::Pie3D => "Pie3D",
        ChartType::PiePie => "PiePie",
        ChartType::PieExploded => "PieExploded",
        ChartType::Pie3DExploded => "Pie3DExploded",
        ChartType::PieBar => "PieBar",
        ChartType::Pyramid => "Pyramid",
        ChartType::PyramidStacked => "PyramidStacked",
        ChartType::Pyramid100PercentStacked => "Pyramid100PercentStacked",
        ChartType::PyramidBar => "PyramidBar",
        ChartType::PyramidBarStacked => "PyramidBarStacked",
        ChartType::PyramidBar100PercentStacked => "PyramidBar100PercentStacked",
        ChartType::PyramidColumn3D => "PyramidColumn3D",
        ChartType::Radar => "Radar",
        ChartType::RadarWithDataMarkers => "RadarWithDataMarkers",
        ChartType::RadarFilled => "RadarFilled",
        ChartType::Scatter => "Scatter",
        ChartType::ScatterConnectedByCurvesWithDataMarker => {
            "ScatterConnectedByCurvesWithDataMarker"
        }
        ChartType::ScatterConnectedByCurvesWithoutDataMarker => {
            "ScatterConnectedByCurvesWithoutDataMarker"
        }
        ChartType::ScatterConnectedByLinesWithDataMarker => "ScatterConnectedByLinesWithDataMarker",
        ChartType::ScatterConnectedByLinesWithoutDataMarker => {
            "ScatterConnectedByLinesWithoutDataMarker"
        }
        ChartType::Stock => "Stock",
        ChartType::StockHighLowClose => "StockHighLowClose",
        ChartType::StockOpenHighLowClose => "StockOpenHighLowClose",
        ChartType::StockVolumeHighLowClose => "StockVolumeHighLowClose",
        ChartType::StockVolumeOpenHighLowClose => "StockVolumeOpenHighLowClose",
        ChartType::Surface3D => "Surface3D",
        ChartType::SurfaceWireframe3D => "SurfaceWireframe3D",
        ChartType::Contour => "Contour",
        ChartType::SurfaceContour => "SurfaceContour",
        ChartType::SurfaceContourWireframe => "SurfaceContourWireframe",
        ChartType::BoxAndWhisker => "BoxAndWhisker",
        ChartType::BoxWhisker => "BoxWhisker",
        ChartType::Funnel => "Funnel",
        ChartType::ParetoLine => "ParetoLine",
        ChartType::Sunburst => "Sunburst",
        ChartType::Treemap => "Treemap",
        ChartType::Waterfall => "Waterfall",
        ChartType::Histogram => "Histogram",
        ChartType::Map => "Map",
        ChartType::Unknown => return None,
    })
}

fn custom_chart_type_mappings() -> &'static [(&'static str, ChartType)] {
    &[
        ("Area", ChartType::Area),
        ("AreaStacked", ChartType::AreaStacked),
        ("Area100PercentStacked", ChartType::Area100PercentStacked),
        ("Area3D", ChartType::Area3D),
        ("Area3DStacked", ChartType::Area3DStacked),
        (
            "Area3D100PercentStacked",
            ChartType::Area3D100PercentStacked,
        ),
        ("Bar", ChartType::Bar),
        ("BarStacked", ChartType::BarStacked),
        ("Bar100PercentStacked", ChartType::Bar100PercentStacked),
        ("Bar3D", ChartType::Bar3D),
        ("Bar3DClustered", ChartType::Bar3DClustered),
        ("Bar3DStacked", ChartType::Bar3DStacked),
        ("Bar3D100PercentStacked", ChartType::Bar3D100PercentStacked),
        ("Bubble", ChartType::Bubble),
        ("Bubble3D", ChartType::Bubble3D),
        ("Column", ChartType::Column),
        ("ColumnStacked", ChartType::ColumnStacked),
        (
            "Column100PercentStacked",
            ChartType::Column100PercentStacked,
        ),
        ("Column3D", ChartType::Column3D),
        ("Column3DClustered", ChartType::Column3DClustered),
        ("Column3DStacked", ChartType::Column3DStacked),
        (
            "Column3D100PercentStacked",
            ChartType::Column3D100PercentStacked,
        ),
        ("Cone", ChartType::Cone),
        ("ConeStacked", ChartType::ConeStacked),
        ("Cone100PercentStacked", ChartType::Cone100PercentStacked),
        ("ConicalBar", ChartType::ConicalBar),
        ("ConicalBarStacked", ChartType::ConicalBarStacked),
        (
            "ConicalBar100PercentStacked",
            ChartType::ConicalBar100PercentStacked,
        ),
        ("ConicalColumn3D", ChartType::ConicalColumn3D),
        ("Cylinder", ChartType::Cylinder),
        ("CylinderStacked", ChartType::CylinderStacked),
        (
            "Cylinder100PercentStacked",
            ChartType::Cylinder100PercentStacked,
        ),
        ("CylindricalBar", ChartType::CylindricalBar),
        ("CylindricalBarStacked", ChartType::CylindricalBarStacked),
        (
            "CylindricalBar100PercentStacked",
            ChartType::CylindricalBar100PercentStacked,
        ),
        ("CylindricalColumn3D", ChartType::CylindricalColumn3D),
        ("Doughnut", ChartType::Doughnut),
        ("DoughnutExploded", ChartType::DoughnutExploded),
        ("Line", ChartType::Line),
        ("LineStacked", ChartType::LineStacked),
        ("Line100PercentStacked", ChartType::Line100PercentStacked),
        ("LineWithDataMarkers", ChartType::LineWithDataMarkers),
        (
            "LineStackedWithDataMarkers",
            ChartType::LineStackedWithDataMarkers,
        ),
        (
            "Line100PercentStackedWithDataMarkers",
            ChartType::Line100PercentStackedWithDataMarkers,
        ),
        ("Line3D", ChartType::Line3D),
        ("Pie", ChartType::Pie),
        ("Pie3D", ChartType::Pie3D),
        ("PiePie", ChartType::PiePie),
        ("PieExploded", ChartType::PieExploded),
        ("Pie3DExploded", ChartType::Pie3DExploded),
        ("PieBar", ChartType::PieBar),
        ("Pyramid", ChartType::Pyramid),
        ("PyramidStacked", ChartType::PyramidStacked),
        (
            "Pyramid100PercentStacked",
            ChartType::Pyramid100PercentStacked,
        ),
        ("PyramidBar", ChartType::PyramidBar),
        ("PyramidBarStacked", ChartType::PyramidBarStacked),
        (
            "PyramidBar100PercentStacked",
            ChartType::PyramidBar100PercentStacked,
        ),
        ("PyramidColumn3D", ChartType::PyramidColumn3D),
        ("Radar", ChartType::Radar),
        ("RadarWithDataMarkers", ChartType::RadarWithDataMarkers),
        ("RadarFilled", ChartType::RadarFilled),
        ("Scatter", ChartType::Scatter),
        (
            "ScatterConnectedByCurvesWithDataMarker",
            ChartType::ScatterConnectedByCurvesWithDataMarker,
        ),
        (
            "ScatterConnectedByCurvesWithoutDataMarker",
            ChartType::ScatterConnectedByCurvesWithoutDataMarker,
        ),
        (
            "ScatterConnectedByLinesWithDataMarker",
            ChartType::ScatterConnectedByLinesWithDataMarker,
        ),
        (
            "ScatterConnectedByLinesWithoutDataMarker",
            ChartType::ScatterConnectedByLinesWithoutDataMarker,
        ),
        ("Stock", ChartType::Stock),
        ("StockHighLowClose", ChartType::StockHighLowClose),
        ("StockOpenHighLowClose", ChartType::StockOpenHighLowClose),
        (
            "StockVolumeHighLowClose",
            ChartType::StockVolumeHighLowClose,
        ),
        (
            "StockVolumeOpenHighLowClose",
            ChartType::StockVolumeOpenHighLowClose,
        ),
        ("Surface3D", ChartType::Surface3D),
        ("SurfaceWireframe3D", ChartType::SurfaceWireframe3D),
        ("Contour", ChartType::Contour),
        ("SurfaceContour", ChartType::SurfaceContour),
        (
            "SurfaceContourWireframe",
            ChartType::SurfaceContourWireframe,
        ),
        ("BoxAndWhisker", ChartType::BoxAndWhisker),
        ("BoxWhisker", ChartType::BoxWhisker),
        ("Funnel", ChartType::Funnel),
        ("ParetoLine", ChartType::ParetoLine),
        ("Sunburst", ChartType::Sunburst),
        ("Treemap", ChartType::Treemap),
        ("Waterfall", ChartType::Waterfall),
        ("Histogram", ChartType::Histogram),
        ("Map", ChartType::Map),
    ]
}

fn chart_body_xml(chart_type: &ChartType, escaped_range: &str) -> Result<String, CellsError> {
    Ok(match chart_type {
        ChartType::Area => area_chart_xml(escaped_range, "standard", false),
        ChartType::AreaStacked => area_chart_xml(escaped_range, "stacked", false),
        ChartType::Area100PercentStacked => area_chart_xml(escaped_range, "percentStacked", false),
        ChartType::Area3D => area_chart_xml(escaped_range, "standard", true),
        ChartType::Area3DStacked => area_chart_xml(escaped_range, "stacked", true),
        ChartType::Area3D100PercentStacked => area_chart_xml(escaped_range, "percentStacked", true),
        ChartType::Bar => bar_chart_xml(escaped_range, "bar", "clustered", false, None),
        ChartType::BarStacked => bar_chart_xml(escaped_range, "bar", "stacked", false, None),
        ChartType::Bar100PercentStacked => {
            bar_chart_xml(escaped_range, "bar", "percentStacked", false, None)
        }
        ChartType::Bar3D | ChartType::Bar3DClustered => {
            bar_chart_xml(escaped_range, "bar", "clustered", true, None)
        }
        ChartType::Bar3DStacked => bar_chart_xml(escaped_range, "bar", "stacked", true, None),
        ChartType::Bar3D100PercentStacked => {
            bar_chart_xml(escaped_range, "bar", "percentStacked", true, None)
        }
        ChartType::Bubble => bubble_chart_xml(escaped_range, false),
        ChartType::Bubble3D => bubble_chart_xml(escaped_range, true),
        ChartType::Column => column_chart_xml(escaped_range, "clustered"),
        ChartType::ColumnStacked => column_chart_xml(escaped_range, "stacked"),
        ChartType::Column100PercentStacked => column_chart_xml(escaped_range, "percentStacked"),
        ChartType::Column3D => column_chart_3d_xml(escaped_range, "standard", true),
        ChartType::Column3DClustered => column_chart_3d_xml(escaped_range, "clustered", false),
        ChartType::Column3DStacked => column_chart_3d_xml(escaped_range, "stacked", false),
        ChartType::Column3D100PercentStacked => {
            column_chart_3d_xml(escaped_range, "percentStacked", false)
        }
        ChartType::Cone => bar_chart_xml(escaped_range, "col", "clustered", false, Some("cone")),
        ChartType::ConeStacked => {
            bar_chart_xml(escaped_range, "col", "stacked", false, Some("cone"))
        }
        ChartType::Cone100PercentStacked => {
            bar_chart_xml(escaped_range, "col", "percentStacked", false, Some("cone"))
        }
        ChartType::ConicalBar => {
            bar_chart_xml(escaped_range, "bar", "clustered", false, Some("coneToMax"))
        }
        ChartType::ConicalBarStacked => {
            bar_chart_xml(escaped_range, "bar", "stacked", false, Some("coneToMax"))
        }
        ChartType::ConicalBar100PercentStacked => bar_chart_xml(
            escaped_range,
            "bar",
            "percentStacked",
            false,
            Some("coneToMax"),
        ),
        ChartType::ConicalColumn3D => {
            bar_chart_xml(escaped_range, "col", "clustered", true, Some("cone"))
        }
        ChartType::Cylinder => {
            bar_chart_xml(escaped_range, "col", "clustered", false, Some("cylinder"))
        }
        ChartType::CylinderStacked => {
            bar_chart_xml(escaped_range, "col", "stacked", false, Some("cylinder"))
        }
        ChartType::Cylinder100PercentStacked => bar_chart_xml(
            escaped_range,
            "col",
            "percentStacked",
            false,
            Some("cylinder"),
        ),
        ChartType::CylindricalBar => {
            bar_chart_xml(escaped_range, "bar", "clustered", false, Some("cylinder"))
        }
        ChartType::CylindricalBarStacked => {
            bar_chart_xml(escaped_range, "bar", "stacked", false, Some("cylinder"))
        }
        ChartType::CylindricalBar100PercentStacked => bar_chart_xml(
            escaped_range,
            "bar",
            "percentStacked",
            false,
            Some("cylinder"),
        ),
        ChartType::CylindricalColumn3D => {
            bar_chart_xml(escaped_range, "col", "clustered", true, Some("cylinder"))
        }
        ChartType::Doughnut => doughnut_chart_xml(escaped_range, false),
        ChartType::DoughnutExploded => doughnut_chart_xml(escaped_range, true),
        ChartType::Line => line_chart_xml(escaped_range, "standard", false, false),
        ChartType::LineStacked => line_chart_xml(escaped_range, "stacked", false, false),
        ChartType::Line100PercentStacked => {
            line_chart_xml(escaped_range, "percentStacked", false, false)
        }
        ChartType::LineWithDataMarkers => line_chart_xml(escaped_range, "standard", true, false),
        ChartType::LineStackedWithDataMarkers => {
            line_chart_xml(escaped_range, "stacked", true, false)
        }
        ChartType::Line100PercentStackedWithDataMarkers => {
            line_chart_xml(escaped_range, "percentStacked", true, false)
        }
        ChartType::Line3D => line_chart_xml(escaped_range, "standard", false, true),
        ChartType::Pie => pie_chart_xml(escaped_range, false, false),
        ChartType::Pie3D => pie_chart_xml(escaped_range, false, true),
        ChartType::PiePie => of_pie_chart_xml(escaped_range, "pie"),
        ChartType::PieExploded => pie_chart_xml(escaped_range, true, false),
        ChartType::Pie3DExploded => pie_chart_xml(escaped_range, true, true),
        ChartType::PieBar => of_pie_chart_xml(escaped_range, "bar"),
        ChartType::Pyramid => {
            bar_chart_xml(escaped_range, "col", "clustered", false, Some("pyramid"))
        }
        ChartType::PyramidStacked => {
            bar_chart_xml(escaped_range, "col", "stacked", false, Some("pyramid"))
        }
        ChartType::Pyramid100PercentStacked => bar_chart_xml(
            escaped_range,
            "col",
            "percentStacked",
            false,
            Some("pyramid"),
        ),
        ChartType::PyramidBar => bar_chart_xml(
            escaped_range,
            "bar",
            "clustered",
            false,
            Some("pyramidToMax"),
        ),
        ChartType::PyramidBarStacked => {
            bar_chart_xml(escaped_range, "bar", "stacked", false, Some("pyramidToMax"))
        }
        ChartType::PyramidBar100PercentStacked => bar_chart_xml(
            escaped_range,
            "bar",
            "percentStacked",
            false,
            Some("pyramidToMax"),
        ),
        ChartType::PyramidColumn3D => {
            bar_chart_xml(escaped_range, "col", "clustered", true, Some("pyramid"))
        }
        ChartType::Radar => radar_chart_xml(escaped_range, "standard"),
        ChartType::RadarWithDataMarkers => radar_chart_xml(escaped_range, "marker"),
        ChartType::RadarFilled => radar_chart_xml(escaped_range, "filled"),
        ChartType::Scatter => scatter_chart_xml(escaped_range, "marker"),
        ChartType::ScatterConnectedByCurvesWithDataMarker => {
            scatter_chart_xml(escaped_range, "smoothMarker")
        }
        ChartType::ScatterConnectedByCurvesWithoutDataMarker => {
            scatter_chart_xml(escaped_range, "smooth")
        }
        ChartType::ScatterConnectedByLinesWithDataMarker => {
            scatter_chart_xml(escaped_range, "lineMarker")
        }
        ChartType::ScatterConnectedByLinesWithoutDataMarker => {
            scatter_chart_xml(escaped_range, "line")
        }
        ChartType::Stock | ChartType::StockHighLowClose | ChartType::StockVolumeHighLowClose => {
            stock_chart_xml(escaped_range, 3)
        }
        ChartType::StockOpenHighLowClose | ChartType::StockVolumeOpenHighLowClose => {
            stock_chart_xml(escaped_range, 4)
        }
        ChartType::Surface3D => surface_chart_xml(escaped_range, true, false),
        ChartType::SurfaceWireframe3D => surface_chart_xml(escaped_range, true, true),
        ChartType::Contour | ChartType::SurfaceContour => {
            surface_chart_xml(escaped_range, false, false)
        }
        ChartType::SurfaceContourWireframe => surface_chart_xml(escaped_range, false, true),
        ChartType::BoxAndWhisker | ChartType::BoxWhisker => {
            line_chart_xml(escaped_range, "standard", false, false)
        }
        ChartType::Funnel => bar_chart_xml(escaped_range, "bar", "stacked", false, None),
        ChartType::ParetoLine => line_chart_xml(escaped_range, "standard", false, false),
        ChartType::Sunburst => doughnut_chart_xml(escaped_range, false),
        ChartType::Treemap => area_chart_xml(escaped_range, "standard", false),
        ChartType::Waterfall => bar_chart_xml(escaped_range, "col", "standard", false, None),
        ChartType::Histogram => bar_chart_xml(escaped_range, "col", "clustered", false, None),
        ChartType::Map => area_chart_xml(escaped_range, "standard", false),
        ChartType::Unknown => {
            return Err(CellsError::InvalidInput(
                "Unsupported chart type for live API.".to_string(),
            ));
        }
    })
}

#[derive(Debug)]
struct ColumnChartSeries {
    series_name_formula: String,
    series_name_cache: String,
    category_formula: String,
    category_points_xml: String,
    value_formula: String,
    value_points_xml: String,
}

enum ColumnVariantKind {
    TwoD {
        grouping: &'static str,
        overlap: Option<&'static str>,
    },
    ThreeD {
        grouping: &'static str,
        include_series_axis: bool,
    },
}

fn build_default_clustered_column_chart_package(
    worksheet: &Worksheet,
    data_range: &str,
    chart_title: &str,
) -> Result<Option<BuiltChartPackage>, CellsError> {
    let Some((sheet_name, range)) = split_sheet_qualified_range(data_range)? else {
        return Ok(None);
    };
    let row_count = range.end.row - range.start.row + 1;
    let column_count = range.end.column - range.start.column + 1;
    if row_count < 2 || column_count < 2 {
        return Ok(None);
    }

    let series = build_column_chart_series_from_table(worksheet, &sheet_name, range);
    if series.is_empty() {
        return Ok(None);
    }

    Ok(Some(BuiltChartPackage {
        raw_xml: default_clustered_column_chart_xml(chart_title, &series),
        related_parts: default_clustered_column_related_parts(),
    }))
}

fn build_default_column_variant_chart_package(
    worksheet: &Worksheet,
    data_range: &str,
    chart_title: &str,
    kind: ColumnVariantKind,
) -> Result<Option<BuiltChartPackage>, CellsError> {
    let Some((sheet_name, range)) = split_sheet_qualified_range(data_range)? else {
        return Ok(None);
    };
    let row_count = range.end.row - range.start.row + 1;
    let column_count = range.end.column - range.start.column + 1;
    if row_count < 2 || column_count < 2 {
        return Ok(None);
    }

    let series = build_column_variant_series_from_table(worksheet, &sheet_name, range);
    if series.is_empty() {
        return Ok(None);
    }

    let raw_xml = match kind {
        ColumnVariantKind::TwoD { grouping, overlap } => {
            default_column_variant_2d_chart_xml(chart_title, &series, grouping, overlap)
        }
        ColumnVariantKind::ThreeD {
            grouping,
            include_series_axis,
        } => {
            default_column_variant_3d_chart_xml(chart_title, &series, grouping, include_series_axis)
        }
    };
    Ok(Some(BuiltChartPackage {
        raw_xml,
        related_parts: default_clustered_column_related_parts(),
    }))
}

fn build_column_chart_series_from_table(
    worksheet: &Worksheet,
    sheet_name: &str,
    range: CellRange,
) -> Vec<ColumnChartSeries> {
    let category_range = CellRange {
        start: CellRef {
            row: range.start.row,
            column: range.start.column + 1,
        },
        end: CellRef {
            row: range.start.row,
            column: range.end.column,
        },
    };
    let category_formula = qualified_range_formula(sheet_name, category_range);
    let category_points_xml = string_cache_points_xml(
        worksheet,
        category_range.start.row,
        category_range.start.column,
        category_range.end.column,
    );

    let mut series = Vec::new();
    for row in (range.start.row + 1)..=range.end.row {
        let value_range = CellRange {
            start: CellRef {
                row,
                column: range.start.column + 1,
            },
            end: CellRef {
                row,
                column: range.end.column,
            },
        };
        series.push(ColumnChartSeries {
            series_name_formula: qualified_cell_formula(sheet_name, row, range.start.column),
            series_name_cache: chart_text_for_cell(
                worksheet.get_cell_value(row, range.start.column),
            ),
            category_formula: category_formula.clone(),
            category_points_xml: category_points_xml.clone(),
            value_formula: qualified_range_formula(sheet_name, value_range),
            value_points_xml: number_cache_points_xml(
                worksheet,
                row,
                value_range.start.column,
                value_range.end.column,
            ),
        });
    }
    series
}

fn build_column_variant_series_from_table(
    worksheet: &Worksheet,
    sheet_name: &str,
    range: CellRange,
) -> Vec<ColumnChartSeries> {
    let category_range = CellRange {
        start: CellRef {
            row: range.start.row + 1,
            column: range.start.column,
        },
        end: CellRef {
            row: range.end.row,
            column: range.start.column,
        },
    };
    let category_formula = qualified_range_formula(sheet_name, category_range);
    let category_points_xml = numeric_cache_vertical_points_xml(
        worksheet,
        category_range.start.row,
        category_range.end.row,
        category_range.start.column,
    );

    let mut series = Vec::new();
    for column in (range.start.column + 1)..=range.end.column {
        let value_range = CellRange {
            start: CellRef {
                row: range.start.row + 1,
                column,
            },
            end: CellRef {
                row: range.end.row,
                column,
            },
        };
        series.push(ColumnChartSeries {
            series_name_formula: qualified_cell_formula(sheet_name, range.start.row, column),
            series_name_cache: chart_text_for_cell(
                worksheet.get_cell_value(range.start.row, column),
            ),
            category_formula: category_formula.clone(),
            category_points_xml: category_points_xml.clone(),
            value_formula: qualified_range_formula(sheet_name, value_range),
            value_points_xml: numeric_cache_vertical_points_xml(
                worksheet,
                value_range.start.row,
                value_range.end.row,
                column,
            ),
        });
    }
    series
}

fn default_clustered_column_chart_xml(chart_title: &str, series: &[ColumnChartSeries]) -> String {
    let mut series_xml = String::new();
    for (index, item) in series.iter().enumerate() {
        let accent_index = (index % 6) + 1;
        series_xml.push_str(&format!(
            r#"<c:ser><c:idx val="{index}"/><c:order val="{index}"/><c:tx><c:strRef><c:f>{}</c:f><c:strCache><c:ptCount val="1"/><c:pt idx="0"><c:v>{}</c:v></c:pt></c:strCache></c:strRef></c:tx><c:spPr><a:solidFill><a:schemeClr val="accent{}"/></a:solidFill><a:ln><a:noFill/></a:ln><a:effectLst/></c:spPr><c:invertIfNegative val="0"/><c:cat><c:strRef><c:f>{}</c:f>{}</c:strRef></c:cat><c:val><c:numRef><c:f>{}</c:f>{}</c:numRef></c:val></c:ser>"#,
            item.series_name_formula,
            item.series_name_cache,
            accent_index,
            item.category_formula,
            item.category_points_xml,
            item.value_formula,
            item.value_points_xml,
        ));
    }

    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:c16r2="http://schemas.microsoft.com/office/drawing/2015/06/chart"><c:date1904 val="0"/><c:lang val="en-US"/><c:roundedCorners val="0"/><mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006"><mc:Choice Requires="c14" xmlns:c14="http://schemas.microsoft.com/office/drawing/2007/8/2/chart"><c14:style val="102"/></mc:Choice><mc:Fallback><c:style val="2"/></mc:Fallback></mc:AlternateContent><c:chart>{}<c:autoTitleDeleted val="0"/><c:plotArea><c:layout/><c:barChart><c:barDir val="col"/><c:grouping val="clustered"/><c:varyColors val="0"/>{series_xml}<c:dLbls><c:showLegendKey val="0"/><c:showVal val="0"/><c:showCatName val="0"/><c:showSerName val="0"/><c:showPercent val="0"/><c:showBubbleSize val="0"/></c:dLbls><c:gapWidth val="219"/><c:overlap val="-27"/><c:axId val="264580144"/><c:axId val="240710224"/></c:barChart><c:catAx><c:axId val="264580144"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="b"/><c:numFmt formatCode="General" sourceLinked="1"/><c:majorTickMark val="none"/><c:minorTickMark val="none"/><c:tickLblPos val="nextTo"/><c:spPr><a:noFill/><a:ln w="9525" cap="flat" cmpd="sng" algn="ctr"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="15000"/><a:lumOff val="85000"/></a:schemeClr></a:solidFill><a:round/></a:ln><a:effectLst/></c:spPr><c:txPr><a:bodyPr rot="-60000000" spcFirstLastPara="1" vertOverflow="ellipsis" vert="horz" wrap="square" anchor="ctr" anchorCtr="1"/><a:lstStyle/><a:p><a:pPr><a:defRPr sz="900" b="0" i="0" u="none" strike="noStrike" kern="1200" baseline="0"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="65000"/><a:lumOff val="35000"/></a:schemeClr></a:solidFill><a:latin typeface="+mn-lt"/><a:ea typeface="+mn-ea"/><a:cs typeface="+mn-cs"/></a:defRPr></a:pPr><a:endParaRPr lang="zh-CN"/></a:p></c:txPr><c:crossAx val="240710224"/><c:crosses val="autoZero"/><c:auto val="1"/><c:lblAlgn val="ctr"/><c:lblOffset val="100"/><c:noMultiLvlLbl val="0"/></c:catAx><c:valAx><c:axId val="240710224"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="l"/><c:majorGridlines><c:spPr><a:ln w="9525" cap="flat" cmpd="sng" algn="ctr"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="15000"/><a:lumOff val="85000"/></a:schemeClr></a:solidFill><a:round/></a:ln><a:effectLst/></c:spPr></c:majorGridlines><c:numFmt formatCode="General" sourceLinked="1"/><c:majorTickMark val="none"/><c:minorTickMark val="none"/><c:tickLblPos val="nextTo"/><c:spPr><a:noFill/><a:ln><a:noFill/></a:ln><a:effectLst/></c:spPr><c:txPr><a:bodyPr rot="-60000000" spcFirstLastPara="1" vertOverflow="ellipsis" vert="horz" wrap="square" anchor="ctr" anchorCtr="1"/><a:lstStyle/><a:p><a:pPr><a:defRPr sz="900" b="0" i="0" u="none" strike="noStrike" kern="1200" baseline="0"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="65000"/><a:lumOff val="35000"/></a:schemeClr></a:solidFill><a:latin typeface="+mn-lt"/><a:ea typeface="+mn-ea"/><a:cs typeface="+mn-cs"/></a:defRPr></a:pPr><a:endParaRPr lang="zh-CN"/></a:p></c:txPr><c:crossAx val="264580144"/><c:crosses val="autoZero"/><c:crossBetween val="between"/></c:valAx><c:spPr><a:noFill/><a:ln><a:noFill/></a:ln><a:effectLst/></c:spPr></c:plotArea><c:legend><c:legendPos val="b"/><c:overlay val="0"/><c:spPr><a:noFill/><a:ln><a:noFill/></a:ln><a:effectLst/></c:spPr><c:txPr><a:bodyPr rot="0" spcFirstLastPara="1" vertOverflow="ellipsis" vert="horz" wrap="square" anchor="ctr" anchorCtr="1"/><a:lstStyle/><a:p><a:pPr><a:defRPr sz="900" b="0" i="0" u="none" strike="noStrike" kern="1200" baseline="0"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="65000"/><a:lumOff val="35000"/></a:schemeClr></a:solidFill><a:latin typeface="+mn-lt"/><a:ea typeface="+mn-ea"/><a:cs typeface="+mn-cs"/></a:defRPr></a:pPr><a:endParaRPr lang="zh-CN"/></a:p></c:txPr></c:legend><c:plotVisOnly val="1"/><c:dispBlanksAs val="gap"/><c:showDLblsOverMax val="0"/></c:chart><c:spPr><a:solidFill><a:schemeClr val="bg1"/></a:solidFill><a:ln w="9525" cap="flat" cmpd="sng" algn="ctr"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="15000"/><a:lumOff val="85000"/></a:schemeClr></a:solidFill><a:round/></a:ln><a:effectLst/></c:spPr><c:txPr><a:bodyPr/><a:lstStyle/><a:p><a:pPr><a:defRPr/></a:pPr><a:endParaRPr lang="zh-CN"/></a:p></c:txPr><c:printSettings><c:headerFooter/><c:pageMargins b="0.75" l="0.7" r="0.7" t="0.75" header="0.3" footer="0.3"/><c:pageSetup/></c:printSettings></c:chartSpace>"#,
        simple_chart_title_xml(chart_title),
    )
}

fn default_column_variant_2d_chart_xml(
    chart_title: &str,
    series: &[ColumnChartSeries],
    grouping: &str,
    overlap: Option<&str>,
) -> String {
    let overlap_xml = overlap
        .map(|value| format!(r#"<c:overlap val="{value}"/>"#))
        .unwrap_or_default();
    let series_xml = default_series_xml(series);
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:c16r2="http://schemas.microsoft.com/office/drawing/2015/06/chart"><c:date1904 val="0"/><c:lang val="en-US"/><c:roundedCorners val="0"/><mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006"><mc:Choice Requires="c14" xmlns:c14="http://schemas.microsoft.com/office/drawing/2007/8/2/chart"><c14:style val="102"/></mc:Choice><mc:Fallback><c:style val="2"/></mc:Fallback></mc:AlternateContent><c:chart>{}<c:autoTitleDeleted val="0"/><c:plotArea><c:layout/><c:barChart><c:barDir val="col"/><c:grouping val="{grouping}"/><c:varyColors val="0"/>{series_xml}<c:dLbls><c:showLegendKey val="0"/><c:showVal val="0"/><c:showCatName val="0"/><c:showSerName val="0"/><c:showPercent val="0"/><c:showBubbleSize val="0"/></c:dLbls><c:gapWidth val="150"/>{overlap_xml}<c:axId val="682352208"/><c:axId val="682352688"/></c:barChart><c:dateAx><c:axId val="682352208"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="b"/><c:numFmt formatCode="General" sourceLinked="1"/><c:majorTickMark val="out"/><c:minorTickMark val="none"/><c:tickLblPos val="nextTo"/><c:spPr><a:noFill/><a:ln w="9525" cap="flat" cmpd="sng" algn="ctr"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="15000"/><a:lumOff val="85000"/></a:schemeClr></a:solidFill><a:round/></a:ln><a:effectLst/></c:spPr><c:txPr><a:bodyPr rot="-60000000" spcFirstLastPara="1" vertOverflow="ellipsis" vert="horz" wrap="square" anchor="ctr" anchorCtr="1"/><a:lstStyle/><a:p><a:pPr><a:defRPr sz="900" b="0" i="0" u="none" strike="noStrike" kern="1200" baseline="0"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="65000"/><a:lumOff val="35000"/></a:schemeClr></a:solidFill><a:latin typeface="+mn-lt"/><a:ea typeface="+mn-ea"/><a:cs typeface="+mn-cs"/></a:defRPr></a:pPr><a:endParaRPr lang="zh-CN"/></a:p></c:txPr><c:crossAx val="682352688"/><c:crosses val="autoZero"/><c:auto val="1"/><c:lblOffset val="100"/><c:baseTimeUnit val="months"/></c:dateAx><c:valAx><c:axId val="682352688"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="l"/><c:majorGridlines><c:spPr><a:ln w="9525" cap="flat" cmpd="sng" algn="ctr"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="15000"/><a:lumOff val="85000"/></a:schemeClr></a:solidFill><a:round/></a:ln><a:effectLst/></c:spPr></c:majorGridlines><c:numFmt formatCode="General" sourceLinked="1"/><c:majorTickMark val="none"/><c:minorTickMark val="none"/><c:tickLblPos val="nextTo"/><c:spPr><a:noFill/><a:ln><a:noFill/></a:ln><a:effectLst/></c:spPr><c:txPr><a:bodyPr rot="-60000000" spcFirstLastPara="1" vertOverflow="ellipsis" vert="horz" wrap="square" anchor="ctr" anchorCtr="1"/><a:lstStyle/><a:p><a:pPr><a:defRPr sz="900" b="0" i="0" u="none" strike="noStrike" kern="1200" baseline="0"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="65000"/><a:lumOff val="35000"/></a:schemeClr></a:solidFill><a:latin typeface="+mn-lt"/><a:ea typeface="+mn-ea"/><a:cs typeface="+mn-cs"/></a:defRPr></a:pPr><a:endParaRPr lang="zh-CN"/></a:p></c:txPr><c:crossAx val="682352208"/><c:crosses val="autoZero"/><c:crossBetween val="between"/></c:valAx><c:spPr><a:noFill/><a:ln><a:noFill/></a:ln><a:effectLst/></c:spPr></c:plotArea><c:legend><c:legendPos val="b"/><c:overlay val="0"/><c:spPr><a:noFill/><a:ln><a:noFill/></a:ln><a:effectLst/></c:spPr><c:txPr><a:bodyPr rot="0" spcFirstLastPara="1" vertOverflow="ellipsis" vert="horz" wrap="square" anchor="ctr" anchorCtr="1"/><a:lstStyle/><a:p><a:pPr><a:defRPr sz="900" b="0" i="0" u="none" strike="noStrike" kern="1200" baseline="0"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="65000"/><a:lumOff val="35000"/></a:schemeClr></a:solidFill><a:latin typeface="+mn-lt"/><a:ea typeface="+mn-ea"/><a:cs typeface="+mn-cs"/></a:defRPr></a:pPr><a:endParaRPr lang="zh-CN"/></a:p></c:txPr></c:legend><c:plotVisOnly val="1"/><c:dispBlanksAs val="zero"/><c:showDLblsOverMax val="0"/></c:chart><c:spPr><a:solidFill><a:schemeClr val="bg1"/></a:solidFill><a:ln w="9525" cap="flat" cmpd="sng" algn="ctr"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="15000"/><a:lumOff val="85000"/></a:schemeClr></a:solidFill><a:round/></a:ln><a:effectLst/></c:spPr><c:txPr><a:bodyPr/><a:lstStyle/><a:p><a:pPr><a:defRPr/></a:pPr><a:endParaRPr lang="zh-CN"/></a:p></c:txPr><c:printSettings><c:headerFooter/><c:pageMargins b="0.75" l="0.7" r="0.7" t="0.75" header="0.3" footer="0.3"/><c:pageSetup/></c:printSettings></c:chartSpace>"#,
        simple_chart_title_xml(chart_title),
    )
}

fn default_column_variant_3d_chart_xml(
    chart_title: &str,
    series: &[ColumnChartSeries],
    grouping: &str,
    include_series_axis: bool,
) -> String {
    let ser_ax_xml = if include_series_axis {
        r#"<c:serAx><c:axId val="941256512"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="b"/><c:majorTickMark val="out"/><c:minorTickMark val="none"/><c:tickLblPos val="nextTo"/><c:spPr><a:noFill/><a:ln><a:noFill/></a:ln><a:effectLst/></c:spPr><c:txPr><a:bodyPr rot="-60000000" spcFirstLastPara="1" vertOverflow="ellipsis" vert="horz" wrap="square" anchor="ctr" anchorCtr="1"/><a:lstStyle/><a:p><a:pPr><a:defRPr sz="900" b="0" i="0" u="none" strike="noStrike" kern="1200" baseline="0"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="65000"/><a:lumOff val="35000"/></a:schemeClr></a:solidFill><a:latin typeface="+mn-lt"/><a:ea typeface="+mn-ea"/><a:cs typeface="+mn-cs"/></a:defRPr></a:pPr><a:endParaRPr lang="zh-CN"/></a:p></c:txPr><c:crossAx val="682352688"/></c:serAx>"#
    } else {
        ""
    };
    let series_axis_id = if include_series_axis {
        "941256512"
    } else {
        "0"
    };
    let series_xml = default_series_xml(series);
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:c16r2="http://schemas.microsoft.com/office/drawing/2015/06/chart"><c:date1904 val="0"/><c:lang val="en-US"/><c:roundedCorners val="0"/><mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006"><mc:Choice Requires="c14" xmlns:c14="http://schemas.microsoft.com/office/drawing/2007/8/2/chart"><c14:style val="102"/></mc:Choice><mc:Fallback><c:style val="2"/></mc:Fallback></mc:AlternateContent><c:chart>{}<c:autoTitleDeleted val="0"/><c:view3D><c:rotX val="15"/><c:rotY val="20"/><c:rAngAx val="0"/></c:view3D><c:floor><c:thickness val="0"/><c:spPr><a:noFill/><a:ln><a:noFill/></a:ln><a:effectLst/><a:sp3d/></c:spPr></c:floor><c:sideWall><c:thickness val="0"/><c:spPr><a:noFill/><a:ln><a:noFill/></a:ln><a:effectLst/><a:sp3d/></c:spPr></c:sideWall><c:backWall><c:thickness val="0"/><c:spPr><a:noFill/><a:ln><a:noFill/></a:ln><a:effectLst/><a:sp3d/></c:spPr></c:backWall><c:plotArea><c:layout/><c:bar3DChart><c:barDir val="col"/><c:grouping val="{grouping}"/><c:varyColors val="0"/>{series_xml}<c:dLbls><c:showLegendKey val="0"/><c:showVal val="0"/><c:showCatName val="0"/><c:showSerName val="0"/><c:showPercent val="0"/><c:showBubbleSize val="0"/></c:dLbls><c:gapWidth val="150"/><c:shape val="box"/><c:axId val="682352208"/><c:axId val="682352688"/><c:axId val="{series_axis_id}"/></c:bar3DChart><c:dateAx><c:axId val="682352208"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="b"/><c:numFmt formatCode="General" sourceLinked="1"/><c:majorTickMark val="out"/><c:minorTickMark val="none"/><c:tickLblPos val="nextTo"/><c:spPr><a:noFill/><a:ln w="9525" cap="flat" cmpd="sng" algn="ctr"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="15000"/><a:lumOff val="85000"/></a:schemeClr></a:solidFill><a:round/></a:ln><a:effectLst/></c:spPr><c:txPr><a:bodyPr rot="-60000000" spcFirstLastPara="1" vertOverflow="ellipsis" vert="horz" wrap="square" anchor="ctr" anchorCtr="1"/><a:lstStyle/><a:p><a:pPr><a:defRPr sz="900" b="0" i="0" u="none" strike="noStrike" kern="1200" baseline="0"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="65000"/><a:lumOff val="35000"/></a:schemeClr></a:solidFill><a:latin typeface="+mn-lt"/><a:ea typeface="+mn-ea"/><a:cs typeface="+mn-cs"/></a:defRPr></a:pPr><a:endParaRPr lang="zh-CN"/></a:p></c:txPr><c:crossAx val="682352688"/><c:crosses val="autoZero"/><c:auto val="1"/><c:lblOffset val="100"/><c:baseTimeUnit val="months"/></c:dateAx><c:valAx><c:axId val="682352688"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="l"/><c:majorGridlines><c:spPr><a:ln w="9525" cap="flat" cmpd="sng" algn="ctr"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="15000"/><a:lumOff val="85000"/></a:schemeClr></a:solidFill><a:round/></a:ln><a:effectLst/></c:spPr></c:majorGridlines><c:numFmt formatCode="General" sourceLinked="1"/><c:majorTickMark val="none"/><c:minorTickMark val="none"/><c:tickLblPos val="nextTo"/><c:spPr><a:noFill/><a:ln><a:noFill/></a:ln><a:effectLst/></c:spPr><c:txPr><a:bodyPr rot="-60000000" spcFirstLastPara="1" vertOverflow="ellipsis" vert="horz" wrap="square" anchor="ctr" anchorCtr="1"/><a:lstStyle/><a:p><a:pPr><a:defRPr sz="900" b="0" i="0" u="none" strike="noStrike" kern="1200" baseline="0"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="65000"/><a:lumOff val="35000"/></a:schemeClr></a:solidFill><a:latin typeface="+mn-lt"/><a:ea typeface="+mn-ea"/><a:cs typeface="+mn-cs"/></a:defRPr></a:pPr><a:endParaRPr lang="zh-CN"/></a:p></c:txPr><c:crossAx val="682352208"/><c:crosses val="autoZero"/><c:crossBetween val="between"/></c:valAx>{ser_ax_xml}<c:spPr><a:noFill/><a:ln><a:noFill/></a:ln><a:effectLst/></c:spPr></c:plotArea><c:legend><c:legendPos val="b"/><c:overlay val="0"/><c:spPr><a:noFill/><a:ln><a:noFill/></a:ln><a:effectLst/></c:spPr><c:txPr><a:bodyPr rot="0" spcFirstLastPara="1" vertOverflow="ellipsis" vert="horz" wrap="square" anchor="ctr" anchorCtr="1"/><a:lstStyle/><a:p><a:pPr><a:defRPr sz="900" b="0" i="0" u="none" strike="noStrike" kern="1200" baseline="0"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="65000"/><a:lumOff val="35000"/></a:schemeClr></a:solidFill><a:latin typeface="+mn-lt"/><a:ea typeface="+mn-ea"/><a:cs typeface="+mn-cs"/></a:defRPr></a:pPr><a:endParaRPr lang="zh-CN"/></a:p></c:txPr></c:legend><c:plotVisOnly val="1"/><c:dispBlanksAs val="zero"/><c:showDLblsOverMax val="0"/></c:chart><c:spPr><a:solidFill><a:schemeClr val="bg1"/></a:solidFill><a:ln w="9525" cap="flat" cmpd="sng" algn="ctr"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="15000"/><a:lumOff val="85000"/></a:schemeClr></a:solidFill><a:round/></a:ln><a:effectLst/></c:spPr><c:txPr><a:bodyPr/><a:lstStyle/><a:p><a:pPr><a:defRPr/></a:pPr><a:endParaRPr lang="zh-CN"/></a:p></c:txPr><c:printSettings><c:headerFooter/><c:pageMargins b="0.75" l="0.7" r="0.7" t="0.75" header="0.3" footer="0.3"/><c:pageSetup/></c:printSettings></c:chartSpace>"#,
        simple_chart_title_xml(chart_title),
    )
}

fn default_series_xml(series: &[ColumnChartSeries]) -> String {
    let mut series_xml = String::new();
    for (index, item) in series.iter().enumerate() {
        let accent_index = (index % 6) + 1;
        series_xml.push_str(&format!(
            r#"<c:ser><c:idx val="{index}"/><c:order val="{index}"/><c:tx><c:strRef><c:f>{}</c:f><c:strCache><c:ptCount val="1"/><c:pt idx="0"><c:v>{}</c:v></c:pt></c:strCache></c:strRef></c:tx><c:spPr><a:solidFill><a:schemeClr val="accent{}"/></a:solidFill><a:ln><a:noFill/></a:ln><a:effectLst/></c:spPr><c:invertIfNegative val="0"/><c:cat><c:numRef><c:f>{}</c:f>{}</c:numRef></c:cat><c:val><c:numRef><c:f>{}</c:f>{}</c:numRef></c:val></c:ser>"#,
            item.series_name_formula,
            item.series_name_cache,
            accent_index,
            item.category_formula,
            item.category_points_xml,
            item.value_formula,
            item.value_points_xml,
        ));
    }
    series_xml
}

fn default_clustered_column_related_parts() -> Vec<ChartRelatedPart> {
    vec![
        ChartRelatedPart {
            relationship_id: "rId1".to_string(),
            relationship_type: "http://schemas.microsoft.com/office/2011/relationships/chartStyle"
                .to_string(),
            target: "style1.xml".to_string(),
            resolved_path: "xl/charts/style1.xml".to_string(),
            content_type: "application/vnd.ms-office.chartstyle+xml".to_string(),
            raw_data: DEFAULT_CLUSTERED_COLUMN_CHART_STYLE_XML.as_bytes().to_vec(),
        },
        ChartRelatedPart {
            relationship_id: "rId2".to_string(),
            relationship_type:
                "http://schemas.microsoft.com/office/2011/relationships/chartColorStyle".to_string(),
            target: "colors1.xml".to_string(),
            resolved_path: "xl/charts/colors1.xml".to_string(),
            content_type: "application/vnd.ms-office.chartcolorstyle+xml".to_string(),
            raw_data: DEFAULT_CLUSTERED_COLUMN_CHART_COLOR_XML.as_bytes().to_vec(),
        },
    ]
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

fn qualified_cell_formula(sheet_name: &str, row: u32, column: u32) -> String {
    format!("{sheet_name}!${}${}", column_name(column), row + 1)
}

fn qualified_range_formula(sheet_name: &str, range: CellRange) -> String {
    format!(
        "{sheet_name}!${}${}:${}${}",
        column_name(range.start.column),
        range.start.row + 1,
        column_name(range.end.column),
        range.end.row + 1
    )
}

fn column_name(column: u32) -> String {
    let mut index = column + 1;
    let mut characters = Vec::new();
    while index > 0 {
        index -= 1;
        characters.push((b'A' + (index % 26) as u8) as char);
        index /= 26;
    }
    characters.iter().rev().collect()
}

fn string_cache_points_xml(
    worksheet: &Worksheet,
    row: u32,
    start_column: u32,
    end_column: u32,
) -> String {
    let mut points = String::new();
    let mut count = 0u32;
    for column in start_column..=end_column {
        let text = chart_text_for_cell(worksheet.get_cell_value(row, column));
        points.push_str(&format!(r#"<c:pt idx="{count}"><c:v>{text}</c:v></c:pt>"#));
        count += 1;
    }
    format!(r#"<c:strCache><c:ptCount val="{count}"/>{points}</c:strCache>"#)
}

fn number_cache_points_xml(
    worksheet: &Worksheet,
    row: u32,
    start_column: u32,
    end_column: u32,
) -> String {
    let mut points = String::new();
    let mut count = 0u32;
    for column in start_column..=end_column {
        let value = chart_numeric_for_cell(worksheet.get_cell_value(row, column));
        points.push_str(&format!(r#"<c:pt idx="{count}"><c:v>{value}</c:v></c:pt>"#));
        count += 1;
    }
    format!(
        r#"<c:numCache><c:formatCode>General</c:formatCode><c:ptCount val="{count}"/>{points}</c:numCache>"#
    )
}

fn numeric_cache_vertical_points_xml(
    worksheet: &Worksheet,
    start_row: u32,
    end_row: u32,
    column: u32,
) -> String {
    let mut points = String::new();
    let mut count = 0u32;
    for row in start_row..=end_row {
        let value = chart_numeric_for_cell(worksheet.get_cell_value(row, column));
        points.push_str(&format!(r#"<c:pt idx="{count}"><c:v>{value}</c:v></c:pt>"#));
        count += 1;
    }
    format!(
        r#"<c:numCache><c:formatCode>General</c:formatCode><c:ptCount val="{count}"/>{points}</c:numCache>"#
    )
}

fn chart_text_for_cell(value: Option<&CellValue>) -> String {
    match value {
        Some(CellValue::String(text))
        | Some(CellValue::Formula(text))
        | Some(CellValue::Error(text)) => xml_escape(text),
        Some(CellValue::Number(number)) => xml_escape(&number.to_string()),
        Some(CellValue::Bool(boolean)) => {
            if *boolean {
                "TRUE".to_string()
            } else {
                "FALSE".to_string()
            }
        }
        Some(CellValue::DateTime(datetime)) => {
            xml_escape(&excel_serial_from_datetime(*datetime, DateSystem::Windows1900).to_string())
        }
        Some(CellValue::Empty) | None => String::new(),
    }
}

fn chart_numeric_for_cell(value: Option<&CellValue>) -> String {
    match value {
        Some(CellValue::Number(number)) => number.to_string(),
        Some(CellValue::Bool(boolean)) => {
            if *boolean {
                "1".to_string()
            } else {
                "0".to_string()
            }
        }
        Some(CellValue::DateTime(datetime)) => {
            excel_serial_from_datetime(*datetime, DateSystem::Windows1900).to_string()
        }
        Some(CellValue::String(text))
        | Some(CellValue::Formula(text))
        | Some(CellValue::Error(text)) => text.parse::<f64>().unwrap_or(0.0).to_string(),
        Some(CellValue::Empty) | None => "0".to_string(),
    }
}

fn simple_chart_title_xml(chart_title: &str) -> String {
    let escaped_title = xml_escape(chart_title);
    format!(
        r#"<c:title><c:tx><c:rich><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>{escaped_title}</a:t></a:r></a:p></c:rich></c:tx><c:overlay val="0"/></c:title>"#
    )
}

fn bar_chart_xml(
    escaped_range: &str,
    bar_dir: &str,
    grouping: &str,
    is_3d: bool,
    shape: Option<&str>,
) -> String {
    // Cone/cylinder/pyramid shapes are only valid on a 3-D bar chart
    // (CT_Bar3DChart); a 2-D <c:barChart> has no <c:shape> child, so any shaped
    // bar must be emitted as bar3DChart or Excel rejects the part.
    let is_3d = is_3d || shape.is_some();
    let chart_tag = if is_3d { "c:bar3DChart" } else { "c:barChart" };
    let ax_ids = if is_3d {
        r#"<c:axId val="1"/><c:axId val="2"/><c:axId val="3"/>"#
    } else {
        r#"<c:axId val="1"/><c:axId val="2"/>"#
    };
    let shape_xml = shape
        .map(|value| format!(r#"<c:shape val="{value}"/>"#))
        .unwrap_or_default();
    let axes = if is_3d {
        three_d_axes_xml()
    } else {
        two_d_axes_xml()
    };

    format!(
        r#"<{chart_tag}><c:barDir val="{bar_dir}"/><c:grouping val="{grouping}"/><c:varyColors val="0"/><c:ser><c:idx val="0"/><c:order val="0"/><c:val><c:numRef><c:f>{escaped_range}</c:f></c:numRef></c:val></c:ser>{shape_xml}{ax_ids}</{chart_tag}>{axes}"#
    )
}

fn column_chart_xml(escaped_range: &str, grouping: &str) -> String {
    let overlap_xml = if matches!(grouping, "stacked" | "percentStacked") {
        r#"<c:overlap val="100"/>"#
    } else {
        ""
    };

    format!(
        r#"<c:barChart><c:barDir val="col"/><c:grouping val="{grouping}"/><c:varyColors val="0"/><c:ser><c:idx val="0"/><c:order val="0"/><c:val><c:numRef><c:f>{escaped_range}</c:f></c:numRef></c:val></c:ser><c:gapWidth val="150"/>{overlap_xml}<c:axId val="1"/><c:axId val="2"/></c:barChart>{}"#,
        two_d_axes_xml()
    )
}

fn column_chart_3d_xml(escaped_range: &str, grouping: &str, include_series_axis: bool) -> String {
    format!(
        r#"<c:bar3DChart><c:barDir val="col"/><c:grouping val="{grouping}"/><c:varyColors val="0"/><c:ser><c:idx val="0"/><c:order val="0"/><c:val><c:numRef><c:f>{escaped_range}</c:f></c:numRef></c:val></c:ser><c:gapWidth val="150"/><c:shape val="box"/><c:axId val="1"/><c:axId val="2"/><c:axId val="3"/></c:bar3DChart>{}"#,
        column_three_d_axes_xml(include_series_axis)
    )
}

fn line_chart_xml(escaped_range: &str, grouping: &str, with_markers: bool, is_3d: bool) -> String {
    let chart_tag = if is_3d {
        "c:line3DChart"
    } else {
        "c:lineChart"
    };
    let marker_xml = if with_markers && !is_3d {
        r#"<c:marker val="1"/>"#
    } else {
        ""
    };
    let ax_ids = if is_3d {
        r#"<c:axId val="1"/><c:axId val="2"/><c:axId val="3"/>"#
    } else {
        r#"<c:axId val="1"/><c:axId val="2"/>"#
    };
    let axes = if is_3d {
        three_d_axes_xml()
    } else {
        two_d_axes_xml()
    };

    // In CT_LineChart the <c:marker> flag must follow the series, not precede them.
    format!(
        r#"<{chart_tag}><c:grouping val="{grouping}"/><c:varyColors val="0"/><c:ser><c:idx val="0"/><c:order val="0"/><c:val><c:numRef><c:f>{escaped_range}</c:f></c:numRef></c:val></c:ser>{marker_xml}{ax_ids}</{chart_tag}>{axes}"#
    )
}

fn area_chart_xml(escaped_range: &str, grouping: &str, is_3d: bool) -> String {
    let chart_tag = if is_3d {
        "c:area3DChart"
    } else {
        "c:areaChart"
    };
    let ax_ids = if is_3d {
        r#"<c:axId val="1"/><c:axId val="2"/><c:axId val="3"/>"#
    } else {
        r#"<c:axId val="1"/><c:axId val="2"/>"#
    };
    let axes = if is_3d {
        three_d_axes_xml()
    } else {
        two_d_axes_xml()
    };

    format!(
        r#"<{chart_tag}><c:grouping val="{grouping}"/><c:varyColors val="0"/><c:ser><c:idx val="0"/><c:order val="0"/><c:val><c:numRef><c:f>{escaped_range}</c:f></c:numRef></c:val></c:ser>{ax_ids}</{chart_tag}>{axes}"#
    )
}

fn pie_chart_xml(escaped_range: &str, exploded: bool, is_3d: bool) -> String {
    let chart_tag = if is_3d { "c:pie3DChart" } else { "c:pieChart" };
    let explosion_xml = if exploded {
        r#"<c:dPt><c:idx val="0"/><c:explosion val="25"/></c:dPt>"#
    } else {
        ""
    };

    format!(
        r#"<{chart_tag}><c:varyColors val="1"/><c:ser><c:idx val="0"/><c:order val="0"/>{explosion_xml}<c:val><c:numRef><c:f>{escaped_range}</c:f></c:numRef></c:val></c:ser></{chart_tag}>"#
    )
}

fn doughnut_chart_xml(escaped_range: &str, exploded: bool) -> String {
    let explosion_xml = if exploded {
        r#"<c:dPt><c:idx val="0"/><c:explosion val="25"/></c:dPt>"#
    } else {
        ""
    };

    format!(
        r#"<c:doughnutChart><c:varyColors val="1"/><c:ser><c:idx val="0"/><c:order val="0"/>{explosion_xml}<c:val><c:numRef><c:f>{escaped_range}</c:f></c:numRef></c:val></c:ser><c:holeSize val="50"/></c:doughnutChart>"#
    )
}

fn of_pie_chart_xml(escaped_range: &str, of_pie_type: &str) -> String {
    // In CT_OfPieChart <c:gapWidth> must follow the series. <c:splitType> is
    // omitted: its only "auto" default is not a valid ST_SplitType enum value,
    // and Excel itself leaves it unset (relying on the implied default).
    format!(
        r#"<c:ofPieChart><c:ofPieType val="{of_pie_type}"/><c:varyColors val="1"/><c:ser><c:idx val="0"/><c:order val="0"/><c:val><c:numRef><c:f>{escaped_range}</c:f></c:numRef></c:val></c:ser><c:gapWidth val="150"/></c:ofPieChart>"#
    )
}

fn scatter_chart_xml(escaped_range: &str, scatter_style: &str) -> String {
    format!(
        r#"<c:scatterChart><c:scatterStyle val="{scatter_style}"/><c:varyColors val="0"/><c:ser><c:idx val="0"/><c:order val="0"/><c:yVal><c:numRef><c:f>{escaped_range}</c:f></c:numRef></c:yVal></c:ser><c:axId val="1"/><c:axId val="2"/></c:scatterChart><c:valAx><c:axId val="1"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="b"/><c:crossAx val="2"/></c:valAx><c:valAx><c:axId val="2"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="l"/><c:crossAx val="1"/></c:valAx>"#
    )
}

fn radar_chart_xml(escaped_range: &str, radar_style: &str) -> String {
    format!(
        r#"<c:radarChart><c:radarStyle val="{radar_style}"/><c:varyColors val="0"/><c:ser><c:idx val="0"/><c:order val="0"/><c:val><c:numRef><c:f>{escaped_range}</c:f></c:numRef></c:val></c:ser><c:axId val="1"/><c:axId val="2"/></c:radarChart>{}"#,
        two_d_axes_xml()
    )
}

fn bubble_chart_xml(escaped_range: &str, bubble_3d: bool) -> String {
    // Excel drives the 3-D bubble effect from a per-series <c:bubble3D> flag
    // (CT_BubbleSer, right after <c:order>), not a chart-level one. A chart-level
    // bubble3D="1" without a matching series flag makes Excel treat the chart as
    // unreadable, so emit the flag on the series and give it a complete
    // xVal/yVal/bubbleSize triple.
    let series_bubble_3d = if bubble_3d {
        r#"<c:bubble3D val="1"/>"#
    } else {
        ""
    };

    format!(
        r#"<c:bubbleChart><c:varyColors val="0"/><c:ser><c:idx val="0"/><c:order val="0"/><c:xVal><c:numRef><c:f>{escaped_range}</c:f></c:numRef></c:xVal><c:yVal><c:numRef><c:f>{escaped_range}</c:f></c:numRef></c:yVal><c:bubbleSize><c:numRef><c:f>{escaped_range}</c:f></c:numRef></c:bubbleSize>{series_bubble_3d}</c:ser><c:showNegBubbles val="0"/><c:axId val="1"/><c:axId val="2"/></c:bubbleChart><c:valAx><c:axId val="1"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="b"/><c:crossAx val="2"/></c:valAx><c:valAx><c:axId val="2"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="l"/><c:crossAx val="1"/></c:valAx>"#
    )
}

fn stock_chart_xml(escaped_range: &str, series_count: usize) -> String {
    // CT_StockChart requires between 3 and 4 line series; a single-series stock
    // chart is rejected by Excel. Emit the schema-minimum matching series count.
    let mut series = String::new();
    for idx in 0..series_count {
        series.push_str(&format!(
            r#"<c:ser><c:idx val="{idx}"/><c:order val="{idx}"/><c:val><c:numRef><c:f>{escaped_range}</c:f></c:numRef></c:val></c:ser>"#
        ));
    }

    format!(
        r#"<c:stockChart>{series}<c:hiLowLines/><c:axId val="1"/><c:axId val="2"/></c:stockChart>{}"#,
        two_d_axes_xml()
    )
}

fn surface_chart_xml(escaped_range: &str, is_3d: bool, wireframe: bool) -> String {
    let chart_tag = if is_3d {
        "c:surface3DChart"
    } else {
        "c:surfaceChart"
    };
    let wireframe_value = if wireframe { "1" } else { "0" };

    format!(
        r#"<{chart_tag}><c:wireframe val="{wireframe_value}"/><c:ser><c:idx val="0"/><c:order val="0"/><c:val><c:numRef><c:f>{escaped_range}</c:f></c:numRef></c:val></c:ser><c:axId val="1"/><c:axId val="2"/><c:axId val="3"/></{chart_tag}>{}"#,
        three_d_axes_xml()
    )
}

fn two_d_axes_xml() -> &'static str {
    r#"<c:catAx><c:axId val="1"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="b"/><c:crossAx val="2"/></c:catAx><c:valAx><c:axId val="2"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="l"/><c:crossAx val="1"/></c:valAx>"#
}

fn three_d_axes_xml() -> &'static str {
    r#"<c:catAx><c:axId val="1"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="b"/><c:crossAx val="2"/></c:catAx><c:valAx><c:axId val="2"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="l"/><c:crossAx val="1"/></c:valAx><c:serAx><c:axId val="3"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="b"/><c:crossAx val="2"/></c:serAx>"#
}

fn column_three_d_axes_xml(include_series_axis: bool) -> String {
    let mut axes = String::from(
        r#"<c:catAx><c:axId val="1"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="b"/><c:crossAx val="2"/></c:catAx><c:valAx><c:axId val="2"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="l"/><c:crossAx val="1"/></c:valAx>"#,
    );
    if include_series_axis {
        axes.push_str(
            r#"<c:serAx><c:axId val="3"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="b"/><c:crossAx val="2"/></c:serAx>"#,
        );
    }
    axes
}

fn is_3d_chart(chart_type: &ChartType) -> bool {
    matches!(
        chart_type,
        ChartType::Area3D
            | ChartType::Area3DStacked
            | ChartType::Area3D100PercentStacked
            | ChartType::Bar3D
            | ChartType::Bar3DClustered
            | ChartType::Bar3DStacked
            | ChartType::Bar3D100PercentStacked
            | ChartType::Column3D
            | ChartType::Column3DClustered
            | ChartType::Column3DStacked
            | ChartType::Column3D100PercentStacked
            | ChartType::ConicalColumn3D
            | ChartType::CylindricalColumn3D
            | ChartType::Line3D
            | ChartType::Pie3D
            | ChartType::Pie3DExploded
            | ChartType::PyramidColumn3D
            | ChartType::Surface3D
            | ChartType::SurfaceWireframe3D
    )
}
