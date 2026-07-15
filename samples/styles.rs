#[path = "common.rs"]
mod common;

use aspose_cells_foss_rust::{
    BorderLineStyle, Borders, CellStyle, CellValue, Cells, CellsError, CellsMut, FillPattern, Font,
    FontUnderlineType, HorizontalAlignment, VerticalAlignment, Workbook,
};
use chrono::{TimeZone, Utc};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let mut workbook = Workbook::new();
    {
        let mut worksheets = workbook.get_worksheets_mut();
        let sheet = worksheets.get(0)?;
        sheet.set_name("Style Gallery")?;

        let mut cells = sheet.get_cells_mut();
        configure_layout(&mut cells)?;
        write_title(&mut cells)?;
        write_font_section(&mut cells)?;
        write_fill_section(&mut cells)?;
        write_border_section(&mut cells)?;
        write_alignment_section(&mut cells)?;
        write_number_format_section(&mut cells)?;
        write_misc_section(&mut cells)?;
    }

    let output_path = common::output_path("styles-gallery-sample.xlsx");
    workbook.save(&output_path)?;
    println!("Saved: {}", output_path.display());

    let sheet = workbook.worksheet("Style Gallery")?;
    let cells = sheet.get_cells();
    print_summary(&cells)?;

    Ok(())
}

fn configure_layout(cells: &mut CellsMut<'_>) -> Result<(), CellsError> {
    cells.get_columns().get(0).set_width(18.0)?;
    for column in 1..8 {
        cells.get_columns().get(column).set_width(20.0)?;
    }

    cells.get_rows().get(0).set_height(26.0)?;
    cells.get_rows().get(3).set_height(26.0)?;
    cells.get_rows().get(4).set_height(30.0)?;
    cells.get_rows().get(7).set_height(30.0)?;
    cells.get_rows().get(10).set_height(34.0)?;
    cells.get_rows().get(13).set_height(56.0)?;
    cells.get_rows().get(16).set_height(26.0)?;
    cells.get_rows().get(19).set_height(28.0)?;
    Ok(())
}

fn write_title(cells: &mut CellsMut<'_>) -> Result<(), CellsError> {
    cells.merge(0, 0, 1, 8)?;

    let mut style = demo_style();
    let font = style.get_font_mut();
    font.set_is_bold(true);
    font.set_size(16.0);
    font.set_color("FFFFFFFF");
    style.pattern = FillPattern::Solid;
    style.fill_color = Some("FF1F4E78".to_string());
    style.background_color = Some("FF1F4E78".to_string());

    write_text(
        cells,
        "A1",
        "Rust Style Gallery: dummy data for visual style inspection",
        &style,
    )
}

fn write_font_section(cells: &mut CellsMut<'_>) -> Result<(), CellsError> {
    write_section_name(cells, "A4", "Font")?;

    write_label(cells, "B4", "Bold")?;
    write_label(cells, "C4", "Italic")?;
    write_label(cells, "D4", "Underline")?;
    write_label(cells, "E4", "Strikeout")?;
    write_label(cells, "F4", "Color + Size")?;
    write_label(cells, "G4", "Font Name")?;
    write_label(cells, "H4", "Combined")?;

    let mut bold = demo_style();
    bold.get_font_mut().set_is_bold(true);
    write_text(cells, "B5", "Quarterly Budget", &bold)?;

    let mut italic = demo_style();
    italic.get_font_mut().set_is_italic(true);
    write_text(cells, "C5", "Italic Note", &italic)?;

    let mut underline = demo_style();
    underline
        .get_font_mut()
        .set_underline(FontUnderlineType::Single);
    write_text(cells, "D5", "Policy Link", &underline)?;

    let mut strike = demo_style();
    strike.get_font_mut().set_is_strikeout(true);
    write_text(cells, "E5", "Deprecated SKU", &strike)?;

    let mut colored = demo_style();
    let colored_font = colored.get_font_mut();
    colored_font.set_size(14.0);
    colored_font.set_color("FF0B5394");
    write_text(cells, "F5", "Blue Heading", &colored)?;

    let mut custom_font = demo_style();
    let mut font = Font::new();
    font.set_name("Consolas");
    font.set_double_size(12.0);
    font.set_color("FF274E13");
    custom_font.set_font(font);
    write_text(cells, "G5", "fn sample_style()", &custom_font)?;

    let mut combo = demo_style();
    let combo_font = combo.get_font_mut();
    combo_font.set_is_bold(true);
    combo_font.set_is_italic(true);
    combo_font.set_underline(FontUnderlineType::Double);
    combo_font.set_color("FF741B47");
    write_text(cells, "H5", "Launch Approved", &combo)?;

    Ok(())
}

