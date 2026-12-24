use mypub_model::{
    Color, Emu, ListSpec, MailMergeRecord, ObjectId, ObjectKind, Publication, Rect,
    StoryId, TabAlign, TabLeader, TextAlign, TextBoxData, TextFitMode, VerticalAlign, WrapMode,
};
use crate::{hyphenation_points, measure_text_emu};

/// Obstacle around which text wraps on a page.
#[derive(Debug, Clone)]
pub struct TextWrapObstacle {
    pub object_id: ObjectId,
    pub mode: WrapMode,
    pub inflated_bounds: Rect,
    /// Optional tight polygon in page EMU coordinates.
    pub polygon: Option<Vec<(f64, f64)>>,
}

#[derive(Debug, Clone)]
pub struct LaidOutSpan {
    pub text: String,
    pub x: Emu,
    pub width: Emu,
    pub font_family: String,
    pub font_size_pt: f32,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub subscript: bool,
    pub superscript: bool,
    pub color: Color,
    pub tracking_em: f32,
    pub leader: Option<(TabLeader, Emu, Emu)>,
}

#[derive(Debug, Clone)]
pub struct DropCapLayout {
    pub text: String,
    pub x: Emu,
    pub y: Emu,
    pub width: Emu,
    pub height: Emu,
    pub font_family: String,
    pub font_size_pt: f32,
    pub color: Color,
}

#[derive(Debug, Clone)]
pub struct LaidOutLine {
    pub x: Emu,
    pub y: Emu,
    pub baseline_y: Emu,
    pub width: Emu,
    pub height: Emu,
    pub align: TextAlign,
    pub paragraph_index: usize,
    pub is_para_end: bool,
    pub spans: Vec<LaidOutSpan>,
}

#[derive(Debug, Clone)]
pub struct FrameLayout {
    pub frame_id: ObjectId,
    pub lines: Vec<LaidOutLine>,
    pub drop_caps: Vec<DropCapLayout>,
    pub has_overflow: bool,
    pub effective_font_scale: f32,
    pub needed_height: Emu,
}

#[derive(Debug, Clone)]
pub struct StoryLayout {
    pub story_id: StoryId,
    pub frames: Vec<FrameLayout>,
    pub has_overflow: bool,
}

#[derive(Debug, Clone)]
struct StyledToken {
    text: String,
    is_space: bool,
    is_tab: bool,
    font_family: String,
    font_size_pt: f32,
    bold: bool,
    italic: bool,
    underline: bool,
    strikethrough: bool,
    subscript: bool,
    superscript: bool,
    color: Color,
    tracking_em: f32,
}

#[derive(Debug, Clone)]
struct PreparedParagraph {
    index: usize,
    align: TextAlign,
    space_before: Emu,
    space_after: Emu,
    line_spacing: f32,
    first_line_indent: Emu,
    left_indent: Emu,
    right_indent: Emu,
    base_size_pt: f32,
    base_font: String,
    base_color: Color,
    hyphenate: bool,
    snap_to_baseline: bool,
    list_prefix: Option<String>,
    drop_cap: Option<(String, u8, String, Emu, Color)>,
    tab_stops: Vec<mypub_model::TabStop>,
    tokens: Vec<StyledToken>,
}

