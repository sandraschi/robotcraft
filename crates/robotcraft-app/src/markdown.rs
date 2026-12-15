//! Lightweight CommonMark renderer for the Help Center (CRAFT_MENU_BAR_STANDARD 2B.2).
//!
//! Renders headings, proportional 16 px body paragraphs wrapped to a 680 px reading column,
//! bullet/numbered lists, full-width wrapping tables, fenced code blocks, inline code,
//! emphasis, strong text, and clickable links. Never prints raw markdown syntax.

use eframe::egui::{self, text::LayoutJob, Color32, FontFamily, FontId, RichText, TextFormat, Ui};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

/// Body font size at 100% zoom per CRAFT_MENU_BAR_STANDARD 2B.2.
pub const BODY_SIZE: f32 = 16.0;
/// Reading column width (~72 characters) for body paragraphs and lists.
pub const READING_WIDTH: f32 = 680.0;

#[derive(Clone)]
struct Span {
    text: String,
    bold: bool,
    italic: bool,
    code: bool,
    link: Option<String>,
}

/// Render a CommonMark document into `ui` following B.2 typography and spacing rules.
pub fn render_markdown(ui: &mut Ui, src: &str) {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);

    let parser = Parser::new_ext(src, opts);

    let mut heading: Option<HeadingLevel> = None;
    let mut in_code_block = false;
    let mut code_buf = String::new();
    let mut in_blockquote = false;

    let mut list_stack: Vec<Option<u64>> = Vec::new();
    let mut spans: Vec<Span> = Vec::new();

    let mut bold = false;
    let mut italic = false;
    let mut link_url: Option<String> = None;

    // Table accumulation
    let mut in_table = false;
    let mut in_table_head = false;
    let mut table_headers: Vec<String> = Vec::new();
    let mut table_rows: Vec<Vec<String>> = Vec::new();
    let mut current_row: Vec<String> = Vec::new();
    let mut current_cell = String::new();

    for event in parser {
        match event {
            Event::Start(tag) => match tag {
                Tag::Heading { level, .. } => {
                    flush_spans(ui, &mut spans, in_blockquote, &list_stack);
                    heading = Some(level);
                }
                Tag::Paragraph => {
                    flush_spans(ui, &mut spans, in_blockquote, &list_stack);
                }
                Tag::BlockQuote(_) => {
                    flush_spans(ui, &mut spans, in_blockquote, &list_stack);
                    in_blockquote = true;
                }
                Tag::CodeBlock(_) => {
                    flush_spans(ui, &mut spans, in_blockquote, &list_stack);
                    in_code_block = true;
                    code_buf.clear();
                }
                Tag::List(start) => {
                    flush_spans(ui, &mut spans, in_blockquote, &list_stack);
                    list_stack.push(start);
                }
                Tag::Item => {
                    flush_spans(ui, &mut spans, in_blockquote, &list_stack);
                    if let Some(Some(num)) = list_stack.last_mut() {
                        spans.push(Span {
                            text: format!("{num}. "),
                            bold: true,
                            italic: false,
                            code: false,
                            link: None,
                        });
                        *num = num.saturating_add(1);
                    } else {
                        spans.push(Span {
                            text: "- ".to_string(),
                            bold: true,
                            italic: false,
                            code: false,
                            link: None,
                        });
                    }
                }
                Tag::Strong => bold = true,
                Tag::Emphasis => italic = true,
                Tag::Link { dest_url, .. } => link_url = Some(dest_url.to_string()),
                Tag::Table(_) => {
                    flush_spans(ui, &mut spans, in_blockquote, &list_stack);
                    in_table = true;
                    table_headers.clear();
                    table_rows.clear();
                }
                Tag::TableHead => {
                    in_table_head = true;
                    current_row.clear();
                }
                Tag::TableRow => {
                    current_row.clear();
                }
                Tag::TableCell => {
                    current_cell.clear();
                }
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::Heading(_) => {
                    let level = heading.take().unwrap_or(HeadingLevel::H3);
                    let text: String = spans.drain(..).map(|s| s.text).collect();
                    if !text.trim().is_empty() {
                        ui.add_space(10.0);
                        let size = match level {
                            HeadingLevel::H1 => 22.0,
                            HeadingLevel::H2 => 19.0,
                            HeadingLevel::H3 => 17.0,
                            _ => 16.0,
                        };
                        ui.label(RichText::new(text.trim()).size(size).strong());
                        ui.add_space(4.0);
                    }
                }
                TagEnd::Paragraph => {
                    flush_spans(ui, &mut spans, in_blockquote, &list_stack);
                    ui.add_space(if list_stack.is_empty() { 10.0 } else { 6.0 });
                }
                TagEnd::BlockQuote(_) => {
                    flush_spans(ui, &mut spans, in_blockquote, &list_stack);
                    in_blockquote = false;
                    ui.add_space(8.0);
                }
                TagEnd::CodeBlock => {
                    in_code_block = false;
                    render_code_block(ui, code_buf.trim_end());
                    code_buf.clear();
                    ui.add_space(10.0);
                }
                TagEnd::List(_) => {
                    flush_spans(ui, &mut spans, in_blockquote, &list_stack);
                    list_stack.pop();
                    ui.add_space(8.0);
                }
                TagEnd::Item => {
                    flush_spans(ui, &mut spans, in_blockquote, &list_stack);
                    ui.add_space(6.0);
                }
                TagEnd::Strong => bold = false,
                TagEnd::Emphasis => italic = false,
                TagEnd::Link => link_url = None,
                TagEnd::TableCell => {
                    current_row.push(current_cell.trim().to_string());
                    current_cell.clear();
                }
                TagEnd::TableHead => {
                    in_table_head = false;
                    table_headers = std::mem::take(&mut current_row);
                }
                TagEnd::TableRow => {
                    if !in_table_head && !current_row.is_empty() {
                        table_rows.push(std::mem::take(&mut current_row));
                    }
                }
                TagEnd::Table => {
                    in_table = false;
                    render_table(ui, &table_headers, &table_rows);
                    table_headers.clear();
                    table_rows.clear();
                    ui.add_space(12.0);
                }
                _ => {}
            },
            Event::Text(text) => {
                if in_code_block {
                    code_buf.push_str(&text);
                } else if in_table {
                    current_cell.push_str(&text);
                } else {
                    spans.push(Span {
                        text: text.to_string(),
                        bold,
                        italic,
                        code: false,
                        link: link_url.clone(),
                    });
                }
            }
            Event::Code(code) => {
                if in_table {
                    current_cell.push_str(&code);
                } else {
                    spans.push(Span {
                        text: code.to_string(),
                        bold,
                        italic,
                        code: true,
                        link: link_url.clone(),
                    });
                }
            }
            Event::SoftBreak => {
                if in_table {
                    current_cell.push(' ');
                } else if !in_code_block {
                    spans.push(Span {
                        text: " ".to_string(),
                        bold,
                        italic,
                        code: false,
                        link: link_url.clone(),
                    });
                }
            }
            Event::HardBreak => {
                if in_table {
                    current_cell.push('\n');
                } else {
                    spans.push(Span {
                        text: "\n".to_string(),
                        bold,
                        italic,
                        code: false,
                        link: None,
                    });
                }
            }
            Event::Rule => {
                flush_spans(ui, &mut spans, in_blockquote, &list_stack);
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);
            }
            _ => {}
        }
    }

    flush_spans(ui, &mut spans, in_blockquote, &list_stack);
}

