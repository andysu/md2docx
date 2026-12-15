use docx_rs::*;
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::fs;
use std::path::Path;

struct CalloutStyle {
    label: &'static str,
    icon: &'static str,
    border_color: &'static str,
    bg_color: &'static str,
    text_color: &'static str,
}

fn get_callout_style(alert_type: &str) -> CalloutStyle {
    match alert_type {
        "NOTE" => CalloutStyle {
            label: "ПРИМІТКА",
            icon: "ⓘ",
            border_color: "007AFF",
            bg_color: "F0F6FF",
            text_color: "007AFF",
        },
        "TIP" => CalloutStyle {
            label: "ПОРАДА",
            icon: "💡",
            border_color: "34C759",
            bg_color: "F0FAF4",
            text_color: "248A3D",
        },
        "IMPORTANT" => CalloutStyle {
            label: "ВАЖЛИВО",
            icon: "❗",
            border_color: "AF52DE",
            bg_color: "FAF5FF",
            text_color: "8936B2",
        },
        "WARNING" => CalloutStyle {
            label: "ЗАСТЕРЕЖЕННЯ",
            icon: "⚠️",
            border_color: "FF9500",
            bg_color: "FFFBF2",
            text_color: "D97706",
        },
        "CAUTION" => CalloutStyle {
            label: "НЕБЕЗПЕКА",
            icon: "🛑",
            border_color: "FF3B30",
            bg_color: "FFF2F2",
            text_color: "D72318",
        },
        _ => CalloutStyle {
            label: "ПРИМІТКА",
            icon: "ⓘ",
            border_color: "007AFF",
            bg_color: "F0F6FF",
            text_color: "007AFF",
        },
    }
}

#[derive(Debug)]
pub struct ConvertStats {
    pub headings: usize,
    pub paragraphs: usize,
    pub tables: usize,
    pub code_blocks: usize,
    pub mermaid_diagrams: usize,
    pub callouts: usize,
}