fn prepare_paragraphs(doc: &Publication, story_id: StoryId, font_scale: f32) -> Vec<PreparedParagraph> {
    let Some(story) = doc.get_story(story_id) else {
        return Vec::new();
    };
    let merge_record: Option<&MailMergeRecord> = if doc.mail_merge.preview_enabled {
        doc.mail_merge.active_record()
    } else {
        None
    };

    let mut prepared = Vec::with_capacity(story.paragraphs.len());
    let mut num_counter: u32 = 1;

    for (p_idx, para) in story.paragraphs.iter().enumerate() {
        let style = doc.get_style(&para.style_name);
        let align = para.align.unwrap_or(style.align);
        let space_before = Emu::from_pt(para.space_before_pt.unwrap_or(style.space_before_pt) as f64);
        let space_after = Emu::from_pt(para.space_after_pt.unwrap_or(style.space_after_pt) as f64);
        let line_spacing = para.line_spacing.unwrap_or(style.line_spacing).max(0.8);
        let first_line_indent = para.first_line_indent.unwrap_or(style.first_line_indent);
        let left_indent = para.left_indent.unwrap_or(style.left_indent);
        let right_indent = para.right_indent.unwrap_or(style.right_indent);

        let list_prefix = match &para.list {
            ListSpec::None => {
                num_counter = 1;
                None
            }
            ListSpec::Bullet { glyph } => {
                num_counter = 1;
                Some(format!("{} ", glyph))
            }
            ListSpec::Numbered { start } => {
                if p_idx == 0 || matches!(story.paragraphs.get(p_idx.saturating_sub(1)).map(|p| &p.list), Some(ListSpec::None) | None) {
                    num_counter = *start;
                }
                let s = format!("{}. ", num_counter);
                num_counter += 1;
                Some(s)
            }
        };

        let mut drop_cap_spec = None;
        let mut drop_chars_remaining = para.drop_cap.as_ref().map(|d| d.chars as usize).unwrap_or(0);
        let mut drop_collected = String::new();

        let mut tokens = Vec::new();
        for run in &para.runs {
            let mut raw = if let Some(rec) = merge_record {
                mypub_model::MailMergeData::resolve_text(&run.text, rec)
            } else {
                run.text.clone()
            };
            let all_caps = run.all_caps.unwrap_or(style.all_caps);
            let small_caps = run.small_caps.unwrap_or(style.small_caps);
            if all_caps || small_caps {
                raw = raw.to_uppercase();
            }
            if drop_chars_remaining > 0 && !raw.is_empty() {
                let mut rest = String::new();
                for ch in raw.chars() {
                    if drop_chars_remaining > 0 {
                        drop_collected.push(ch);
                        drop_chars_remaining -= 1;
                    } else {
                        rest.push(ch);
                    }
                }
                raw = rest;
            }

            let font_family = run
                .font_family
                .clone()
                .unwrap_or_else(|| resolve_scheme_font(&style.font_family, &doc.font_scheme));
            let base_pt = run.font_size_pt.unwrap_or(style.font_size_pt);
            let font_size_pt = (base_pt * font_scale).max(4.0) * if small_caps { 0.85 } else { 1.0 };
            let bold = run.bold.unwrap_or(style.bold);
            let italic = run.italic.unwrap_or(style.italic);
            let underline = run.underline.unwrap_or(style.underline);
            let strikethrough = run.strikethrough.unwrap_or(style.strikethrough);
            let subscript = run.subscript.unwrap_or(style.subscript);
            let superscript = run.superscript.unwrap_or(style.superscript);
            let color = run.color.clone().unwrap_or_else(|| style.color.clone());
            let tracking_em = run.tracking_em.unwrap_or(style.tracking_em);

            // Split into word / space / tab tokens
            let mut buf = String::new();
            for ch in raw.chars() {
                if ch == ' ' || ch == '\t' {
                    if !buf.is_empty() {
                        tokens.push(StyledToken {
                            text: std::mem::take(&mut buf),
                            is_space: false,
                            is_tab: false,
                            font_family: font_family.clone(),
                            font_size_pt,
                            bold,
                            italic,
                            underline,
                            strikethrough,
                            subscript,
                            superscript,
                            color: color.clone(),
                            tracking_em,
                        });
                    }
                    tokens.push(StyledToken {
                        text: ch.to_string(),
                        is_space: ch == ' ',
                        is_tab: ch == '\t',
                        font_family: font_family.clone(),
                        font_size_pt,
                        bold,
                        italic,
                        underline,
                        strikethrough,
                        subscript,
                        superscript,
                        color: color.clone(),
                        tracking_em,
                    });
                } else {
                    buf.push(ch);
                }
            }
            if !buf.is_empty() {
                tokens.push(StyledToken {
                    text: buf,
                    is_space: false,
                    is_tab: false,
                    font_family,
                    font_size_pt,
                    bold,
                    italic,
                    underline,
                    strikethrough,
                    subscript,
                    superscript,
                    color,
                    tracking_em,
                });
            }
        }

        if let Some(dc) = &para.drop_cap {
            if !drop_collected.is_empty() {
                drop_cap_spec = Some((
                    drop_collected,
                    dc.lines.clamp(2, 6),
                    dc.font_family.clone().unwrap_or_else(|| doc.font_scheme.heading_font.clone()),
                    dc.distance,
                    dc.color.clone().unwrap_or_else(|| style.color.clone()),
                ));
            }
        }

        prepared.push(PreparedParagraph {
            index: p_idx,
            align,
            space_before,
            space_after,
            line_spacing,
            first_line_indent,
            left_indent,
            right_indent,
            base_size_pt: (style.font_size_pt * font_scale).max(4.0),
            base_font: resolve_scheme_font(&style.font_family, &doc.font_scheme),
            base_color: style.color.clone(),
            hyphenate: style.hyphenate,
            snap_to_baseline: style.snap_to_baseline,
            list_prefix,
            drop_cap: drop_cap_spec,
            tab_stops: para.tab_stops.clone(),
            tokens,
        });
    }
    prepared
}

