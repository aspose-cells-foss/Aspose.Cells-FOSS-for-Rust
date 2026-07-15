# Rust Samples

Runnable examples demonstrating the `aspose_cells_foss_rust` library, one per feature area.
Each sample is registered as a binary target in the workspace [`Cargo.toml`](../Cargo.toml).

## How to run

Run any sample from the repository root:

```bash
cargo run --bin sample_basic
```

Generated workbooks are written under `output/samples/` (relative to the repository root).
Each sample creates a workbook, saves it, then loads it back to demonstrate a round trip.

To build every sample at once:

```bash
cargo build --bins
```

## Sample list

| Binary | Source | Focus |
|---|---|---|
| `sample_basic` | `basic.rs` | Basic cell values, formulas, and round-trip loading |
| `sample_loading` | `loading.rs` | Load options and workbook round-trip loading |
| `sample_styles` | `styles.rs` | Style creation and inspection |
| `sample_worksheet_settings` | `worksheet_settings.rs` | Worksheet visibility, view settings, rows, columns, and merges |
| `sample_validations` | `validations.rs` | List, decimal, and custom data validations |
| `sample_conditional_formatting` | `conditional_formatting.rs` | Basic and advanced conditional formatting |
| `sample_hyperlinks_and_names` | `hyperlinks_and_names.rs` | Hyperlinks and defined names |
| `sample_page_settings` | `pagesetup.rs` | Print settings, headers/footers, margins, and breaks |
| `sample_comments` | `comments.rs` | Cell comments with authors, notes, visibility, and sizing |
| `sample_charts` | `charts.rs` | Column and line charts |
| `sample_list_objects` | `list_objects.rs` | Excel tables with styles and totals |
| `sample_pictures` | `pictures.rs` | Embedding worksheet images |
| `sample_document_properties` | `document_properties.rs` | Workbook metadata and core/extended properties |
| `sample_shapes` | `shapes.rs` | Drawing shapes such as rectangles, stars, arrows, and symbols |

## Shared code

`common.rs` is a helper module (it resolves the `output/samples/` path) shared by the
samples via `#[path = "common.rs"]`. It is not a runnable binary.