fn write_fill_section(cells: &mut CellsMut<'_>) -> Result<(), CellsError> {
    write_section_name(cells, "A7", "Fill")?;

    write_label(cells, "B7", "Solid")?;
    write_label(cells, "C7", "Light Horizontal")?;
    write_label(cells, "D7", "Dark Vertical")?;
    write_label(cells, "E7", "Light Trellis")?;
    write_label(cells, "F7", "Dark Grid")?;
    write_label(cells, "G7", "Gray 12.5%")?;
    write_label(cells, "H7", "Dark Down")?;

    let mut solid = demo_style();
    apply_fill(&mut solid, FillPattern::Solid, "FFF9CB9C", "FFF9CB9C");
    write_text(cells, "B8", "Priority", &solid)?;

    let mut light_horizontal = demo_style();
    apply_fill(
        &mut light_horizontal,
        FillPattern::LightHorizontal,
        "FFB6D7A8",
        "FFFFFFFF",
    );
    write_text(cells, "C8", "Pattern A", &light_horizontal)?;

    let mut dark_vertical = demo_style();
    apply_fill(
        &mut dark_vertical,
        FillPattern::DarkVertical,
        "FF6FA8DC",
        "FFD9EAF7",
    );
    write_text(cells, "D8", "Pattern B", &dark_vertical)?;

    let mut light_trellis = demo_style();
    apply_fill(
        &mut light_trellis,
        FillPattern::LightTrellis,
        "FFEAD1DC",
        "FFFFFFFF",
    );
    write_text(cells, "E8", "Pattern C", &light_trellis)?;

    let mut dark_grid = demo_style();
    apply_fill(
        &mut dark_grid,
        FillPattern::DarkGrid,
        "FFE06666",
        "FFF4CCCC",
    );
    write_text(cells, "F8", "Pattern D", &dark_grid)?;

    let mut gray = demo_style();
    apply_fill(&mut gray, FillPattern::Gray125, "FFB7B7B7", "FFFFFFFF");
    write_text(cells, "G8", "Texture", &gray)?;

    let mut dark_down = demo_style();
    apply_fill(
        &mut dark_down,
        FillPattern::DarkDown,
        "FFFFD966",
        "FFFFF2CC",
    );
    write_text(cells, "H8", "Texture", &dark_down)?;

    Ok(())
}

fn write_border_section(cells: &mut CellsMut<'_>) -> Result<(), CellsError> {
    write_section_name(cells, "A10", "Border")?;

    write_label(cells, "B10", "Thin")?;
    write_label(cells, "C10", "Dashed")?;
    write_label(cells, "D10", "Double")?;
    write_label(cells, "E10", "Thick Red")?;
    write_label(cells, "F10", "Mixed")?;
    write_label(cells, "G10", "Diagonal")?;
    write_label(cells, "H10", "Medium")?;

    let mut thin = demo_style();
    set_all_borders(&mut thin, BorderLineStyle::Thin, "FF7F7F7F");
    write_text(cells, "B11", "Thin Box", &thin)?;

    let mut dashed = demo_style();
    set_all_borders(&mut dashed, BorderLineStyle::Dashed, "FF3D85C6");
    write_text(cells, "C11", "Dashed Box", &dashed)?;

    let mut double = demo_style();
    set_all_borders(&mut double, BorderLineStyle::Double, "FF6AA84F");
    write_text(cells, "D11", "Double Box", &double)?;

    let mut thick = demo_style();
    set_all_borders(&mut thick, BorderLineStyle::Thick, "FFCC0000");
    write_text(cells, "E11", "Critical", &thick)?;

    let mut mixed = demo_style();
    let mixed_borders = mixed.get_borders_mut();
    mixed_borders
        .get_left_mut()
        .set_line_style(BorderLineStyle::Thick);
    mixed_borders.get_left_mut().set_color("FF000000");
    mixed_borders
        .get_top_mut()
        .set_line_style(BorderLineStyle::DashDot);
    mixed_borders.get_top_mut().set_color("FF3C78D8");
    mixed_borders
        .get_right_mut()
        .set_line_style(BorderLineStyle::Dotted);
    mixed_borders.get_right_mut().set_color("FF6AA84F");
    mixed_borders
        .get_bottom_mut()
        .set_line_style(BorderLineStyle::Double);
    mixed_borders.get_bottom_mut().set_color("FF9900FF");
    write_text(cells, "F11", "Mixed Sides", &mixed)?;

    let mut diagonal = demo_style();
    let diagonal_borders = diagonal.get_borders_mut();
    diagonal_borders
        .get_diagonal_mut()
        .set_line_style(BorderLineStyle::MediumDashDot);
    diagonal_borders.get_diagonal_mut().set_color("FFB45F06");
    diagonal_borders.set_diagonal_up(true);
    diagonal_borders.set_diagonal_down(true);
    write_text(cells, "G11", "Crossed", &diagonal)?;

    let mut medium = demo_style();
    set_all_borders(&mut medium, BorderLineStyle::Medium, "FF674EA7");
    write_text(cells, "H11", "Medium Box", &medium)?;

    Ok(())
}