fn resolve_scheme_font(font: &str, scheme: &mypub_model::FontScheme) -> String {
    if font.eq_ignore_ascii_case("Calibri") || font.eq_ignore_ascii_case("Body") {
        scheme.body_font.clone()
    } else if font.eq_ignore_ascii_case("Heading") {
        scheme.heading_font.clone()
    } else {
        font.to_string()
    }
}

/// Computes open horizontal intervals `[left, right]` on a vertical band `[y_top, y_bottom]`
/// after subtracting all intersecting wrap obstacles.
fn available_spans_for_band(
    col_left: Emu,
    col_right: Emu,
    y_top: Emu,
    y_bottom: Emu,
    obstacles: &[TextWrapObstacle],
) -> Vec<(Emu, Emu)> {
    let mut blocked: Vec<(Emu, Emu)> = Vec::new();
    for obs in obstacles {
        if obs.mode == WrapMode::None {
            continue;
        }
        let b = obs.inflated_bounds;
        if y_bottom <= b.top() || y_top >= b.bottom() {
            continue;
        }
        if b.right() <= col_left || b.left() >= col_right {
            continue;
        }
        match obs.mode {
            WrapMode::TopAndBottom => {
                blocked.push((col_left, col_right));
            }
            WrapMode::Square => {
                blocked.push((b.left().max(col_left), b.right().min(col_right)));
            }
            WrapMode::Tight | WrapMode::Through => {
                if let Some(poly) = &obs.polygon {
                    let y_mid = (y_top.0 as f64 + y_bottom.0 as f64) * 0.5;
                    if let Some((min_x, max_x)) = polygon_scanline_span(poly, y_mid) {
                        let l = Emu(min_x.round() as i64).max(col_left);
                        let r = Emu(max_x.round() as i64).min(col_right);
                        if r > l {
                            blocked.push((l, r));
                        }
                    }
                } else {
                    blocked.push((b.left().max(col_left), b.right().min(col_right)));
                }
            }
            WrapMode::None => {}
        }
    }

    if blocked.is_empty() {
        return vec![(col_left, col_right)];
    }

    blocked.sort_by_key(|&(l, _)| l);
    let mut free = Vec::new();
    let mut cursor = col_left;
    for (bl, br) in blocked {
        if bl > cursor + Emu::from_pt(12.0) {
            free.push((cursor, bl));
        }
        if br > cursor {
            cursor = br;
        }
    }
    if col_right > cursor + Emu::from_pt(12.0) {
        free.push((cursor, col_right));
    }
    free
}

fn polygon_scanline_span(poly: &[(f64, f64)], y: f64) -> Option<(f64, f64)> {
    if poly.len() < 3 {
        return None;
    }
    let mut xs = Vec::new();
    for i in 0..poly.len() {
        let (x1, y1) = poly[i];
        let (x2, y2) = poly[(i + 1) % poly.len()];
        if (y1 <= y && y2 > y) || (y2 <= y && y1 > y) {
            let t = (y - y1) / (y2 - y1);
            xs.push(x1 + t * (x2 - x1));
        }
    }
    if xs.len() < 2 {
        return None;
    }
    let min_x = xs.iter().copied().fold(f64::INFINITY, f64::min);
    let max_x = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    Some((min_x, max_x))
}