pub fn convert_markdown_to_docx(
    md_text: &str,
    output_path: &Path,
    source_dir: Option<&Path>,
    reference_doc: Option<&Path>,
    verbose: bool,
) -> Result<ConvertStats, String> {
    let mut doc = if let Some(ref_path) = reference_doc {
        if verbose {
            println!("  [v] Завантаження reference DOCX шаблону: {}", ref_path.display());
        }
        let bytes = fs::read(ref_path).map_err(|e| {
            format!("Не вдалося прочитати reference DOCX '{}': {}", ref_path.display(), e)
        })?;
        let mut ref_doc = read_docx(&bytes).map_err(|e| {
            format!("Не вдалося розібрати reference DOCX '{}': {:?}", ref_path.display(), e)
        })?;
        ref_doc.document.children.clear();
        ref_doc
    } else {
        Docx::new()
    };

    let mut stats = ConvertStats {
        headings: 0,
        paragraphs: 0,
        tables: 0,
        code_blocks: 0,
        mermaid_diagrams: 0,
        callouts: 0,
    };

    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_MATH);

    let parser = Parser::new_ext(md_text, options);

    let mut current_paragraph: Option<Paragraph> = None;
    let mut heading_level: Option<u8> = None;
    let mut bold = false;
    let mut italic = false;
    let mut strike = false;
    let mut in_code_block = false;
    let mut code_lang = String::new();
    let mut code_content = String::new();

    let mut in_blockquote = false;
    let mut blockquote_events: Vec<Event<'static>> = Vec::new();

    let mut table_rows: Vec<TableRow> = Vec::new();
    let mut current_row: Vec<TableCell> = Vec::new();
    let mut is_header_row = false;

    let mut in_image = false;
    let mut image_url = String::new();
    let mut paragraph_has_content = false;

    for event in parser {
        if in_blockquote {
            match &event {
                Event::End(TagEnd::BlockQuote(_)) => {
                    in_blockquote = false;
                    render_blockquote(
                        &blockquote_events,
                        &mut doc,
                        &mut stats,
                        verbose,
                    );
                    blockquote_events.clear();
                }
                _ => {
                    blockquote_events.push(event.into_static());
                }
            }
            continue;
        }

        match event {
            Event::Start(Tag::BlockQuote(_)) => {
                in_blockquote = true;
                blockquote_events.clear();
            }
            Event::Start(Tag::Heading { level, .. }) => {
                let lvl_num = match level {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    HeadingLevel::H4 => 4,
                    HeadingLevel::H5 => 5,
                    HeadingLevel::H6 => 6,
                };
                stats.headings += 1;
                heading_level = Some(lvl_num);
                current_paragraph = Some(
                    Paragraph::new()
                        .style(&format!("Heading{}", lvl_num))
                        .line_spacing(LineSpacing::new().before(160).after(80)),
                );
            }
            Event::End(TagEnd::Heading(_)) => {
                heading_level = None;
                if let Some(p) = current_paragraph.take() {
                    doc = doc.add_paragraph(p);
                }
            }
            Event::Start(Tag::Paragraph) => {
                paragraph_has_content = false;
                current_paragraph = Some(
                    Paragraph::new()
                        .line_spacing(LineSpacing::new().before(40).after(100)),
                );
            }
            Event::End(TagEnd::Paragraph) => {
                if let Some(p) = current_paragraph.take() {
                    if paragraph_has_content {
                        stats.paragraphs += 1;
                        doc = doc.add_paragraph(p);
                    }
                }
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                in_image = true;
                image_url = dest_url.to_string();
            }
            Event::End(TagEnd::Image) => {
                in_image = false;
                if !image_url.is_empty() {
                    let img_path = resolve_local_path(source_dir, &image_url);
                    if img_path.exists() {
                        if let Ok(bytes) = std::fs::read(&img_path) {
                            let (w_emu, h_emu) = scale_image_emu(&bytes);
                            if verbose {
                                println!("  [v] Вбудовування зображення у DOCX: {}", img_path.display());
                            }
                            let pic = Pic::new(&bytes).size(w_emu, h_emu);
                            let p = Paragraph::new()
                                .align(AlignmentType::Center)
                                .line_spacing(LineSpacing::new().before(140).after(140))
                                .add_run(Run::new().add_image(pic));
                            doc = doc.add_paragraph(p);
                        }
                    } else if verbose {
                        eprintln!("  [!] Зображення для DOCX не знайдено: {}", img_path.display());
                    }
                    image_url.clear();
                }
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                in_code_block = true;
                code_lang = match kind {
                    pulldown_cmark::CodeBlockKind::Fenced(lang) => lang.to_string(),
                    _ => String::new(),
                };
                code_content.clear();
            }
            Event::End(TagEnd::CodeBlock) => {
                in_code_block = false;
                let lang_clean = code_lang.trim().to_lowercase();
                if lang_clean == "mermaid" {
                    stats.mermaid_diagrams += 1;
                    if let Some(png_bytes) = crate::mermaid::render_mermaid(&code_content, verbose) {
                        let (w_emu, h_emu) = scale_image_emu(&png_bytes);
                        let pic = Pic::new(&png_bytes).size(w_emu, h_emu);
                        let p = Paragraph::new()
                            .align(AlignmentType::Center)
                            .line_spacing(LineSpacing::new().before(120).after(120))
                            .add_run(Run::new().add_image(pic));
                        doc = doc.add_paragraph(p);
                    } else {
                        doc = render_code_block_box(doc, &code_content, &code_lang);
                    }
                } else {
                    stats.code_blocks += 1;
                    doc = render_code_block_box(doc, &code_content, &code_lang);
                }
            }
            Event::Start(Tag::Table(_)) => {
                stats.tables += 1;
                table_rows.clear();
            }
            Event::End(TagEnd::Table) => {
                if !table_rows.is_empty() {
                    let max_cols = table_rows.iter().map(|r| r.cells.len()).max().unwrap_or(1).max(1);
                    let col_w = 9000usize / max_cols;
                    let tbl = Table::new(table_rows.clone())
                        .width(9000, WidthType::Dxa)
                        .set_grid(vec![col_w; max_cols])
                        .margins(TableCellMargins::new().margin(100, 150, 100, 150));
                    doc = doc.add_table(tbl);
                }
                table_rows.clear();
            }
            Event::Start(Tag::TableHead) => {
                is_header_row = true;
                current_row.clear();
            }
            Event::End(TagEnd::TableHead) => {
                is_header_row = false;
                if !current_row.is_empty() {
                    table_rows.push(TableRow::new(current_row.clone()).cant_split());
                    current_row.clear();
                }
            }
            Event::Start(Tag::TableRow) => {
                current_row.clear();
            }
            Event::End(TagEnd::TableRow) => {
                if !current_row.is_empty() {
                    table_rows.push(TableRow::new(current_row.clone()).cant_split());
                    current_row.clear();
                }
            }
            Event::Start(Tag::TableCell) => {
                current_paragraph = Some(Paragraph::new().line_spacing(LineSpacing::new().before(0).after(0)));
            }
            Event::End(TagEnd::TableCell) => {
                let p = current_paragraph.take().unwrap_or_default();
                let mut cell = TableCell::new().add_paragraph(p);
                if is_header_row {
                    cell = cell.shading(Shading::new().fill("E7E7E7"));
                }
                current_row.push(cell);
            }
            Event::Start(Tag::Item) => {
                current_paragraph = Some(
                    Paragraph::new()
                        .indent(Some(360), None, None, None)
                        .line_spacing(LineSpacing::new().before(20).after(40)),
                );
            }
            Event::End(TagEnd::Item) => {
                if let Some(p) = current_paragraph.take() {
                    doc = doc.add_paragraph(p);
                }
            }
            Event::Text(txt) => {
                if in_code_block {
                    code_content.push_str(&txt);
                } else if in_image {
                    // skip alt text in paragraph
                } else if let Some(p) = current_paragraph.take() {
                    if !txt.trim().is_empty() {
                        paragraph_has_content = true;
                    }
                    let mut r = Run::new().add_text(txt.as_ref());
                    if let Some(lvl) = heading_level {
                        let half_pts = match lvl {
                            1 => 36,
                            2 => 30,
                            3 => 26,
                            4 => 22,
                            _ => 20,
                        };
                        r = r.bold().size(half_pts).color("0F172A");
                    } else if bold || is_header_row {
                        r = r.bold();
                    }
                    if italic {
                        r = r.italic();
                    }
                    if strike {
                        r = r.strike();
                    }
                    current_paragraph = Some(p.add_run(r));
                }
            }
            Event::Code(code) => {
                if let Some(p) = current_paragraph.take() {
                    paragraph_has_content = true;
                    let r = Run::new()
                        .add_text(code.as_ref())
                        .fonts(RunFonts::new().ascii("Consolas").hi_ansi("Consolas"))
                        .size(19)
                        .color("0F172A");
                    current_paragraph = Some(p.add_run(r));
                }
            }
            Event::InlineMath(math) | Event::DisplayMath(math) => {
                if let Some(p) = current_paragraph.take() {
                    let r = Run::new().add_text(&format!("[формула: {}]", math)).italic();
                    current_paragraph = Some(p.add_run(r));
                }
            }
            Event::Start(Tag::Emphasis) => italic = true,
            Event::End(TagEnd::Emphasis) => italic = false,
            Event::Start(Tag::Strong) => bold = true,
            Event::End(TagEnd::Strong) => bold = false,
            Event::Start(Tag::Strikethrough) => strike = true,
            Event::End(TagEnd::Strikethrough) => strike = false,
            Event::SoftBreak | Event::HardBreak => {
                if let Some(p) = current_paragraph.take() {
                    current_paragraph = Some(p.add_run(Run::new().add_break(BreakType::TextWrapping)));
                }
            }
            _ => {}
        }
    }

    if verbose {
        println!("  [v] Побудова DOCX дерева: {} абзаців, {} заголовків, {} таблиць", stats.paragraphs, stats.headings, stats.tables);
    }

    if let Some(parent) = output_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut file = fs::File::create(output_path)
        .map_err(|e| format!("Не вдалося створити {}: {}", output_path.display(), e))?;

    let mut xml_docx = doc.build();
    xml_docx.document = inject_tbl_header(xml_docx.document);
    xml_docx
        .pack(&mut file)
        .map_err(|e| format!("Помилка генерації DOCX: {}", e))?;

    if verbose {
        if let Ok(meta) = fs::metadata(output_path) {
            println!("  [v] Пакет DOCX збережено: {} (розмір: {} байт)", output_path.display(), meta.len());
        }
    }

    Ok(stats)
}