fn write_alignment_section(cells: &mut CellsMut<'_>) -> Result<(), CellsError> {
    write_section_name(cells, "A13", "Align")?;

    write_label(cells, "B13", "Left / Top")?;
    write_label(cells, "C13", "Center / Center")?;
    write_label(cells, "D13", "Right / Bottom")?;
    write_label(cells, "E13", "Wrap Text")?;
    write_label(cells, "F13", "Rotation 45")?;
    write_label(cells, "G13", "Vertical Text")?;
    write_label(cells, "H13", "Indent + Shrink")?;

    let mut left_top = demo_style();
    left_top.set_horizontal_alignment(HorizontalAlignment::Left);
    left_top.set_vertical_alignment(VerticalAlignment::Top);
    write_text(cells, "B14", "Top-left sample", &left_top)?;

    let mut center = demo_style();
    center.set_horizontal_alignment(HorizontalAlignment::Center);
    center.set_vertical_alignment(VerticalAlignment::Center);
    center.pattern = FillPattern::Solid;
    center.fill_color = Some("FFD9EAD3".to_string());
    center.background_color = Some("FFD9EAD3".to_string());
    write_text(cells, "C14", "Centered", &center)?;

    let mut right_bottom = demo_style();
    right_bottom.set_horizontal_alignment(HorizontalAlignment::Right);
    right_bottom.set_vertical_alignment(VerticalAlignment::Bottom);
    write_text(cells, "D14", "Bottom-right", &right_bottom)?;

    let mut wrapped = demo_style();
    wrapped.set_horizontal_alignment(HorizontalAlignment::Justify);
    wrapped.set_vertical_alignment(VerticalAlignment::Center);
    wrapped.set_is_text_wrapped(true);
    write_text(
        cells,
        "E14",
        "This long dummy sentence demonstrates wrapped text inside one cell.",
        &wrapped,
    )?;

    let mut rotated = demo_style();
    rotated.set_text_rotation(45)?;
    rotated.set_horizontal_alignment(HorizontalAlignment::Center);
    rotated.set_vertical_alignment(VerticalAlignment::Center);
    write_text(cells, "F14", "Q3 Trend", &rotated)?;

    let mut vertical_text = demo_style();
    vertical_text.set_text_rotation(255)?;
    write_text(cells, "G14", "VERTICAL", &vertical_text)?;

    let mut shrink_indent = demo_style();
    shrink_indent.set_horizontal_alignment(HorizontalAlignment::Left);
    shrink_indent.set_vertical_alignment(VerticalAlignment::Center);
    shrink_indent.set_indent_level(3);
    shrink_indent.set_shrink_to_fit(true);
    write_text(
        cells,
        "H14",
        "Indented and shrunk to fit the cell width",
        &shrink_indent,
    )?;

    Ok(())
}