/// Lay out a Story across all its linked TextBox frames on their respective pages.
pub fn layout_story(
    doc: &Publication,
    story_id: StoryId,
    obstacles_by_page: &[(usize, Vec<TextWrapObstacle>)],
) -> StoryLayout {
    let Some(story) = doc.get_story(story_id) else {
        return StoryLayout {
            story_id,
            frames: Vec::new(),
            has_overflow: false,
        };
    };

    // Collect frame descriptors
    let mut frame_specs: Vec<(usize, ObjectId, Rect, TextBoxData)> = Vec::new();
    for &fid in &story.linked_frames {
        if let Some((p_idx, obj)) = doc.find_object(fid) {
            if let ObjectKind::TextBox(tb) = &obj.kind {
                frame_specs.push((p_idx, fid, obj.bounds, tb.clone()));
            }
        }
    }
    if frame_specs.is_empty() {
        return StoryLayout {
            story_id,
            frames: Vec::new(),
            has_overflow: false,
        };
    }

    // Check if the first frame specifies AutoFit (BestFit or ShrinkOnOverflow)
    let fit_mode = frame_specs[0].3.fit_mode;
    let initial = layout_story_with_scale(doc, story_id, &frame_specs, obstacles_by_page, 1.0);

    match fit_mode {
        TextFitMode::ShrinkOnOverflow if initial.has_overflow => {
            let mut low = 0.35f32;
            let mut high = 1.0f32;
            let mut best = initial;
            for _ in 0..7 {
                let mid = (low + high) * 0.5;
                let attempt = layout_story_with_scale(doc, story_id, &frame_specs, obstacles_by_page, mid);
                if attempt.has_overflow {
                    high = mid;
                } else {
                    best = attempt;
                    low = mid;
                }
            }
            best
        }
        TextFitMode::BestFit => {
            let mut low = 0.35f32;
            let mut high = 2.4f32;
            let mut best = initial;
            for _ in 0..8 {
                let mid = (low + high) * 0.5;
                let attempt = layout_story_with_scale(doc, story_id, &frame_specs, obstacles_by_page, mid);
                if attempt.has_overflow {
                    high = mid;
                } else {
                    best = attempt;
                    low = mid;
                }
            }
            best
        }
        _ => initial,
    }
}

