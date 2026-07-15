#[derive(Default, Clone, PartialEq)]
pub struct XlsxWorkbookPicturesLoader {
}

impl XlsxWorkbookPicturesLoader {
    fn __static_mc_namespace() -> String { "http://schemas.openxmlformats.org/markup-compatibility/2006".to_string() }
    fn __static_chart_ex_graphic_data_uri() -> String { "http://schemas.microsoft.com/office/drawing/2014/chartex".to_string() }
    fn __static_chart_ex_ns() -> String { "http://schemas.microsoft.com/office/drawing/2014/chartex".to_string() }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_pictures(worksheet_model: WorksheetModel, worksheet_root: serde_json::Value, mut archive: ZipArchive, worksheet_uri: String, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String) {
        { };
        { };
        { };
        { };
        let mut drawing_uri: String = Self::find_drawing_uri((archive).clone(), (worksheet_uri).clone());
        if (drawing_uri == String::new()) || drawing_uri.is_empty() {
            return;
        }
        let mut drawing_entry: ZipArchiveEntry = Default::default();
        if false {
            { };
            return;
        }
        let mut drawing_document: XDocument = Default::default();
        let mut drawing_root: serde_json::Value = drawing_document.root;
        if false {
            return;
        }
        let mut image_targets: IReadOnlyDictionary<String, String> = Self::load_drawing_image_targets((archive).clone(), (drawing_uri).clone());
        let mut chart_targets: IReadOnlyDictionary<String, ChartTarget> = Self::load_drawing_chart_targets((archive).clone(), (drawing_uri).clone());
        Self::load_two_cell_anchor_pictures((worksheet_model).clone(), (drawing_root).clone(), (image_targets).clone(), (archive).clone(), (diagnostics).clone(), (options).clone(), (sheet_name).clone());
        Self::load_one_cell_anchor_pictures((worksheet_model).clone(), (drawing_root).clone(), (image_targets).clone(), (archive).clone(), (diagnostics).clone(), (options).clone(), (sheet_name).clone());
        Self::load_shape_images((worksheet_model).clone(), (image_targets).clone(), (archive).clone());
        Self::load_two_cell_anchor_shapes((worksheet_model).clone(), (drawing_root).clone());
        Self::load_one_cell_anchor_shapes((worksheet_model).clone(), (drawing_root).clone());
        Self::load_two_cell_anchor_charts((worksheet_model).clone(), (drawing_root).clone(), (chart_targets).clone(), (archive).clone(), (diagnostics).clone(), (options).clone(), (sheet_name).clone());
        Self::load_one_cell_anchor_charts((worksheet_model).clone(), (drawing_root).clone(), (chart_targets).clone(), (archive).clone(), (diagnostics).clone(), (options).clone(), (sheet_name).clone());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_two_cell_anchor_pictures(worksheet_model: WorksheetModel, drawing_root: serde_json::Value, image_targets: IReadOnlyDictionary<String, String>, mut archive: ZipArchive, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String) {
        // Unsupported statement: ForEachStatement
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_one_cell_anchor_pictures(worksheet_model: WorksheetModel, drawing_root: serde_json::Value, image_targets: IReadOnlyDictionary<String, String>, mut archive: ZipArchive, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String) {
        // Unsupported statement: ForEachStatement
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_shape_images(worksheet_model: WorksheetModel, image_targets: IReadOnlyDictionary<String, String>, mut archive: ZipArchive) {
        { };
        let mut claimed_rids: HashSet<String> = HashSet::<String>::new();
        // Unsupported statement: ForEachStatement
        // Unsupported statement: ForEachStatement
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_two_cell_anchor_shapes(worksheet_model: WorksheetModel, drawing_root: serde_json::Value) {
        // Unsupported statement: ForEachStatement
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_one_cell_anchor_shapes(worksheet_model: WorksheetModel, drawing_root: serde_json::Value) {
        // Unsupported statement: ForEachStatement
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_shape(sp: serde_json::Value, from_el: serde_json::Value, to_el: serde_json::Value) -> ShapeModel {
        let mut model: ShapeModel = ShapeModel::default();
        Self::load_shape_sp_pr_extents((sp).clone(), (model).clone());
        return model;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_one_cell_shape(sp: serde_json::Value, from_el: serde_json::Value, ext_el: serde_json::Value) -> ShapeModel {
        let mut from_col: i32 = Self::parse_anchor_int(Default::default());
        let mut from_row: i32 = Self::parse_anchor_int(Default::default());
        let mut cx: Ref<i64> = Ref::<i64>::default();
        let mut cy: Ref<i64> = Ref::<i64>::default();
        if true {
            let _ = ((String::new()).unwrap_or_else(|| "0".to_string())).parse::<i64>().is_ok();
            let _ = ((String::new()).unwrap_or_else(|| "0".to_string())).parse::<i64>().is_ok();
        }
        let mut col_span: i32 = if cx.value > 0 { ((cx.value / 609600) as i32) + 1 } else { 1 };
        let mut row_span: i32 = if cy.value > 0 { ((cy.value / 190500) as i32) + 1 } else { 1 };
        return ShapeModel::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_connector(cxn_sp: serde_json::Value, from_el: serde_json::Value, to_el: serde_json::Value) -> ShapeModel {
        let mut model: ShapeModel = ShapeModel::default();
        return model;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_one_cell_connector(cxn_sp: serde_json::Value, from_el: serde_json::Value, ext_el: serde_json::Value) -> ShapeModel {
        let mut from_col: i32 = Self::parse_anchor_int(Default::default());
        let mut from_row: i32 = Self::parse_anchor_int(Default::default());
        let mut cx: Ref<i64> = Ref::<i64>::default();
        let mut cy: Ref<i64> = Ref::<i64>::default();
        if true {
            let _ = ((String::new()).unwrap_or_else(|| "0".to_string())).parse::<i64>().is_ok();
            let _ = ((String::new()).unwrap_or_else(|| "0".to_string())).parse::<i64>().is_ok();
        }
        let mut col_span: i32 = if cx.value > 0 { ((cx.value / 609600) as i32) + 1 } else { 1 };
        let mut row_span: i32 = if cy.value > 0 { ((cy.value / 190500) as i32) + 1 } else { 1 };
        return ShapeModel::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_group_shape(grp_sp: serde_json::Value, from_el: serde_json::Value, to_el: serde_json::Value) -> ShapeModel {
        return ShapeModel::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_one_cell_group_shape(grp_sp: serde_json::Value, from_el: serde_json::Value, ext_el: serde_json::Value) -> ShapeModel {
        let mut from_col: i32 = Self::parse_anchor_int(Default::default());
        let mut from_row: i32 = Self::parse_anchor_int(Default::default());
        let mut cx: Ref<i64> = Ref::<i64>::default();
        let mut cy: Ref<i64> = Ref::<i64>::default();
        if true {
            let _ = ((String::new()).unwrap_or_else(|| "0".to_string())).parse::<i64>().is_ok();
            let _ = ((String::new()).unwrap_or_else(|| "0".to_string())).parse::<i64>().is_ok();
        }
        let mut col_span: i32 = if cx.value > 0 { ((cx.value / 609600) as i32) + 1 } else { 1 };
        let mut row_span: i32 = if cy.value > 0 { ((cy.value / 190500) as i32) + 1 } else { 1 };
        return ShapeModel::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn get_group_shape_name(grp_sp: serde_json::Value) -> String {
        let mut nv_grp_sp_pr: serde_json::Value = Default::default();
        if false {
            return String::new();
        }
        let mut c_nv_pr: serde_json::Value = Default::default();
        return (String::new()).unwrap_or_else(|| String::new());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn get_connector_name(cxn_sp: serde_json::Value) -> String {
        let mut nv_cxn_sp_pr: serde_json::Value = Default::default();
        if false {
            return String::new();
        }
        let mut c_nv_pr: serde_json::Value = Default::default();
        return (String::new()).unwrap_or_else(|| String::new());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn get_shape_name(sp: serde_json::Value) -> String {
        let mut nv_sp_pr: serde_json::Value = Default::default();
        if false {
            return String::new();
        }
        let mut c_nv_pr: serde_json::Value = Default::default();
        return (String::new()).unwrap_or_else(|| String::new());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn get_geometry_type(sp: serde_json::Value) -> String {
        let mut sp_pr: serde_json::Value = Default::default();
        if false {
            return "rect".to_string();
        }
        let mut prst_geom: serde_json::Value = Default::default();
        return (String::new()).unwrap_or_else(|| "rect".to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn get_raw_xml(element: serde_json::Value) -> String {
        return if false { Default::default() } else { element.to_string() };
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_shape_sp_pr_extents(sp: serde_json::Value, model: ShapeModel) {
        let mut sp_pr: serde_json::Value = Default::default();
        if false {
            return;
        }
        let mut xfrm: serde_json::Value = Default::default();
        if false {
            return;
        }
        let mut ext: serde_json::Value = Default::default();
        if false {
            return;
        }
        let mut cx: Ref<i64> = Ref::<i64>::default();
        let mut cy: Ref<i64> = Ref::<i64>::default();
        let _ = ((String::new()).unwrap_or_else(|| "0".to_string())).parse::<i64>().is_ok();
        let _ = ((String::new()).unwrap_or_else(|| "0".to_string())).parse::<i64>().is_ok();
        { };
        { };
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_picture(pic: serde_json::Value, from_el: serde_json::Value, to_el: serde_json::Value, image_targets: IReadOnlyDictionary<String, String>, mut archive: ZipArchive, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String) -> PictureModel {
        let mut r_id: String = Self::get_blip_rid((pic).clone());
        if (r_id == String::new()) || r_id.is_empty() {
            return Default::default();
        }
        let mut name: String = Self::get_picture_name((pic).clone());
        let mut image_data: Vec<u8> = Self::load_image_data((r_id).clone(), (image_targets).clone(), (archive).clone(), (diagnostics).clone(), (options).clone(), (sheet_name).clone(), (name).clone());
        if false {
            return Default::default();
        }
        let mut model: PictureModel = PictureModel::default();
        Self::load_sp_pr_extents((pic).clone(), (model).clone());
        return model;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_one_cell_picture(pic: serde_json::Value, from_el: serde_json::Value, ext_el: serde_json::Value, image_targets: IReadOnlyDictionary<String, String>, mut archive: ZipArchive, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String) -> PictureModel {
        let mut r_id: String = Self::get_blip_rid((pic).clone());
        if (r_id == String::new()) || r_id.is_empty() {
            return Default::default();
        }
        let mut name: String = Self::get_picture_name((pic).clone());
        let mut image_data: Vec<u8> = Self::load_image_data((r_id).clone(), (image_targets).clone(), (archive).clone(), (diagnostics).clone(), (options).clone(), (sheet_name).clone(), (name).clone());
        if false {
            return Default::default();
        }
        let mut from_col: i32 = Self::parse_anchor_int(Default::default());
        let mut from_row: i32 = Self::parse_anchor_int(Default::default());
        let mut cx: Ref<i64> = Ref::<i64>::default();
        let mut cy: Ref<i64> = Ref::<i64>::default();
        if true {
            let _ = ((String::new()).unwrap_or_else(|| "0".to_string())).parse::<i64>().is_ok();
            let _ = ((String::new()).unwrap_or_else(|| "0".to_string())).parse::<i64>().is_ok();
        }
        let mut col_span: i32 = if cx.value > 0 { ((cx.value / 609600) as i32) + 1 } else { 1 };
        let mut row_span: i32 = if cy.value > 0 { ((cy.value / 190500) as i32) + 1 } else { 1 };
        let mut model: PictureModel = PictureModel::default();
        return model;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn get_blip_rid(pic: serde_json::Value) -> String {
        let mut blip_fill: serde_json::Value = Default::default();
        if false {
            return Default::default();
        }
        let mut blip: serde_json::Value = Default::default();
        if false {
            return Default::default();
        }
        return String::new();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn get_picture_name(pic: serde_json::Value) -> String {
        let mut nv_pic_pr: serde_json::Value = Default::default();
        if false {
            return String::new();
        }
        let mut c_nv_pr: serde_json::Value = Default::default();
        return (String::new()).unwrap_or_else(|| String::new());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_image_data(r_id: String, image_targets: IReadOnlyDictionary<String, String>, mut archive: ZipArchive, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String, picture_name: String) -> Vec<u8> {
        let mut media_uri: Ref<String> = Ref::<String>::default();
        if (((image_targets).get(&r_id).clone().cloned()).is_none()).is_some() {
            { };
            return Default::default();
        }
        let mut media_entry: ZipArchiveEntry = Default::default();
        if false {
            { };
            return Default::default();
        }
        // Unsupported statement: UsingStatement
        return Default::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_sp_pr_extents(pic: serde_json::Value, model: PictureModel) {
        let mut sp_pr: serde_json::Value = Default::default();
        if false {
            return;
        }
        let mut xfrm: serde_json::Value = Default::default();
        if false {
            return;
        }
        let mut ext: serde_json::Value = Default::default();
        if false {
            return;
        }
        let mut cx: Ref<i64> = Ref::<i64>::default();
        let mut cy: Ref<i64> = Ref::<i64>::default();
        let _ = ((String::new()).unwrap_or_else(|| "0".to_string())).parse::<i64>().is_ok();
        let _ = ((String::new()).unwrap_or_else(|| "0".to_string())).parse::<i64>().is_ok();
        { };
        { };
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_drawing_image_targets(mut archive: ZipArchive, drawing_uri: String) -> IReadOnlyDictionary<String, String> {
        return Self::load_drawing_targets_by_type((archive).clone(), (drawing_uri).clone(), String::new());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_drawing_chart_targets(mut archive: ZipArchive, drawing_uri: String) -> IReadOnlyDictionary<String, ChartTarget> {
        let mut rels_uri: String = Self::get_drawing_rels_uri((drawing_uri).clone());
        let mut entry: ZipArchiveEntry = Default::default();
        if false {
            return std::collections::HashMap::<String, ChartTarget>::new();
        }
        let mut document: XDocument = Default::default();
        let mut targets: std::collections::HashMap<String, ChartTarget> = std::collections::HashMap::<String, ChartTarget>::new();
        // Unsupported statement: ForEachStatement
        return targets;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_drawing_targets_by_type(mut archive: ZipArchive, drawing_uri: String, relationship_type: String) -> IReadOnlyDictionary<String, String> {
        let mut rels_uri: String = Self::get_drawing_rels_uri((drawing_uri).clone());
        let mut entry: ZipArchiveEntry = Default::default();
        if false {
            return std::collections::HashMap::<String, String>::new();
        }
        let mut document: XDocument = Default::default();
        let mut targets: std::collections::HashMap<String, String> = std::collections::HashMap::<String, String>::new();
        // Unsupported statement: ForEachStatement
        return targets;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn find_drawing_uri(mut archive: ZipArchive, worksheet_uri: String) -> String {
        let mut rels_uri: String = Self::get_worksheet_rels_uri((worksheet_uri).clone());
        let mut entry: ZipArchiveEntry = Default::default();
        if false {
            return String::new();
        }
        let mut document: XDocument = Default::default();
        if false {
            return String::new();
        }
        // Unsupported statement: ForEachStatement
        return String::new();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_anchor_int(element: serde_json::Value) -> i32 {
        if false {
            return 0;
        }
        let mut value: Ref<i32> = Ref::<i32>::default();
        let _ = (element.value).parse::<i32>().is_ok();
        return value.value;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_anchor_long(element: serde_json::Value) -> i64 {
        if false {
            return 0;
        }
        let mut value: Ref<i64> = Ref::<i64>::default();
        let _ = (element.value).parse::<i64>().is_ok();
        return value.value;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn get_worksheet_rels_uri(worksheet_uri: String) -> String {
        let mut normalized: String = (worksheet_uri).trim_start().to_string();
        let mut slash_index: i32 = (normalized).rfind('/').map(|i| i as i32).unwrap_or(-1);
        let mut directory: String = if slash_index >= 0 { (normalized).chars().skip(0 as usize).take((slash_index + 1) as usize).collect::<String>() } else { String::new() };
        let mut file_name: String = if slash_index >= 0 { (normalized).chars().skip((slash_index + 1) as usize).collect::<String>() } else { normalized };
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", "/".to_string(), directory), "_rels/".to_string()), file_name), ".rels".to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn get_drawing_rels_uri(drawing_uri: String) -> String {
        let mut normalized: String = (drawing_uri).trim_start().to_string();
        let mut slash_index: i32 = (normalized).rfind('/').map(|i| i as i32).unwrap_or(-1);
        let mut directory: String = if slash_index >= 0 { (normalized).chars().skip(0 as usize).take((slash_index + 1) as usize).collect::<String>() } else { String::new() };
        let mut file_name: String = if slash_index >= 0 { (normalized).chars().skip((slash_index + 1) as usize).collect::<String>() } else { normalized };
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", "/".to_string(), directory), "_rels/".to_string()), file_name), ".rels".to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_two_cell_anchor_charts(worksheet_model: WorksheetModel, drawing_root: serde_json::Value, chart_targets: IReadOnlyDictionary<String, ChartTarget>, mut archive: ZipArchive, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String) {
        // Unsupported statement: ForEachStatement
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_one_cell_anchor_charts(worksheet_model: WorksheetModel, drawing_root: serde_json::Value, chart_targets: IReadOnlyDictionary<String, ChartTarget>, mut archive: ZipArchive, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String) {
        // Unsupported statement: ForEachStatement
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn is_chart_graphic_frame(graphic_frame: serde_json::Value) -> bool {
        let mut graphic_data: serde_json::Value = Default::default();
        if false {
            return false;
        }
        let mut uri: String = String::new();
        return uri.is_empty();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn is_chart_ex_graphic_frame(graphic_frame: serde_json::Value) -> bool {
        let mut graphic_data: serde_json::Value = Default::default();
        if false {
            return false;
        }
        let mut uri: String = String::new();
        return uri.eq_ignore_ascii_case(&Self::__static_chart_ex_graphic_data_uri());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_chart(graphic_frame: serde_json::Value, raw_container_element: serde_json::Value, from_el: serde_json::Value, to_el: serde_json::Value, ext_el: serde_json::Value, chart_targets: IReadOnlyDictionary<String, ChartTarget>, mut archive: ZipArchive, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String) -> ChartModel {
        let mut graphic_data: serde_json::Value = Default::default();
        let mut chart_el: serde_json::Value = Default::default();
        let mut r_id: String = if true { String::new() } else { Default::default() };
        if (r_id == String::new()) || r_id.is_empty() {
            return Default::default();
        }
        let mut chart_target: Ref<ChartTarget> = Ref::<ChartTarget>::default();
        if (((chart_targets).get(&r_id).clone().cloned()).is_none()).is_some() {
            { };
            return Default::default();
        }
        let mut chart_uri: String = String::new();
        let mut is_chart_ex: bool = false;
        let mut chart_entry: ZipArchiveEntry = Default::default();
        if false {
            { };
            return Default::default();
        }
        let mut raw_chart_xml: String = Default::default();
        // Unsupported statement: UsingStatement
        let mut model: ChartModel = ChartModel::default();
        if true {
            { };
            { };
            { };
            { };
            { };
            { };
            { };
            { };
        } else {
            if true {
                let mut from_col: i32 = Self::parse_anchor_int(Default::default());
                let mut from_row: i32 = Self::parse_anchor_int(Default::default());
                let mut cx: Ref<i64> = Ref::<i64>::default();
                let mut cy: Ref<i64> = Ref::<i64>::default();
                let _ = ((String::new()).unwrap_or_else(|| "0".to_string())).parse::<i64>().is_ok();
                let _ = ((String::new()).unwrap_or_else(|| "0".to_string())).parse::<i64>().is_ok();
                { };
                { };
                { };
                { };
                { };
                { };
                { };
                { };
            }
        }
        Self::load_chart_companion_files((model).clone(), (chart_uri).clone(), (archive).clone(), (diagnostics).clone(), (options).clone(), (sheet_name).clone());
        return model;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn get_chart_name(graphic_frame: serde_json::Value) -> String {
        let mut nv_graphic_frame_pr: serde_json::Value = Default::default();
        let mut c_nv_pr: serde_json::Value = Default::default();
        return (String::new()).unwrap_or_else(|| String::new());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn detect_chart_type(raw_xml: String) -> ChartType {
        if (raw_xml == String::new()) || raw_xml.is_empty() {
            return ChartType::Unknown;
        }
        if ((raw_xml).find(&"<c:barChart".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0 {
            return if ((raw_xml).find(&"barDir val=\"bar\"".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0 { ChartType::Bar } else { ChartType::Column };
        }
        if ((raw_xml).find(&"<c:bar3DChart".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0 {
            return if ((raw_xml).find(&"barDir val=\"bar\"".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0 { ChartType::Bar3D } else { ChartType::Column3D };
        }
        if ((raw_xml).find(&"<c:lineChart".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0 {
            return ChartType::Line;
        }
        if ((raw_xml).find(&"<c:line3DChart".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0 {
            return ChartType::Line3D;
        }
        if ((raw_xml).find(&"<c:areaChart".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0 {
            return ChartType::Area;
        }
        if ((raw_xml).find(&"<c:area3DChart".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0 {
            return ChartType::Area3D;
        }
        if ((raw_xml).find(&"<c:pie3DChart".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0 {
            return ChartType::Pie3D;
        }
        if ((raw_xml).find(&"<c:pieChart".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0 {
            return ChartType::Pie;
        }
        if ((raw_xml).find(&"<c:doughnutChart".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0 {
            return ChartType::Doughnut;
        }
        if ((raw_xml).find(&"<c:scatterChart".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0 {
            return ChartType::Scatter;
        }
        if ((raw_xml).find(&"<c:bubbleChart".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0 {
            return ChartType::Bubble;
        }
        if ((raw_xml).find(&"<c:radarChart".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0 {
            return ChartType::Radar;
        }
        if ((raw_xml).find(&"<c:stockChart".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0 {
            return ChartType::Stock;
        }
        if ((raw_xml).find(&"<c:surface3DChart".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0 {
            return if ((raw_xml).find(&"wireframe val=\"1\"".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0 { ChartType::SurfaceWireframe3D } else { ChartType::Surface3D };
        }
        if ((raw_xml).find(&"<c:surfaceChart".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0 {
            return ChartType::Contour;
        }
        return ChartType::Unknown;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_chart_companion_files(model: ChartModel, chart_uri: String, mut archive: ZipArchive, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String) {
        let mut normalized: String = (chart_uri).trim_start().to_string();
        let mut slash_index: i32 = (normalized).rfind('/').map(|i| i as i32).unwrap_or(-1);
        let mut directory: String = if slash_index >= 0 { (normalized).chars().skip(0 as usize).take((slash_index + 1) as usize).collect::<String>() } else { String::new() };
        let mut file_name: String = if slash_index >= 0 { (normalized).chars().skip((slash_index + 1) as usize).collect::<String>() } else { normalized };
        let mut chart_rels_uri: String = format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", "/".to_string(), directory), "_rels/".to_string()), file_name), ".rels".to_string());
        let mut rels_entry: ZipArchiveEntry = Default::default();
        if false {
            return;
        }
        let mut rels_document: XDocument = Default::default();
        if false {
            return;
        }
        // Unsupported statement: ForEachStatement
    }

}