fn write_number_format_section(cells: &mut CellsMut<'_>) -> Result<(), CellsError> {
    write_section_name(cells, "A16", "Format")?;

    write_label(cells, "B16", "Currency")?;
    write_label(cells, "C16", "Percent")?;
    write_label(cells, "D16", "Date")?;
    write_label(cells, "E16", "Date Time")?;
    write_label(cells, "F16", "Thousands")?;
    write_label(cells, "G16", "Built-in ID 4")?;
    write_label(cells, "H16", "Custom Units")?;

    let mut currency = demo_style();
    currency.set_custom("\"$\"#,##0.00");
    write_number(cells, "B17", 1234.56, &currency)?;

    let mut percent = demo_style();
    percent.set_number_format("0.00%");
    write_number(cells, "C17", 0.2567, &percent)?;

    let mut short_date = demo_style();
    short_date.set_number_format("yyyy-mm-dd");
    let order_date = Utc
        .with_ymd_and_hms(2026, 7, 14, 0, 0, 0)
        .single()
        .ok_or_else(|| CellsError::InvalidInput("invalid demo date".to_string()))?;
    write_datetime(cells, "D17", order_date, &short_date)?;

    let mut timestamp = demo_style();
    timestamp.set_custom("yyyy-mm-dd hh:mm");
    let review_time = Utc
        .with_ymd_and_hms(2026, 7, 14, 9, 30, 0)
        .single()
        .ok_or_else(|| CellsError::InvalidInput("invalid demo datetime".to_string()))?;
    write_datetime(cells, "E17", review_time, &timestamp)?;

    let mut thousands = demo_style();
    thousands.set_custom("#,##0");
    write_number(cells, "F17", 1_250_000.0, &thousands)?;

    let mut built_in = demo_style();
    built_in.set_number(4);
    write_number(cells, "G17", 98_765.432_1, &built_in)?;

    let mut custom_units = demo_style();
    custom_units.set_custom("0.0\" kg\"");
    write_number(cells, "H17", 18.4, &custom_units)?;

    Ok(())
}

fn write_misc_section(cells: &mut CellsMut<'_>) -> Result<(), CellsError> {
    write_section_name(cells, "A19", "Misc")?;

    write_label(cells, "B19", "Unlocked")?;
    write_label(cells, "C19", "Hidden Formula")?;
    write_label(cells, "D19", "Quote Prefix")?;
    write_label(cells, "E19", "Reading Order")?;
    write_label(cells, "F19", "Relative Indent")?;
    write_label(cells, "G19", "Center Continuous")?;
    write_label(cells, "H19", "Distributed")?;

    let mut unlocked = demo_style();
    unlocked.set_is_locked(false);
    unlocked.pattern = FillPattern::Solid;
    unlocked.fill_color = Some("FFD9EAD3".to_string());
    unlocked.background_color = Some("FFD9EAD3".to_string());
    write_text(cells, "B20", "Editable Notes", &unlocked)?;

    let mut hidden_formula = demo_style();
    hidden_formula.set_is_hidden(true);
    hidden_formula.set_number_format("0.00");
    let mut formula_cell = cells.get("C20")?;
    formula_cell.put_formula_with_cached_value("=21*2", CellValue::Number(42.0))?;
    formula_cell.set_style(hidden_formula)?;

    let mut quote_prefix = demo_style();
    quote_prefix.set_quote_prefix(true);
    write_text(cells, "D20", "00123", &quote_prefix)?;

    let mut reading_order = demo_style();
    reading_order.set_reading_order(2)?;
    reading_order.set_horizontal_alignment(HorizontalAlignment::Right);
    write_text(cells, "E20", "RTL Demo", &reading_order)?;

    let mut relative_indent = demo_style();
    relative_indent.set_horizontal_alignment(HorizontalAlignment::Left);
    relative_indent.set_relative_indent(2);
    relative_indent.set_indent_level(2);
    write_text(cells, "F20", "Indented Label", &relative_indent)?;

    let mut center_continuous = demo_style();
    center_continuous.set_horizontal_alignment(HorizontalAlignment::CenterContinuous);
    write_text(cells, "G20", "Center Across", &center_continuous)?;

    let mut distributed = demo_style();
    distributed.set_horizontal_alignment(HorizontalAlignment::Distributed);
    distributed.set_vertical_alignment(VerticalAlignment::Distributed);
    distributed.set_is_text_wrapped(true);
    write_text(cells, "H20", "Distributed text sample", &distributed)?;

    Ok(())
}