fn flush_spans(
    ui: &mut Ui,
    spans: &mut Vec<Span>,
    in_blockquote: bool,
    list_stack: &[Option<u64>],
) {
    if spans.is_empty() {
        return;
    }
    let taken = std::mem::take(spans);
    let indent =
        (list_stack.len().saturating_sub(1) as f32) * 16.0 + if in_blockquote { 12.0 } else { 0.0 };

    let visuals = ui.visuals();
    let main_color = visuals.text_color();
    let code_bg = visuals.code_bg_color;
    let link_color = visuals.hyperlink_color;
    let strong_color = visuals.strong_text_color();

    let mut job = LayoutJob::default();
    let max_width = (ui.available_width().min(READING_WIDTH) - indent).max(200.0);
    job.wrap.max_width = max_width;

    for span in &taken {
        let family = if span.code {
            FontFamily::Monospace
        } else {
            FontFamily::Proportional
        };
        let size = if span.code {
            BODY_SIZE - 1.5
        } else {
            BODY_SIZE
        };
        let color = if span.link.is_some() {
            link_color
        } else if span.bold {
            strong_color
        } else {
            main_color
        };
        let fmt = TextFormat {
            font_id: FontId::new(size, family),
            color,
            italics: span.italic || in_blockquote,
            background: if span.code {
                code_bg
            } else {
                Color32::TRANSPARENT
            },
            underline: if span.link.is_some() {
                egui::Stroke::new(1.0, link_color)
            } else {
                egui::Stroke::NONE
            },
            line_height: Some(BODY_SIZE * 1.45),
            ..Default::default()
        };
        job.append(&span.text, 0.0, fmt);
    }

    ui.horizontal(|ui| {
        if indent > 0.0 {
            ui.add_space(indent);
        }
        ui.add(egui::Label::new(job).wrap());
    });
}

fn render_code_block(ui: &mut Ui, code: &str) {
    let fill = ui.visuals().code_bg_color;
    egui::Frame::group(ui.style())
        .fill(fill)
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            egui::ScrollArea::horizontal().show(ui, |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(code).font(FontId::new(13.5, FontFamily::Monospace)),
                    )
                    .extend(),
                );
            });
        });
}

fn render_table(ui: &mut Ui, headers: &[String], rows: &[Vec<String>]) {
    let col_count = headers
        .len()
        .max(rows.iter().map(Vec::len).max().unwrap_or(0));
    if col_count == 0 {
        return;
    }
    let avail = ui.available_width().max(320.0);
    let col_width = ((avail - (col_count as f32) * 16.0) / (col_count as f32)).max(90.0);

    egui::Frame::group(ui.style())
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            egui::Grid::new(ui.make_persistent_id(("md_table", headers.len(), rows.len())))
                .striped(true)
                .spacing([12.0, 8.0])
                .max_col_width(col_width)
                .show(ui, |ui| {
                    if !headers.is_empty() {
                        for h in headers {
                            ui.add(
                                egui::Label::new(RichText::new(h).size(BODY_SIZE - 1.0).strong())
                                    .wrap(),
                            );
                        }
                        ui.end_row();
                    }
                    for row in rows {
                        for idx in 0..col_count {
                            let cell = row.get(idx).map(String::as_str).unwrap_or("");
                            ui.add(
                                egui::Label::new(RichText::new(cell).size(BODY_SIZE - 1.5)).wrap(),
                            );
                        }
                        ui.end_row();
                    }
                });
        });
}