fn layout_story_with_scale(
    doc: &Publication,
    story_id: StoryId,
    frame_specs: &[(usize, ObjectId, Rect, TextBoxData)],
    obstacles_by_page: &[(usize, Vec<TextWrapObstacle>)],
    font_scale: f32,
) -> StoryLayout {
    let paragraphs = prepare_paragraphs(doc, story_id, font_scale);

    // Cursor into paragraphs + token index
    let mut p_idx = 0usize;
    let mut tok_idx = 0usize;
    let mut is_para_start = true;
    let mut drop_cap_remaining_lines: u8 = 0;
    let mut drop_cap_width = Emu::ZERO;

    let mut frame_layouts = Vec::with_capacity(frame_specs.len());

    for (page_idx, fid, bounds, tb) in frame_specs {
        let mut lines = Vec::new();
        let mut drop_caps = Vec::new();
        let page_obstacles: Vec<TextWrapObstacle> = obstacles_by_page
            .iter()
            .find(|(pi, _)| pi == page_idx)
            .map(|(_, obs)| obs.iter().filter(|o| o.object_id != *fid).cloned().collect())
            .unwrap_or_default();

        let inner_left = bounds.left() + tb.margins.left;
        let inner_top = bounds.top() + tb.margins.top;
        let inner_right = (bounds.right() - tb.margins.right).max(inner_left + Emu::from_pt(16.0));
        let inner_bottom = (bounds.bottom() - tb.margins.bottom).max(inner_top + Emu::from_pt(12.0));
        let inner_w = inner_right - inner_left;

        let cols = tb.columns.clamp(1, 6) as i64;
        let gutter = if cols > 1 { tb.col_gutter } else { Emu::ZERO };
        let col_w = Emu(((inner_w.0 - gutter.0 * (cols - 1)) / cols).max(Emu::from_pt(24.0).0));

        let mut max_used_y = inner_top;
        let mut frame_full = false;

        'col_loop: for col in 0..cols {
            let col_left = Emu(inner_left.0 + col * (col_w.0 + gutter.0));
            let col_right = col_left + col_w;
            let mut y = inner_top;

            while p_idx < paragraphs.len() {
                let para = &paragraphs[p_idx];
                let line_h = Emu::from_pt((para.base_size_pt * para.line_spacing) as f64);

                if is_para_start {
                    if !lines.is_empty() && y > inner_top {
                        y += para.space_before;
                    }
                    // Snap to baseline grid if enabled
                    if para.snap_to_baseline {
                        let step = Emu::from_pt(doc.guides.baseline_spacing_pt.max(6.0) as f64);
                        let off = Emu::from_pt(doc.guides.baseline_offset_pt as f64);
                        if y > off {
                            let rem = (y.0 - off.0) % step.0;
                            if rem != 0 {
                                y = Emu(y.0 + (step.0 - rem));
                            }
                        }
                    }

                    // Place drop cap if present
                    if let Some((dc_text, dc_lines, dc_font, dc_dist, dc_color)) = &para.drop_cap {
                        let dc_h = Emu(line_h.0 * (*dc_lines as i64));
                        let dc_pt = (dc_h.to_pt() * 0.88) as f32;
                        let dc_w = measure_text_emu(dc_text, dc_font, dc_pt, true, 0.0);
                        if y + dc_h <= inner_bottom {
                            drop_caps.push(DropCapLayout {
                                text: dc_text.clone(),
                                x: col_left + para.left_indent,
                                y,
                                width: dc_w,
                                height: dc_h,
                                font_family: dc_font.clone(),
                                font_size_pt: dc_pt,
                                color: dc_color.clone(),
                            });
                            drop_cap_remaining_lines = *dc_lines;
                            drop_cap_width = dc_w + *dc_dist;
                        }
                    } else {
                        drop_cap_remaining_lines = 0;
                        drop_cap_width = Emu::ZERO;
                    }
                }

                // Empty paragraph still occupies one line
                if para.tokens.is_empty() {
                    if y + line_h > inner_bottom && tb.fit_mode != TextFitMode::GrowToFit {
                        frame_full = true;
                        break 'col_loop;
                    }
                    lines.push(LaidOutLine {
                        x: col_left + para.left_indent,
                        y,
                        baseline_y: y + Emu((line_h.0 as f64 * 0.80) as i64),
                        width: Emu::ZERO,
                        height: line_h,
                        align: para.align,
                        paragraph_index: para.index,
                        is_para_end: true,
                        spans: Vec::new(),
                    });
                    y += line_h + para.space_after;
                    max_used_y = max_used_y.max(y);
                    p_idx += 1;
                    tok_idx = 0;
                    is_para_start = true;
                    continue;
                }

                // Flow tokens line by line
                while tok_idx < para.tokens.len() {
                    if y + line_h > inner_bottom && tb.fit_mode != TextFitMode::GrowToFit {
                        frame_full = true;
                        break 'col_loop;
                    }

                    let mut line_left = col_left + para.left_indent;
                    let line_right = (col_right - para.right_indent).max(line_left + Emu::from_pt(20.0));
                    if is_para_start {
                        line_left += para.first_line_indent;
                    }
                    if drop_cap_remaining_lines > 0 {
                        line_left += drop_cap_width;
                    }

                    let free_spans = available_spans_for_band(line_left, line_right, y, y + line_h, &page_obstacles);
                    if free_spans.is_empty() {
                        // Obstacle completely blocks this band (e.g. TopAndBottom) — advance y
                        y += line_h;
                        continue;
                    }

                    let mut placed_any_on_band = false;
                    for (span_l, span_r) in free_spans {
                        if tok_idx >= para.tokens.len() {
                            break;
                        }
                        let max_w = span_r - span_l;
                        let mut line_spans: Vec<LaidOutSpan> = Vec::new();
                        let mut cur_x = Emu::ZERO;

                        // List prefix on very first line of paragraph
                        if is_para_start && !placed_any_on_band {
                            if let Some(prefix) = &para.list_prefix {
                                let pw = measure_text_emu(prefix, &para.base_font, para.base_size_pt, false, 0.0);
                                line_spans.push(LaidOutSpan {
                                    text: prefix.clone(),
                                    x: Emu::ZERO,
                                    width: pw,
                                    font_family: para.base_font.clone(),
                                    font_size_pt: para.base_size_pt,
                                    bold: false,
                                    italic: false,
                                    underline: false,
                                    strikethrough: false,
                                    subscript: false,
                                    superscript: false,
                                    color: para.base_color.clone(),
                                    tracking_em: 0.0,
                                    leader: None,
                                });
                                cur_x += pw;
                            }
                        }

                        // Skip leading spaces at line start
                        while tok_idx < para.tokens.len() && para.tokens[tok_idx].is_space && line_spans.is_empty() {
                            tok_idx += 1;
                        }

                        while tok_idx < para.tokens.len() {
                            let tok = &para.tokens[tok_idx];
                            if tok.is_tab {
                                // Advance to next tab stop (or default 0.5 in increment)
                                let next_stop = para
                                    .tab_stops
                                    .iter()
                                    .find(|ts| ts.position > cur_x)
                                    .cloned();
                                let (target_x, leader) = if let Some(ts) = next_stop {
                                    let _ = ts.align == TabAlign::Left;
                                    (ts.position.min(max_w), Some((ts.leader, cur_x, ts.position.min(max_w))))
                                } else {
                                    let step = Emu::from_inches(0.5);
                                    let nx = Emu(((cur_x.0 / step.0) + 1) * step.0).min(max_w);
                                    (nx, None)
                                };
                                line_spans.push(LaidOutSpan {
                                    text: String::new(),
                                    x: cur_x,
                                    width: target_x - cur_x,
                                    font_family: tok.font_family.clone(),
                                    font_size_pt: tok.font_size_pt,
                                    bold: tok.bold,
                                    italic: tok.italic,
                                    underline: false,
                                    strikethrough: false,
                                    subscript: false,
                                    superscript: false,
                                    color: tok.color.clone(),
                                    tracking_em: 0.0,
                                    leader,
                                });
                                cur_x = target_x;
                                tok_idx += 1;
                                continue;
                            }

                            let w = measure_text_emu(&tok.text, &tok.font_family, tok.font_size_pt, tok.bold, tok.tracking_em);
                            if cur_x + w <= max_w || line_spans.is_empty() {
                                // Check hyphenation if single word overflows even on empty line or doesn't fit
                                if cur_x + w > max_w && para.hyphenate && !tok.is_space {
                                    let hyph_w = measure_text_emu("-", &tok.font_family, tok.font_size_pt, tok.bold, 0.0);
                                    let mut best_split = None;
                                    for split in hyphenation_points(&tok.text) {
                                        let part = &tok.text[..split];
                                        let pw = measure_text_emu(part, &tok.font_family, tok.font_size_pt, tok.bold, tok.tracking_em);
                                        if cur_x + pw + hyph_w <= max_w {
                                            best_split = Some((split, pw + hyph_w));
                                        }
                                    }
                                    if let Some((split, pw)) = best_split {
                                        let part = format!("{}-", &tok.text[..split]);
                                        line_spans.push(LaidOutSpan {
                                            text: part,
                                            x: cur_x,
                                            width: pw,
                                            font_family: tok.font_family.clone(),
                                            font_size_pt: tok.font_size_pt,
                                            bold: tok.bold,
                                            italic: tok.italic,
                                            underline: tok.underline,
                                            strikethrough: tok.strikethrough,
                                            subscript: tok.subscript,
                                            superscript: tok.superscript,
                                            color: tok.color.clone(),
                                            tracking_em: tok.tracking_em,
                                            leader: None,
                                        });
                                        cur_x += pw;
                                        // Advance only past the hyphenated prefix by breaking early?
                                        // To keep tokens immutable here, push full token only when empty;
                                        // otherwise break line before this word.
                                        if !line_spans.is_empty() {
                                            tok_idx += 1;
                                            break;
                                        }
                                    }
                                }

                                line_spans.push(LaidOutSpan {
                                    text: tok.text.clone(),
                                    x: cur_x,
                                    width: w,
                                    font_family: tok.font_family.clone(),
                                    font_size_pt: tok.font_size_pt,
                                    bold: tok.bold,
                                    italic: tok.italic,
                                    underline: tok.underline,
                                    strikethrough: tok.strikethrough,
                                    subscript: tok.subscript,
                                    superscript: tok.superscript,
                                    color: tok.color.clone(),
                                    tracking_em: tok.tracking_em,
                                    leader: None,
                                });
                                cur_x += w;
                                tok_idx += 1;
                            } else {
                                break;
                            }
                        }

                        // Trim trailing space width
                        while line_spans.last().map(|s| s.text == " ").unwrap_or(false) {
                            if let Some(last) = line_spans.pop() {
                                cur_x -= last.width;
                            }
                        }

                        let para_done = tok_idx >= para.tokens.len();

                        // Apply horizontal alignment within [span_l, span_r]
                        let offset_x = match para.align {
                            TextAlign::Left => Emu::ZERO,
                            TextAlign::Center => Emu(((max_w.0 - cur_x.0) / 2).max(0)),
                            TextAlign::Right => Emu((max_w.0 - cur_x.0).max(0)),
                            TextAlign::Justify => {
                                if !para_done && line_spans.len() > 2 {
                                    let gaps: usize = line_spans.iter().filter(|s| s.text == " ").count();
                                    let extra = (max_w.0 - cur_x.0).max(0);
                                    if gaps > 0 && extra > 0 {
                                        let per_gap = extra / gaps as i64;
                                        let mut shift = 0i64;
                                        for sp in &mut line_spans {
                                            sp.x = Emu(sp.x.0 + shift);
                                            if sp.text == " " {
                                                sp.width = Emu(sp.width.0 + per_gap);
                                                shift += per_gap;
                                            }
                                        }
                                        cur_x = max_w;
                                    }
                                }
                                Emu::ZERO
                            }
                        };

                        for sp in &mut line_spans {
                            sp.x = span_l + offset_x + sp.x;
                        }

                        lines.push(LaidOutLine {
                            x: span_l + offset_x,
                            y,
                            baseline_y: y + Emu((line_h.0 as f64 * 0.80) as i64),
                            width: cur_x,
                            height: line_h,
                            align: para.align,
                            paragraph_index: para.index,
                            is_para_end: para_done,
                            spans: line_spans,
                        });
                        placed_any_on_band = true;
                        is_para_start = false;
                    }

                    if drop_cap_remaining_lines > 0 {
                        drop_cap_remaining_lines -= 1;
                    }
                    y += line_h;
                    max_used_y = max_used_y.max(y);
                }

                // Paragraph finished!
                y += para.space_after;
                max_used_y = max_used_y.max(y);
                p_idx += 1;
                tok_idx = 0;
                is_para_start = true;
            }
        }

        // Apply vertical alignment if single-column and frame didn't overflow
        let content_h = max_used_y - inner_top;
        if cols == 1 && !frame_full && content_h < (inner_bottom - inner_top) {
            let v_shift = match tb.vertical_align {
                VerticalAlign::Top => Emu::ZERO,
                VerticalAlign::Middle => Emu(((inner_bottom.0 - inner_top.0) - content_h.0) / 2),
                VerticalAlign::Bottom => (inner_bottom - inner_top) - content_h,
            };
            if v_shift.0 > 0 {
                for l in &mut lines {
                    l.y += v_shift;
                    l.baseline_y += v_shift;
                }
                for dc in &mut drop_caps {
                    dc.y += v_shift;
                }
            }
        }

        let needed_height = content_h + tb.margins.top + tb.margins.bottom;
        frame_layouts.push(FrameLayout {
            frame_id: *fid,
            lines,
            drop_caps,
            has_overflow: false,
            effective_font_scale: font_scale,
            needed_height,
        });
    }

    let story_overflow = p_idx < paragraphs.len();
    if story_overflow {
        if let Some(last) = frame_layouts.last_mut() {
            last.has_overflow = true;
        }
    }

    StoryLayout {
        story_id,
        frames: frame_layouts,
        has_overflow: story_overflow,
    }
}

