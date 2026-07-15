#[derive(Default, Clone, PartialEq)]
pub struct XlsxWorkbookCommentsLoader {
}

impl XlsxWorkbookCommentsLoader {
    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_comments(worksheet_model: WorksheetModel, mut archive: ZipArchive, worksheet_uri: String, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String) {
        { };
        let mut rels_uri: String = Self::get_worksheet_rels_uri((worksheet_uri).clone());
        let mut rels_entry: ZipArchiveEntry = Default::default();
        if false {
            return;
        }
        let mut rels_doc: XDocument = Default::default();
        // Unsupported statement: TryStatement
        if false {
            return;
        }
        let mut comments_target: String = Default::default();
        let mut vml_target: String = Default::default();
        // Unsupported statement: ForEachStatement
        if comments_target == String::new() {
            if vml_target != String::new() {
                { };
            }
            return;
        }
        let mut comments_entry: ZipArchiveEntry = Default::default();
        if false {
            { };
            return;
        }
        Self::load_comments_xml((worksheet_model).clone(), (comments_entry).clone(), (diagnostics).clone(), (options).clone(), (sheet_name).clone());
        if vml_target == String::new() {
            { };
            return;
        }
        let mut vml_entry: ZipArchiveEntry = Default::default();
        if false {
            { };
            return;
        }
        Self::load_vml_drawing((worksheet_model).clone(), (vml_entry).clone());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_comments_xml(worksheet_model: WorksheetModel, entry: ZipArchiveEntry, diagnostics: LoadDiagnostics, options: LoadOptions, sheet_name: String) {
        let mut document: XDocument = Default::default();
        // Unsupported statement: TryStatement
        if false {
            return;
        }
        let mut authors: Vec<String> = Vec::<String>::default();
        let mut authors_element: serde_json::Value = Default::default();
        if true {
            // Unsupported statement: ForEachStatement
        }
        let mut comment_list_element: serde_json::Value = Default::default();
        if false {
            return;
        }
        // Unsupported statement: ForEachStatement
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn read_note_text(text_element: serde_json::Value) -> String {
        if false {
            return String::new();
        }
        let mut has_runs: bool = false;
        let mut sb: StringBuilder = StringBuilder::default();
        // Unsupported statement: ForEachStatement
        if !has_runs {
            return text_element.value;
        }
        return sb.to_string();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn load_vml_drawing(worksheet_model: WorksheetModel, entry: ZipArchiveEntry) {
        let mut vml_text: String = Default::default();
        // Unsupported statement: TryStatement
        let mut comment_map: std::collections::HashMap<i64, CommentModel> = std::collections::HashMap::<i64, CommentModel>::default();
        // Unsupported statement: ForStatement
        let mut shapes: Vec<String> = Self::extract_vml_shapes((vml_text).clone());
        // Unsupported statement: ForStatement
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn extract_vml_shapes(vml_text: String) -> Vec<String> {
        let mut shapes: Vec<String> = Vec::<String>::default();
        let mut search_start: i32 = 0;
        let mut close_tag: String = "</v:shape>".to_string();
        // Unsupported statement: WhileStatement
        return shapes;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn find_next_vml_shape(vml_text: String, search_from: i32) -> i32 {
        let mut pos: i32 = search_from;
        // Unsupported statement: WhileStatement
        return Default::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn extract_tag_int(text: String, tag_name: String) -> i32 {
        let mut open_tag: String = format!("{}{}", format!("{}{}", "<".to_string(), tag_name), ">".to_string());
        let mut close_tag: String = format!("{}{}", format!("{}{}", "</".to_string(), tag_name), ">".to_string());
        let mut start: i32 = (text).find(&(open_tag).clone()).map(|i| i as i32).unwrap_or(-1);
        if start < 0 {
            return -1;
        }
        let mut value_start: i32 = start + (open_tag).len() as i32;
        let mut end: i32 = (text).find(&(close_tag).clone()).map(|i| i as i32).unwrap_or(-1);
        if end < 0 {
            return -1;
        }
        let mut result: Ref<i32> = Ref::<i32>::default();
        let mut value_part: String = ((text).chars().skip((value_start).clone() as usize).take((end - value_start) as usize).collect::<String>()).trim().to_string();
        if (value_part).parse::<i32>().is_ok() {
            return result.value;
        }
        return -1;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn extract_attribute_value(text: String, prefix: String) -> String {
        let mut start: i32 = (text).find(&(prefix).clone()).map(|i| i as i32).unwrap_or(-1);
        if start < 0 {
            return Default::default();
        }
        let mut value_start: i32 = start + (prefix).len() as i32;
        let mut end: i32 = (text).find('"').map(|i| i as i32).unwrap_or(-1);
        if end < 0 {
            return Default::default();
        }
        return (text).chars().skip((value_start).clone() as usize).take((end - value_start) as usize).collect::<String>();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_style_pt(style: String, prefix: String) -> i32 {
        let mut start: i32 = (style).find(&(prefix).clone()).map(|i| i as i32).unwrap_or(-1);
        if start < 0 {
            return 0;
        }
        let mut value_start: i32 = start + (prefix).len() as i32;
        let mut end: i32 = (style).find(';').map(|i| i as i32).unwrap_or(-1);
        if end < 0 {
            end = (style).find('"').map(|i| i as i32).unwrap_or(-1);
        }
        if end < 0 {
            end = (style).len() as i32;
        }
        let mut value_part: String = ((style).chars().skip((value_start).clone() as usize).take((end - value_start) as usize).collect::<String>()).trim().to_string();
        if (value_part).ends_with(&"pt".to_string()) {
            let mut value_part = (value_part).chars().skip(0 as usize).take(((value_part).len() as i32 - 2) as usize).collect::<String>();
        }
        let mut pt: Ref<f64> = Ref::<f64>::default();
        if (value_part).parse::<f64>().is_ok() && (pt.value > 0.0) {
            return Math::round((pt.value / 0.75)) as i32;
        }
        return 0;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn get_worksheet_rels_uri(worksheet_uri: String) -> String {
        let mut normalized: String = (worksheet_uri).trim_start().to_string();
        let mut slash_index: i32 = (normalized).rfind('/').map(|i| i as i32).unwrap_or(-1);
        let mut directory: String = if slash_index >= 0 { (normalized).chars().skip(0 as usize).take((slash_index + 1) as usize).collect::<String>() } else { String::new() };
        let mut file_name: String = if slash_index >= 0 { (normalized).chars().skip((slash_index + 1) as usize).collect::<String>() } else { normalized };
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", "/".to_string(), directory), "_rels/".to_string()), file_name), ".rels".to_string());
    }

}