fn demo_style() -> CellStyle {
    let mut style = CellStyle::new();
    style.set_horizontal_alignment(HorizontalAlignment::Center);
    style.set_vertical_alignment(VerticalAlignment::Center);
    set_all_borders(&mut style, BorderLineStyle::Thin, "FFD0D0D0");
    style
}

fn section_name_style() -> CellStyle {
    let mut style = demo_style();
    style.get_font_mut().set_is_bold(true);
    style.pattern = FillPattern::Solid;
    style.fill_color = Some("FFD9E2F3".to_string());
    style.background_color = Some("FFD9E2F3".to_string());
    style
}

fn label_style() -> CellStyle {
    let mut style = demo_style();
    style.get_font_mut().set_is_bold(true);
    style.pattern = FillPattern::Solid;
    style.fill_color = Some("FFF3F3F3".to_string());
    style.background_color = Some("FFF3F3F3".to_string());
    style
}

fn apply_fill(style: &mut CellStyle, pattern: FillPattern, foreground: &str, background: &str) {
    style.pattern = pattern;
    style.fill_color = Some(foreground.to_string());
    style.background_color = Some(background.to_string());
}

fn set_all_borders(style: &mut CellStyle, line_style: BorderLineStyle, color: &str) {
    let mut borders = Borders::new();
    borders.get_left_mut().set_line_style(line_style);
    borders.get_left_mut().set_color(color);
    borders.get_right_mut().set_line_style(line_style);
    borders.get_right_mut().set_color(color);
    borders.get_top_mut().set_line_style(line_style);
    borders.get_top_mut().set_color(color);
    borders.get_bottom_mut().set_line_style(line_style);
    borders.get_bottom_mut().set_color(color);
    style.set_borders(borders);
}

fn write_section_name(
    cells: &mut CellsMut<'_>,
    address: &str,
    value: &str,
) -> Result<(), CellsError> {
    write_text(cells, address, value, &section_name_style())
}

fn write_label(cells: &mut CellsMut<'_>, address: &str, value: &str) -> Result<(), CellsError> {
    write_text(cells, address, value, &label_style())
}

fn write_text(
    cells: &mut CellsMut<'_>,
    address: &str,
    value: &str,
    style: &CellStyle,
) -> Result<(), CellsError> {
    let mut cell = cells.get(address)?;
    cell.put_value_string(value)?;
    cell.set_style(style.clone())
}

fn write_number(
    cells: &mut CellsMut<'_>,
    address: &str,
    value: f64,
    style: &CellStyle,
) -> Result<(), CellsError> {
    let mut cell = cells.get(address)?;
    cell.put_value_f64(value)?;
    cell.set_style(style.clone())
}

fn write_datetime(
    cells: &mut CellsMut<'_>,
    address: &str,
    value: chrono::DateTime<Utc>,
    style: &CellStyle,
) -> Result<(), CellsError> {
    let mut cell = cells.get(address)?;
    cell.put_value_date_time(value)?;
    cell.set_style(style.clone())
}

fn print_summary(cells: &Cells<'_>) -> Result<(), CellsError> {
    let font_cell = cells.get("H5")?;
    let font_style = font_cell.get_style();
    println!(
        "{} / Bold={} / Italic={} / Underline={:?}",
        font_cell.display_string_value(),
        font_style.font.is_bold,
        font_style.font.is_italic,
        font_style.font.underline
    );

    let fill_cell = cells.get("F8")?;
    println!(
        "{} / Fill={:?} / Foreground={:?}",
        fill_cell.display_string_value(),
        fill_cell.get_style().pattern,
        fill_cell.get_style().fill_color
    );

    let number_cell = cells.get("B17")?;
    println!(
        "{} / Raw={}",
        number_cell.display_string_value(),
        number_cell.get_raw_string_value()
    );

    let hidden_formula = cells.get("C20")?;
    println!(
        "{} / HiddenFormula={}",
        hidden_formula.display_string_value(),
        hidden_formula.get_style().is_hidden
    );

    Ok(())
}