/// Helper to collect all wrap obstacles on a page from non-text-box (or all) objects.
pub fn collect_page_obstacles(page: &mypub_model::Page) -> Vec<TextWrapObstacle> {
    page.objects
        .iter()
        .filter(|o| o.visible && o.wrap.mode != WrapMode::None && !o.is_text_box())
        .map(|o| {
            let b = o.bounds;
            let inflated = Rect::new(
                b.x - o.wrap.distance_left,
                b.y - o.wrap.distance_top,
                b.width + o.wrap.distance_left + o.wrap.distance_right,
                b.height + o.wrap.distance_top + o.wrap.distance_bottom,
            );
            let polygon = o.wrap.custom_polygon.as_ref().map(|pts| {
                pts.iter()
                    .map(|&(nx, ny)| {
                        (
                            inflated.x.0 as f64 + nx * inflated.width.0 as f64,
                            inflated.y.0 as f64 + ny * inflated.height.0 as f64,
                        )
                    })
                    .collect()
            });
            TextWrapObstacle {
                object_id: o.id,
                mode: o.wrap.mode,
                inflated_bounds: inflated,
                polygon,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use mypub_model::{DropCapSpec, PageObject, PageSetup, ShapeData, ShapeKind};

    #[test]
    fn linked_story_flows_across_two_frames_and_detects_overflow() {
        let mut doc = Publication::new_blank("FlowTest", PageSetup::letter());
        let long_text = "MyPublisher delivers full desktop publishing power in pure Rust. ".repeat(25);
        let f1 = doc.add_text_box(0, Rect::from_inches(0.5, 0.5, 2.5, 1.0), long_text);
        let f2 = doc.add_text_box(0, Rect::from_inches(3.5, 0.5, 2.5, 1.0), "");
        assert!(doc.link_text_boxes(f1, f2));

        let sid = match &doc.find_object(f1).unwrap().1.kind {
            ObjectKind::TextBox(tb) => tb.story_id,
            _ => unreachable!(),
        };
        let layout = layout_story(&doc, sid, &[]);
        assert_eq!(layout.frames.len(), 2);
        assert!(!layout.frames[0].lines.is_empty());
        assert!(!layout.frames[1].lines.is_empty());
        assert!(layout.has_overflow);
    }

    #[test]
    fn square_text_wrap_avoids_overlapping_shape() {
        let mut doc = Publication::default();
        let tb = doc.add_text_box(
            0,
            Rect::from_inches(0.5, 0.5, 6.0, 3.0),
            "Desktop publishing requires precise text wrapping around illustrations and callouts so every page looks crisp and balanced. ".repeat(6),
        );
        let sid = match &doc.find_object(tb).unwrap().1.kind {
            ObjectKind::TextBox(t) => t.story_id,
            _ => unreachable!(),
        };
        let shape_id = doc.alloc_object_id();
        let shape = PageObject::new(
            shape_id,
            "Obstacle",
            Rect::from_inches(0.5, 0.5, 2.0, 1.2),
            ObjectKind::Shape(ShapeData::new(ShapeKind::Oval)),
        );
        doc.pages[0].objects.push(shape);
        let obs = vec![(0usize, collect_page_obstacles(&doc.pages[0]))];
        let layout = layout_story(&doc, sid, &obs);
        // Top lines should start to the right of the obstacle (~2.5 in)
        let first_line = &layout.frames[0].lines[0];
        assert!(first_line.x >= Emu::from_inches(2.5));
    }

    #[test]
    fn drop_cap_generates_layout() {
        let mut doc = Publication::default();
        let tb = doc.add_text_box(0, Rect::from_inches(1.0, 1.0, 4.0, 3.0), "Once upon a time in desktop publishing, drop caps made newsletters shine.");
        let sid = match &doc.find_object(tb).unwrap().1.kind {
            ObjectKind::TextBox(t) => t.story_id,
            _ => unreachable!(),
        };
        doc.get_story_mut(sid).unwrap().paragraphs[0].drop_cap = Some(DropCapSpec::default());
        let layout = layout_story(&doc, sid, &[]);
        assert_eq!(layout.frames[0].drop_caps.len(), 1);
        assert_eq!(layout.frames[0].drop_caps[0].text, "O");
    }
}