fn scale_image_emu(bytes: &[u8]) -> (u32, u32) {
    if let Ok(dyn_img) = image::load_from_memory(bytes) {
        use image::GenericImageView;
        let (w, h) = dyn_img.dimensions();
        if w > 0 && h > 0 {
            let scale_w = 5_760_000_f64 / w as f64;
            let scale_h = 7_560_000_f64 / h as f64;
            let scale = scale_w.min(scale_h);
            return ((w as f64 * scale) as u32, (h as f64 * scale) as u32);
        }
    }
    (500 * 9525, 280 * 9525)
}

pub fn decode_percent_path(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (
                (bytes[i + 1] as char).to_digit(16),
                (bytes[i + 2] as char).to_digit(16),
            ) {
                out.push(((hi << 4) | lo) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| input.to_string())
}

pub fn resolve_local_path(base_dir: Option<&Path>, rel: &str) -> std::path::PathBuf {
    let raw_path = match base_dir {
        Some(dir) => dir.join(rel),
        None => std::path::PathBuf::from(rel),
    };
    if raw_path.exists() {
        return raw_path;
    }
    let decoded = decode_percent_path(rel);
    if decoded != rel {
        let decoded_path = match base_dir {
            Some(dir) => dir.join(&decoded),
            None => std::path::PathBuf::from(&decoded),
        };
        if decoded_path.exists() {
            return decoded_path;
        }
    }
    raw_path
}

fn inject_tbl_header(document_xml: Vec<u8>) -> Vec<u8> {
    let Ok(xml_str) = String::from_utf8(document_xml.clone()) else {
        return document_xml;
    };
    let mut out = String::with_capacity(xml_str.len() + 256);
    let mut rest = xml_str.as_str();

    while let Some(tr_start) = rest.find("<w:tr") {
        let after_tag = rest[tr_start + 5..].chars().next();
        if !matches!(after_tag, Some('>') | Some(' ')) {
            out.push_str(&rest[..tr_start + 5]);
            rest = &rest[tr_start + 5..];
            continue;
        }
        out.push_str(&rest[..tr_start]);
        rest = &rest[tr_start..];
        if let Some(tr_end) = rest.find("</w:tr>") {
            let row_end = tr_end + "</w:tr>".len();
            let row_xml = &rest[..row_end];
            if row_xml.contains("w:cantSplit")
                && row_xml.contains("w:fill=\"E7E7E7\"")
                && !row_xml.contains("w:tblHeader")
            {
                if let Some(pos) = row_xml.find("</w:trPr>") {
                    out.push_str(&row_xml[..pos]);
                    out.push_str("<w:tblHeader />");
                    out.push_str(&row_xml[pos..]);
                } else {
                    out.push_str(row_xml);
                }
            } else {
                out.push_str(row_xml);
            }
            rest = &rest[row_end..];
        } else {
            break;
        }
    }
    out.push_str(rest);
    out.into_bytes()
}

fn render_code_block_box(doc: Docx, code: &str, lang: &str) -> Docx {
    let mut cell = TableCell::new()
        .shading(Shading::new().fill("F8FAFC"))
        .set_border(
            TableCellBorder::new(TableCellBorderPosition::Left)
                .border_type(BorderType::Single)
                .size(4)
                .color("E2E8F0"),
        )
        .set_border(
            TableCellBorder::new(TableCellBorderPosition::Top)
                .border_type(BorderType::Single)
                .size(4)
                .color("E2E8F0"),
        )
        .set_border(
            TableCellBorder::new(TableCellBorderPosition::Right)
                .border_type(BorderType::Single)
                .size(4)
                .color("E2E8F0"),
        )
        .set_border(
            TableCellBorder::new(TableCellBorderPosition::Bottom)
                .border_type(BorderType::Single)
                .size(4)
                .color("E2E8F0"),
        );

    if !lang.trim().is_empty() {
        let p_lang = Paragraph::new()
            .align(AlignmentType::Right)
            .line_spacing(LineSpacing::new().before(0).after(40))
            .add_run(
                Run::new()
                    .add_text(lang.trim().to_uppercase())
                    .size(16)
                    .color("94A3B8"),
            );
        cell = cell.add_paragraph(p_lang);
    }

    for line in code.lines() {
        let line_txt = if line.is_empty() { " " } else { line };
        let p_line = Paragraph::new()
            .line_spacing(LineSpacing::new().before(0).after(0))
            .add_run(
                Run::new()
                    .add_text(line_txt)
                    .fonts(RunFonts::new().ascii("Consolas").hi_ansi("Consolas"))
                    .size(18)
                    .color("1E293B"),
            );
        cell = cell.add_paragraph(p_line);
    }

    let table = Table::new(vec![TableRow::new(vec![cell.width(9000, WidthType::Dxa)])])
        .width(9000, WidthType::Dxa)
        .set_grid(vec![9000])
        .margins(TableCellMargins::new().margin(120, 180, 120, 180));
    doc.add_table(table)
}

fn render_blockquote(
    events: &[Event<'static>],
    doc: &mut Docx,
    stats: &mut ConvertStats,
    verbose: bool,
) {
    let mut full_text = String::new();
    for ev in events {
        if let Event::Text(t) = ev {
            full_text.push_str(t);
        }
    }

    let alert_types = ["NOTE", "TIP", "IMPORTANT", "WARNING", "CAUTION"];
    let mut detected_type = None;
    for &at in &alert_types {
        let marker = format!("[!{}]", at);
        if full_text.trim_start().starts_with(&marker) {
            detected_type = Some(at);
            break;
        }
    }

    if let Some(at) = detected_type {
        stats.callouts += 1;
        let style = get_callout_style(at);
        if verbose {
            println!("  [v] Стилізація Callout-блоку [!{}] -> {}", at, style.label);
        }
        let cell = TableCell::new()
            .shading(Shading::new().fill(style.bg_color))
            .set_border(
                TableCellBorder::new(TableCellBorderPosition::Left)
                    .border_type(BorderType::Single)
                    .size(24)
                    .color(style.border_color),
            )
            .clear_border(TableCellBorderPosition::Top)
            .clear_border(TableCellBorderPosition::Right)
            .clear_border(TableCellBorderPosition::Bottom);

        let p_title = Paragraph::new()
            .line_spacing(LineSpacing::new().before(20).after(40))
            .add_run(
                Run::new()
                    .add_text(&format!("{}  {}", style.icon, style.label))
                    .bold()
                    .size(19)
                    .color(style.text_color),
            );

        let mut inner_cell = cell.add_paragraph(p_title);

        let marker = format!("[!{}]", at);
        let mut skipped_marker = false;
        let mut current_p = Paragraph::new().line_spacing(LineSpacing::new().before(20).after(40));

        for ev in events {
            match ev {
                Event::Text(t) => {
                    let mut text_to_add = t.as_ref();
                    if !skipped_marker && text_to_add.contains(&marker) {
                        text_to_add = text_to_add.replace(&marker, "").trim_start().to_string().leak();
                        skipped_marker = true;
                    }
                    if !text_to_add.trim().is_empty() {
                        current_p = current_p.add_run(Run::new().add_text(text_to_add));
                    }
                }
                Event::Code(c) => {
                    current_p = current_p.add_run(
                        Run::new()
                            .add_text(c.as_ref())
                            .fonts(RunFonts::new().ascii("Consolas").hi_ansi("Consolas"))
                            .size(19),
                    );
                }
                Event::End(TagEnd::Paragraph) => {
                    inner_cell = inner_cell.add_paragraph(current_p);
                    current_p = Paragraph::new().line_spacing(LineSpacing::new().before(20).after(40));
                }
                _ => {}
            }
        }
        if !current_p.raw_text().is_empty() {
            inner_cell = inner_cell.add_paragraph(current_p);
        }

        let table = Table::new(vec![TableRow::new(vec![inner_cell.width(9000, WidthType::Dxa)])])
            .width(9000, WidthType::Dxa)
            .set_grid(vec![9000])
            .margins(TableCellMargins::new().margin(140, 200, 140, 200));
        *doc = doc.clone().add_table(table);
    } else {
        let mut p = Paragraph::new()
            .indent(Some(360), None, None, None)
            .line_spacing(LineSpacing::new().before(40).after(40));
        for ev in events {
            match ev {
                Event::Text(t) => {
                    p = p.add_run(Run::new().add_text(t.as_ref()).italic());
                }
                Event::Code(c) => {
                    p = p.add_run(
                        Run::new()
                            .add_text(c.as_ref())
                            .fonts(RunFonts::new().ascii("Consolas").hi_ansi("Consolas"))
                            .size(19),
                    );
                }
                _ => {}
            }
        }
        *doc = doc.clone().add_paragraph(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_convert_markdown_to_docx_basic_and_reference_doc() {
        let tmp_dir = std::env::temp_dir().join(format!("md2docx_conv_test_{}", std::process::id()));
        fs::create_dir_all(&tmp_dir).unwrap();

        let ref_path = tmp_dir.join("ref.docx");
        let ref_doc = Docx::new().add_paragraph(Paragraph::new().add_run(Run::new().add_text("TEMPLATE_PLACEHOLDER")));
        let ref_file = fs::File::create(&ref_path).unwrap();
        ref_doc.build().pack(ref_file).unwrap();

        let md = "# Заголовок\n\nЗвичайний абзац.\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n> [!NOTE]\n> Важлива примітка\n\n```rust\nfn main() {}\n```\n";
        let out_path = tmp_dir.join("out.docx");
        let stats = convert_markdown_to_docx(md, &out_path, Some(&tmp_dir), Some(&ref_path), false).unwrap();

        assert_eq!(stats.headings, 1);
        assert_eq!(stats.tables, 1);
        assert_eq!(stats.callouts, 1);
        assert_eq!(stats.code_blocks, 1);
        assert!(out_path.exists());

        let out_bytes = fs::read(&out_path).unwrap();
        let parsed = read_docx(&out_bytes).unwrap();
        let has_placeholder = parsed.document.children.iter().any(|c| match c {
            DocumentChild::Paragraph(p) => p.raw_text().contains("TEMPLATE_PLACEHOLDER"),
            _ => false,
        });
        assert!(!has_placeholder, "Placeholder text from reference docx must be cleared");

        let _ = fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn test_multipage_table_cant_split_and_tbl_header() {
        let mut rows = String::from("| Колонка 1 | Колонка 2 |\n|---|---|\n");
        for i in 1..=30 {
            rows.push_str(&format!("| Рядок {} | Значення {} |\n", i, i * 10));
        }
        let tmp_dir = std::env::temp_dir().join(format!("md2docx_tbl_test_{}", std::process::id()));
        fs::create_dir_all(&tmp_dir).unwrap();
        let out_path = tmp_dir.join("multipage_table.docx");

        let stats = convert_markdown_to_docx(&rows, &out_path, Some(&tmp_dir), None, false).unwrap();
        assert_eq!(stats.tables, 1);

        let xml_out = std::process::Command::new("unzip")
            .args(["-p", out_path.to_str().unwrap(), "word/document.xml"])
            .output()
            .expect("unzip must be available to inspect word/document.xml");
        assert!(xml_out.status.success(), "Failed to extract word/document.xml");
        let doc_xml = String::from_utf8(xml_out.stdout).unwrap();
        assert_eq!(doc_xml.matches("w:cantSplit").count(), 31, "All 31 table rows must have w:cantSplit");
        assert_eq!(doc_xml.matches("w:tblHeader").count(), 1, "Only the header row must have w:tblHeader");

        let _ = fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn test_decode_percent_path_and_resolve_image() {
        assert_eq!(decode_percent_path("photo/File%208.jpeg"), "photo/File 8.jpeg");
        assert_eq!(
            decode_percent_path("photo/%D0%A4%D0%BE%D1%82%D0%BE%201.png"),
            "photo/Фото 1.png"
        );

        let tmp_dir = std::env::temp_dir().join(format!("md2docx_pct_test_{}", std::process::id()));
        let photo_dir = tmp_dir.join("photo");
        fs::create_dir_all(&photo_dir).unwrap();
        let real_file = photo_dir.join("File 8.png");
        fs::write(&real_file, b"fake").unwrap();

        let resolved = resolve_local_path(Some(&tmp_dir), "photo/File%208.png");
        assert_eq!(resolved, real_file);

        let _ = fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn test_docx_table_width_blockquote_code_and_scale_image() {
        let mut tall_png = Vec::new();
        {
            let img = image::RgbImage::from_pixel(400, 1200, image::Rgb([10, 20, 30]));
            image::DynamicImage::ImageRgb8(img)
                .write_to(&mut std::io::Cursor::new(&mut tall_png), image::ImageOutputFormat::Png)
                .unwrap();
        }
        let (w_emu, h_emu) = scale_image_emu(&tall_png);
        assert!(h_emu <= 7_560_000 && w_emu < 5_760_000, "Tall image must scale by height: {}x{}", w_emu, h_emu);

        let tmp_dir = std::env::temp_dir().join(format!("md2docx_layout_test_{}", std::process::id()));
        fs::create_dir_all(&tmp_dir).unwrap();
        let out_path = tmp_dir.join("layout.docx");
        let md = "# Заголовок 1\n\n> Цитата з `BMS` кодом\n\n| Код | Опис |\n|---|---|\n| A | Тест |\n";
        convert_markdown_to_docx(md, &out_path, Some(&tmp_dir), None, false).unwrap();

        let xml_out = std::process::Command::new("unzip")
            .args(["-p", out_path.to_str().unwrap(), "word/document.xml"])
            .output()
            .unwrap();
        let doc_xml = String::from_utf8(xml_out.stdout).unwrap();
        assert!(doc_xml.contains("w:tblW w:w=\"9000\""), "Table width must be 9000 dxa");
        assert!(doc_xml.contains("BMS"), "Inline code inside blockquote must be preserved");

        let _ = fs::remove_dir_all(&tmp_dir);
    }
}
