#[derive(Default, Clone, PartialEq)]
pub struct ChartXmlTemplates {
}

impl ChartXmlTemplates {
    fn __static_chart_ns_uri() -> String { "http://schemas.openxmlformats.org/drawingml/2006/chart".to_string() }
    fn __static_drawing_ns_uri() -> String { "http://schemas.openxmlformats.org/drawingml/2006/main".to_string() }
    fn __static_rel_ns_uri() -> String { "http://schemas.openxmlformats.org/officeDocument/2006/relationships".to_string() }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build(r#type: ChartType, data_range: String, chart_title: String) -> String {
        // Unsupported statement: SwitchStatement
        return Default::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn header() -> String {
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n".to_string(), "<c:chartSpace xmlns:c=\"".to_string()), String::new()), "\"".to_string()), " xmlns:a=\"".to_string()), String::new()), "\"".to_string()), " xmlns:r=\"".to_string()), String::new()), "\">\r\n".to_string()), "  <c:lang val=\"en-US\"/>\r\n".to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn footer() -> String {
        return "</c:chartSpace>".to_string();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn title_xml(chart_title: String) -> String {
        if (chart_title == String::new()) || chart_title.is_empty() {
            return "    <c:autoTitleDeleted val=\"1\"/>\r\n".to_string();
        }
        let mut escaped: String = (((chart_title).replace(&"&".to_string(), &"&amp;".to_string())).replace(&"<".to_string(), &"&lt;".to_string())).replace(&">".to_string(), &"&gt;".to_string());
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", "    <c:title>".to_string(), "<c:tx><c:rich><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>".to_string()), escaped), "</a:t></a:r></a:p></c:rich></c:tx>".to_string()), "<c:overlay val=\"0\"/>".to_string()), "</c:title>\r\n".to_string()), "    <c:autoTitleDeleted val=\"0\"/>\r\n".to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn series_with_val(data_range: String, idx: i32) -> String {
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", "        <c:ser>".to_string(), "<c:idx val=\"".to_string()), idx.to_string()), "\"/>".to_string()), "<c:order val=\"".to_string()), idx.to_string()), "\"/>".to_string()), "<c:val><c:numRef><c:f>".to_string()), data_range), "</c:f>".to_string()), "<c:numCache><c:formatCode>General</c:formatCode><c:ptCount val=\"0\"/></c:numCache>".to_string()), "</c:numRef></c:val>".to_string()), "</c:ser>\r\n".to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn cat_ax_val_ax() -> String {
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", "      <c:catAx>".to_string(), "<c:axId val=\"1\"/><c:scaling><c:orientation val=\"minMax\"/></c:scaling>".to_string()), "<c:delete val=\"0\"/><c:axPos val=\"b\"/><c:crossAx val=\"2\"/>".to_string()), "</c:catAx>\r\n".to_string()), "      <c:valAx>".to_string()), "<c:axId val=\"2\"/><c:scaling><c:orientation val=\"minMax\"/></c:scaling>".to_string()), "<c:delete val=\"0\"/><c:axPos val=\"l\"/><c:crossAx val=\"1\"/>".to_string()), "</c:valAx>\r\n".to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn ser_ax(deleted: bool) -> String {
        let mut delete_val: String = if deleted { "1".to_string() } else { "0".to_string() };
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", "      <c:serAx>".to_string(), "<c:axId val=\"3\"/><c:scaling><c:orientation val=\"minMax\"/></c:scaling>".to_string()), "<c:delete val=\"".to_string()), delete_val), "\"/><c:axPos val=\"b\"/><c:crossAx val=\"2\"/>".to_string()), "</c:serAx>\r\n".to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn val_ax_val_ax() -> String {
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", "      <c:valAx>".to_string(), "<c:axId val=\"1\"/><c:scaling><c:orientation val=\"minMax\"/></c:scaling>".to_string()), "<c:delete val=\"0\"/><c:axPos val=\"b\"/><c:crossAx val=\"2\"/>".to_string()), "</c:valAx>\r\n".to_string()), "      <c:valAx>".to_string()), "<c:axId val=\"2\"/><c:scaling><c:orientation val=\"minMax\"/></c:scaling>".to_string()), "<c:delete val=\"0\"/><c:axPos val=\"l\"/><c:crossAx val=\"1\"/>".to_string()), "</c:valAx>\r\n".to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn legend() -> String {
        return format!("{}{}", "    <c:legend><c:legendPos val=\"b\"/></c:legend>\r\n".to_string(), "    <c:plotVisOnly val=\"1\"/>\r\n".to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_bar_inner(bar_dir: String, grouping: String) -> String {
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", "      <c:barChart>".to_string(), "<c:barDir val=\"".to_string()), bar_dir), "\"/>".to_string()), "<c:grouping val=\"".to_string()), grouping), "\"/>".to_string()), "<c:varyColors val=\"0\"/>\r\n".to_string()), String::new()), "        <c:axId val=\"1\"/><c:axId val=\"2\"/>".to_string()), "</c:barChart>\r\n".to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_line_inner(grouping: String) -> String {
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", "      <c:lineChart>".to_string(), "<c:grouping val=\"".to_string()), grouping), "\"/>".to_string()), "<c:varyColors val=\"0\"/>\r\n".to_string()), String::new()), "        <c:axId val=\"1\"/><c:axId val=\"2\"/>".to_string()), "</c:lineChart>\r\n".to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_area_inner(grouping: String) -> String {
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", "      <c:areaChart>".to_string(), "<c:grouping val=\"".to_string()), grouping), "\"/>".to_string()), "<c:varyColors val=\"0\"/>\r\n".to_string()), String::new()), "        <c:axId val=\"1\"/><c:axId val=\"2\"/>".to_string()), "</c:areaChart>\r\n".to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_bar3dinner(bar_dir: String, grouping: String) -> String {
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", "      <c:bar3DChart>".to_string(), "<c:barDir val=\"".to_string()), bar_dir), "\"/>".to_string()), "<c:grouping val=\"".to_string()), grouping), "\"/>".to_string()), "<c:varyColors val=\"0\"/>\r\n".to_string()), String::new()), "        <c:axId val=\"1\"/><c:axId val=\"2\"/><c:axId val=\"3\"/>".to_string()), "</c:bar3DChart>\r\n".to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_line3dinner() -> String {
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", "      <c:line3DChart>".to_string(), "<c:grouping val=\"standard\"/>".to_string()), "<c:varyColors val=\"0\"/>\r\n".to_string()), String::new()), "        <c:axId val=\"1\"/><c:axId val=\"2\"/><c:axId val=\"3\"/>".to_string()), "</c:line3DChart>\r\n".to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_area3dinner(grouping: String) -> String {
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", "      <c:area3DChart>".to_string(), "<c:grouping val=\"".to_string()), grouping), "\"/>".to_string()), "<c:varyColors val=\"0\"/>\r\n".to_string()), String::new()), "        <c:axId val=\"1\"/><c:axId val=\"2\"/><c:axId val=\"3\"/>".to_string()), "</c:area3DChart>\r\n".to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_with_axes(data_range: String, chart_title: String, chart_inner: String) -> String {
        let mut inner: String = (chart_inner).replace(&"__DATA__".to_string(), &(data_range).clone());
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", String::new(), "  <c:chart>\r\n".to_string()), String::new()), "    <c:plotArea>\r\n".to_string()), "      <c:layout/>\r\n".to_string()), inner), String::new()), "    </c:plotArea>\r\n".to_string()), String::new()), "  </c:chart>\r\n".to_string()), String::new());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_with_axes3d(data_range: String, chart_title: String, chart_inner: String) -> String {
        let mut inner: String = (chart_inner).replace(&"__DATA__".to_string(), &(data_range).clone());
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", String::new(), "  <c:chart>\r\n".to_string()), String::new()), "    <c:view3D><c:rotX val=\"15\"/><c:rotY val=\"20\"/><c:perspective val=\"30\"/></c:view3D>\r\n".to_string()), "    <c:plotArea>\r\n".to_string()), "      <c:layout/>\r\n".to_string()), inner), String::new()), String::new()), "    </c:plotArea>\r\n".to_string()), String::new()), "  </c:chart>\r\n".to_string()), String::new());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_pie_style(data_range: String, chart_title: String, element_name: String, hole_size: i32) -> String {
        let mut hole_size_attr: String = if hole_size > 0 { format!("{}{}", format!("{}{}", " <c:holeSize val=\"".to_string(), hole_size.to_string()), "\"/>".to_string()) } else { String::new() };
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", String::new(), "  <c:chart>\r\n".to_string()), String::new()), "    <c:plotArea>\r\n".to_string()), "      <c:layout/>\r\n".to_string()), "      <c:".to_string()), element_name), ">".to_string()), "<c:varyColors val=\"1\"/>\r\n".to_string()), "        <c:ser>".to_string()), "<c:idx val=\"0\"/><c:order val=\"0\"/>".to_string()), "<c:val><c:numRef><c:f>".to_string()), data_range), "</c:f>".to_string()), "<c:numCache><c:formatCode>General</c:formatCode><c:ptCount val=\"0\"/></c:numCache>".to_string()), "</c:numRef></c:val>".to_string()), "</c:ser>\r\n".to_string()), hole_size_attr), "      </c:".to_string()), element_name), ">\r\n".to_string()), "    </c:plotArea>\r\n".to_string()), String::new()), "  </c:chart>\r\n".to_string()), String::new());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_scatter_style(data_range: String, chart_title: String) -> String {
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", String::new(), "  <c:chart>\r\n".to_string()), String::new()), "    <c:plotArea>\r\n".to_string()), "      <c:layout/>\r\n".to_string()), "      <c:scatterChart>".to_string()), "<c:scatterStyle val=\"marker\"/>".to_string()), "<c:varyColors val=\"0\"/>\r\n".to_string()), "        <c:ser>".to_string()), "<c:idx val=\"0\"/><c:order val=\"0\"/>".to_string()), "<c:yVal><c:numRef><c:f>".to_string()), data_range), "</c:f>".to_string()), "<c:numCache><c:formatCode>General</c:formatCode><c:ptCount val=\"0\"/></c:numCache>".to_string()), "</c:numRef></c:yVal>".to_string()), "</c:ser>\r\n".to_string()), "        <c:axId val=\"1\"/><c:axId val=\"2\"/>".to_string()), "</c:scatterChart>\r\n".to_string()), String::new()), "    </c:plotArea>\r\n".to_string()), String::new()), "  </c:chart>\r\n".to_string()), String::new());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_bubble_style(data_range: String, chart_title: String) -> String {
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", String::new(), "  <c:chart>\r\n".to_string()), String::new()), "    <c:plotArea>\r\n".to_string()), "      <c:layout/>\r\n".to_string()), "      <c:bubbleChart>".to_string()), "<c:varyColors val=\"0\"/>".to_string()), "<c:showNegBubbles val=\"0\"/>\r\n".to_string()), "        <c:ser>".to_string()), "<c:idx val=\"0\"/><c:order val=\"0\"/>".to_string()), "<c:yVal><c:numRef><c:f>".to_string()), data_range), "</c:f>".to_string()), "<c:numCache><c:formatCode>General</c:formatCode><c:ptCount val=\"0\"/></c:numCache>".to_string()), "</c:numRef></c:yVal>".to_string()), "<c:bubbleSize><c:numRef><c:f>".to_string()), data_range), "</c:f>".to_string()), "<c:numCache><c:formatCode>General</c:formatCode><c:ptCount val=\"0\"/></c:numCache>".to_string()), "</c:numRef></c:bubbleSize>".to_string()), "</c:ser>\r\n".to_string()), "        <c:axId val=\"1\"/><c:axId val=\"2\"/>".to_string()), "</c:bubbleChart>\r\n".to_string()), String::new()), "    </c:plotArea>\r\n".to_string()), String::new()), "  </c:chart>\r\n".to_string()), String::new());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_radar_style(data_range: String, chart_title: String) -> String {
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", String::new(), "  <c:chart>\r\n".to_string()), String::new()), "    <c:plotArea>\r\n".to_string()), "      <c:layout/>\r\n".to_string()), "      <c:radarChart>".to_string()), "<c:radarStyle val=\"marker\"/>".to_string()), "<c:varyColors val=\"0\"/>\r\n".to_string()), String::new()), "        <c:axId val=\"1\"/><c:axId val=\"2\"/>".to_string()), "</c:radarChart>\r\n".to_string()), String::new()), "    </c:plotArea>\r\n".to_string()), String::new()), "  </c:chart>\r\n".to_string()), String::new());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_stock_style(data_range: String, chart_title: String) -> String {
        let mut sb: StringBuilder = StringBuilder::default();
        (sb).append(Self::header());
        (sb).append("  <c:chart>\r\n".to_string());
        (sb).append(Self::title_xml((chart_title).clone()));
        (sb).append("    <c:plotArea>\r\n".to_string());
        (sb).append("      <c:layout/>\r\n".to_string());
        (sb).append("      <c:stockChart>\r\n".to_string());
        // Unsupported statement: ForStatement
        (sb).append("        <c:axId val=\"1\"/><c:axId val=\"2\"/>".to_string());
        (sb).append("</c:stockChart>\r\n".to_string());
        (sb).append(Self::cat_ax_val_ax());
        (sb).append("    </c:plotArea>\r\n".to_string());
        (sb).append(Self::legend());
        (sb).append("  </c:chart>\r\n".to_string());
        (sb).append(Self::footer());
        return sb.to_string();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_surface3dstyle(data_range: String, chart_title: String, wireframe: bool) -> String {
        let mut wireframe_attr: String = if wireframe { "<c:wireframe val=\"1\"/>".to_string() } else { "<c:wireframe val=\"0\"/>".to_string() };
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", String::new(), "  <c:chart>\r\n".to_string()), String::new()), "    <c:view3D><c:rotX val=\"15\"/><c:rotY val=\"20\"/><c:perspective val=\"30\"/></c:view3D>\r\n".to_string()), "    <c:plotArea>\r\n".to_string()), "      <c:layout/>\r\n".to_string()), "      <c:surface3DChart>".to_string()), wireframe_attr), String::new()), "        <c:axId val=\"1\"/><c:axId val=\"2\"/><c:axId val=\"3\"/>".to_string()), "</c:surface3DChart>\r\n".to_string()), String::new()), String::new()), "    </c:plotArea>\r\n".to_string()), String::new()), "  </c:chart>\r\n".to_string()), String::new());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn build_contour_style(data_range: String, chart_title: String) -> String {
        return format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", format!("{}{}", String::new(), "  <c:chart>\r\n".to_string()), String::new()), "    <c:plotArea>\r\n".to_string()), "      <c:layout/>\r\n".to_string()), "      <c:surfaceChart>".to_string()), "<c:wireframe val=\"0\"/>".to_string()), String::new()), "        <c:axId val=\"1\"/><c:axId val=\"2\"/><c:axId val=\"3\"/>".to_string()), "</c:surfaceChart>\r\n".to_string()), String::new()), String::new()), "    </c:plotArea>\r\n".to_string()), String::new()), "  </c:chart>\r\n".to_string()), String::new());
    }

}

