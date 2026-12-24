use mypub_layout::{shape_to_path, PathCmd};
use mypub_model::{
    Color, ColorMode, ColorScheme, Emu, FillStyle, LayoutType, ObjectKind, Page, PageObject,
    Publication,
};
use mypub_text::{collect_page_obstacles, layout_story, StoryLayout};
use pdf_writer::{Content, Finish, Name, Pdf, Rect as PdfRect, Ref};
use std::collections::BTreeMap;

/// Describes a placed source page slot on an imposed physical PDF sheet.
#[derive(Debug, Clone)]
pub struct ImposedPlacement {
    pub page_index: Option<usize>, // None = blank padding page (e.g. booklet multiple of 4)
    pub x_pt: f32,
    pub y_pt: f32,
    pub scale: f32,
    pub rotate_180: bool,
    pub clip_offset_x_pt: f32,
    pub clip_offset_y_pt: f32,
}

#[derive(Debug, Clone)]
pub struct ImposedSheet {
    pub sheet_w_pt: f32,
    pub sheet_h_pt: f32,
    pub label: String,
    pub placements: Vec<ImposedPlacement>,
}

/// Computes physical print sheets & page placements for every MS Publisher Imposition mode!
pub fn compute_imposition_sheets(doc: &Publication) -> Vec<ImposedSheet> {
    let pw = doc.page_setup.width.to_pt() as f32;
    let ph = doc.page_setup.height.to_pt() as f32;
    let sw = doc.page_setup.sheet_width.to_pt() as f32;
    let sh = doc.page_setup.sheet_height.to_pt() as f32;
    let n = doc.pages.len().max(1);

    match doc.print_settings.imposition {
        LayoutType::OnePagePerSheet => (0..n)
            .map(|i| ImposedSheet {
                sheet_w_pt: pw,
                sheet_h_pt: ph,
                label: format!("Page {}", i + 1),
                placements: vec![ImposedPlacement {
                    page_index: Some(i),
                    x_pt: 0.0,
                    y_pt: 0.0,
                    scale: 1.0,
                    rotate_180: false,
                    clip_offset_x_pt: 0.0,
                    clip_offset_y_pt: 0.0,
                }],
            })
            .collect(),

        LayoutType::BookletSideFold | LayoutType::BookletTopFold => {
            // Pad to a multiple of 4 for saddle-stitch booklet folding
            let padded = ((n + 3) / 4) * 4;
            let num_sheets = padded / 2; // front & back sides
            let mut sheets = Vec::with_capacity(num_sheets);
            let side_fold = doc.print_settings.imposition == LayoutType::BookletSideFold;
            let out_w = if side_fold { pw * 2.0 } else { pw };
            let out_h = if side_fold { ph } else { ph * 2.0 };

            for s in 0..num_sheets {
                let (left_p, right_p) = if s % 2 == 0 {
                    // Front of sheet: [padded - s, s + 1] (1-based)
                    (padded - 1 - s, s)
                } else {
                    // Back of sheet: [s + 1, padded - s]
                    (s, padded - 1 - s)
                };
                let p_left = if left_p < n { Some(left_p) } else { None };
                let p_right = if right_p < n { Some(right_p) } else { None };
                let placements = if side_fold {
                    vec![
                        ImposedPlacement { page_index: p_left, x_pt: 0.0, y_pt: 0.0, scale: 1.0, rotate_180: false, clip_offset_x_pt: 0.0, clip_offset_y_pt: 0.0 },
                        ImposedPlacement { page_index: p_right, x_pt: pw, y_pt: 0.0, scale: 1.0, rotate_180: false, clip_offset_x_pt: 0.0, clip_offset_y_pt: 0.0 },
                    ]
                } else {
                    vec![
                        ImposedPlacement { page_index: p_left, x_pt: 0.0, y_pt: ph, scale: 1.0, rotate_180: true, clip_offset_x_pt: 0.0, clip_offset_y_pt: 0.0 },
                        ImposedPlacement { page_index: p_right, x_pt: 0.0, y_pt: 0.0, scale: 1.0, rotate_180: false, clip_offset_x_pt: 0.0, clip_offset_y_pt: 0.0 },
                    ]
                };
                sheets.push(ImposedSheet {
                    sheet_w_pt: out_w,
                    sheet_h_pt: out_h,
                    label: format!(
                        "Booklet Side {} (Pages {} | {})",
                        s + 1,
                        p_left.map(|i| (i + 1).to_string()).unwrap_or_else(|| "Blank".into()),
                        p_right.map(|i| (i + 1).to_string()).unwrap_or_else(|| "Blank".into())
                    ),
                    placements,
                });
            }
            sheets
        }

        LayoutType::QuarterFoldCard => {
            // 4 panels on one sheet: top panels rotated 180 deg for quarter-fold greeting card
            let sheet_w = pw * 2.0;
            let sheet_h = ph * 2.0;
            vec![ImposedSheet {
                sheet_w_pt: sheet_w,
                sheet_h_pt: sheet_h,
                label: "Quarter-Fold Greeting Card Sheet (4 Panels)".into(),
                placements: vec![
                    ImposedPlacement { page_index: Some(0), x_pt: pw, y_pt: 0.0, scale: 1.0, rotate_180: false, clip_offset_x_pt: 0.0, clip_offset_y_pt: 0.0 },
                    ImposedPlacement { page_index: (n > 3).then_some(3), x_pt: 0.0, y_pt: 0.0, scale: 1.0, rotate_180: false, clip_offset_x_pt: 0.0, clip_offset_y_pt: 0.0 },
                    ImposedPlacement { page_index: (n > 1).then_some(1), x_pt: 0.0, y_pt: ph, scale: 1.0, rotate_180: true, clip_offset_x_pt: 0.0, clip_offset_y_pt: 0.0 },
                    ImposedPlacement { page_index: (n > 2).then_some(2), x_pt: pw, y_pt: ph, scale: 1.0, rotate_180: true, clip_offset_x_pt: 0.0, clip_offset_y_pt: 0.0 },
                ],
            }]
        }

        LayoutType::TentCard => {
            vec![ImposedSheet {
                sheet_w_pt: pw,
                sheet_h_pt: ph * 2.0,
                label: "Tent Card Sheet".into(),
                placements: vec![
                    ImposedPlacement { page_index: Some(0), x_pt: 0.0, y_pt: 0.0, scale: 1.0, rotate_180: false, clip_offset_x_pt: 0.0, clip_offset_y_pt: 0.0 },
                    ImposedPlacement { page_index: (n > 1).then_some(1), x_pt: 0.0, y_pt: ph, scale: 1.0, rotate_180: true, clip_offset_x_pt: 0.0, clip_offset_y_pt: 0.0 },
                ],
            }]
        }

        LayoutType::MultipleCopiesPerSheet => {
            let cols = ((sw / pw).floor() as usize).max(1);
            let rows = ((sh / ph).floor() as usize).max(1);
            let gap_x = (sw - cols as f32 * pw) / (cols as f32 + 1.0);
            let gap_y = (sh - rows as f32 * ph) / (rows as f32 + 1.0);
            (0..n)
                .map(|i| {
                    let mut placements = Vec::with_capacity(cols * rows);
                    for r in 0..rows {
                        for c in 0..cols {
                            placements.push(ImposedPlacement {
                                page_index: Some(i),
                                x_pt: gap_x + c as f32 * (pw + gap_x),
                                y_pt: gap_y + r as f32 * (ph + gap_y),
                                scale: 1.0,
                                rotate_180: false,
                                clip_offset_x_pt: 0.0,
                                clip_offset_y_pt: 0.0,
                            });
                        }
                    }
                    ImposedSheet {
                        sheet_w_pt: sw,
                        sheet_h_pt: sh,
                        label: format!("Page {} ({}×{} = {}-up)", i + 1, cols, rows, cols * rows),
                        placements,
                    }
                })
                .collect()
        }

        LayoutType::TiledPoster => {
            let overlap = 18.0f32; // 0.25 in overlap
            let step_x = (sw - overlap).max(72.0);
            let step_y = (sh - overlap).max(72.0);
            let cols = ((pw / step_x).ceil() as usize).max(1);
            let rows = ((ph / step_y).ceil() as usize).max(1);
            let mut sheets = Vec::new();
            for r in 0..rows {
                for c in 0..cols {
                    sheets.push(ImposedSheet {
                        sheet_w_pt: sw,
                        sheet_h_pt: sh,
                        label: format!("Poster Tile R{} C{}", r + 1, c + 1),
                        placements: vec![ImposedPlacement {
                            page_index: Some(0),
                            x_pt: 0.0,
                            y_pt: 0.0,
                            scale: 1.0,
                            rotate_180: false,
                            clip_offset_x_pt: c as f32 * step_x,
                            clip_offset_y_pt: r as f32 * step_y,
                        }],
                    });
                }
            }
            sheets
        }
    }
}

/// Exports the publication to a pure-Rust, print-ready PDF 1.7 document supporting
/// DeviceCMYK / DeviceRGB, Bleed, Crop Marks, Registration Marks, Color Bars, and Imposition!
pub fn export_pdf(doc: &Publication) -> Result<Vec<u8>, String> {
    let mut pdf = Pdf::new();
    let catalog_id = Ref::new(1);
    let page_tree_id = Ref::new(2);
    let font_regular_id = Ref::new(3);
    let font_bold_id = Ref::new(4);
    let font_italic_id = Ref::new(5);
    let mut next_id = 6i32;

    pdf.catalog(catalog_id).pages(page_tree_id);

    // Standard Type1 Helvetica family (clean, universal PDF viewer compatibility)
    pdf.type1_font(font_regular_id).base_font(Name(b"Helvetica"));
    pdf.type1_font(font_bold_id).base_font(Name(b"Helvetica-Bold"));
    pdf.type1_font(font_italic_id).base_font(Name(b"Helvetica-Oblique"));

    // Pre-encode embedded JPEG image XObjects for any Picture assets
    let mut asset_xobj_map: BTreeMap<u64, (Ref, String)> = BTreeMap::new();
    for (&aid, asset) in &doc.assets {
        if let Ok(decoded) = image::load_from_memory(&asset.bytes) {
            let rgb = decoded.to_rgb8();
            let mut jpeg_buf = std::io::Cursor::new(Vec::new());
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg_buf, 90);
            if enc.encode_image(&rgb).is_ok() {
                let x_ref = Ref::new(next_id);
                next_id += 1;
                let data = jpeg_buf.into_inner();
                let mut xobj = pdf.image_xobject(x_ref, &data);
                xobj.filter(pdf_writer::Filter::DctDecode);
                xobj.width(rgb.width() as i32);
                xobj.height(rgb.height() as i32);
                xobj.color_space().device_rgb();
                xobj.bits_per_component(8);
                xobj.finish();
                asset_xobj_map.insert(aid, (x_ref, format!("Im{aid}")));
            }
        }
    }

    // Pre-compute story layouts across all pages
    let obstacles_by_page: Vec<(usize, Vec<mypub_text::TextWrapObstacle>)> = doc
        .pages
        .iter()
        .enumerate()
        .map(|(pi, p)| (pi, collect_page_obstacles(p)))
        .collect();
    let mut story_layouts: BTreeMap<u64, StoryLayout> = BTreeMap::new();
    for (&sid, story) in &doc.stories {
        story_layouts.insert(sid, layout_story(doc, story.id, &obstacles_by_page));
    }

    let sheets = compute_imposition_sheets(doc);
    let ps = &doc.print_settings;
    let bleed_pt = if ps.include_bleed { doc.page_setup.bleed.to_pt() as f32 } else { 0.0 };
    let marks_margin = if ps.crop_marks || ps.registration_marks || ps.color_bars || ps.page_info {
        36.0f32 // 0.5 in prepress mark slug around trim/bleed
    } else {
        0.0
    };
    let use_cmyk = matches!(ps.color_mode, ColorMode::Cmyk | ColorMode::SpotAndCmyk);

    let mut page_ids = Vec::with_capacity(sheets.len());

    for (sheet_idx, sheet) in sheets.iter().enumerate() {
        let page_ref = Ref::new(next_id);
        let content_ref = Ref::new(next_id + 1);
        next_id += 2;
        page_ids.push(page_ref);

        let media_w = sheet.sheet_w_pt + (bleed_pt + marks_margin) * 2.0;
        let media_h = sheet.sheet_h_pt + (bleed_pt + marks_margin) * 2.0;
        let trim_x0 = marks_margin + bleed_pt;
        let trim_y0 = marks_margin + bleed_pt;
        let trim_x1 = trim_x0 + sheet.sheet_w_pt;
        let trim_y1 = trim_y0 + sheet.sheet_h_pt;

        let mut content = Content::new();
        let pw = doc.page_setup.width.to_pt() as f32;
        let ph = doc.page_setup.height.to_pt() as f32;

        // Render each placed publication page onto the physical sheet
        for pl in &sheet.placements {
            let Some(p_idx) = pl.page_index else { continue; };
            let Some(page) = doc.pages.get(p_idx) else { continue; };

            content.save_state();
            let px = trim_x0 + pl.x_pt;
            let py = trim_y0 + pl.y_pt;

            if pl.rotate_180 {
                // Rotate 180 deg around placement box
                content.transform([-1.0, 0.0, 0.0, -1.0, px + pw * pl.scale, py + ph * pl.scale]);
            } else {
                content.transform([pl.scale, 0.0, 0.0, pl.scale, px - pl.clip_offset_x_pt, py + pl.clip_offset_y_pt]);
            }

            // Clip to bleed/trim rectangle of this placed page
            content.rect(-bleed_pt, -bleed_pt, pw + bleed_pt * 2.0, ph + bleed_pt * 2.0);
            content.clip_nonzero();
            content.end_path();

            // Page background
            let bg = page
                .background
                .as_ref()
                .map(|b| &b.fill)
                .or_else(|| doc.master_for_page(page).map(|m| &m.background.fill));
            if let Some(fill) = bg {
                if let Some(col) = fill_primary_color(fill) {
                    set_pdf_fill(&mut content, col, &doc.color_scheme, use_cmyk);
                    content.rect(-bleed_pt, -bleed_pt, pw + bleed_pt * 2.0, ph + bleed_pt * 2.0);
                    content.fill_nonzero();
                }
            }

            // Master page objects + header/footer
            if let Some(master) = doc.master_for_page(page) {
                for obj in &master.objects {
                    if obj.visible {
                        draw_object_pdf(&mut content, doc, obj, ph, &story_layouts, &asset_xobj_map, use_cmyk);
                    }
                }
                if master.show_header_footer {
                    let pn = format!("{}", p_idx + 1);
                    let tot = format!("{}", doc.pages.len());
                    let hdr = master.header_text.replace('#', &pn).replace("{total}", &tot);
                    let ftr = master.footer_text.replace('#', &pn).replace("{total}", &tot);
                    set_pdf_fill(&mut content, &Color::rgb(96, 94, 92), &doc.color_scheme, use_cmyk);
                    if !hdr.is_empty() {
                        draw_pdf_text(&mut content, &hdr, doc.page_setup.margins.left.to_pt() as f32, ph - 20.0, 9.0, b"F1");
                    }
                    if !ftr.is_empty() {
                        draw_pdf_text(&mut content, &ftr, pw * 0.45, 16.0, 9.0, b"F1");
                    }
                }
            }

            // Page objects
            for obj in &page.objects {
                if obj.visible {
                    draw_object_pdf(&mut content, doc, obj, ph, &story_layouts, &asset_xobj_map, use_cmyk);
                }
            }
            content.restore_state();
        }

        // Prepress Marks (Crop, Bleed, Registration, Color Bars, Page Info)
        if marks_margin > 0.0 {
            draw_prepress_marks(
                &mut content,
                ps,
                doc,
                sheet_idx,
                &sheet.label,
                trim_x0,
                trim_y0,
                trim_x1,
                trim_y1,
                bleed_pt,
                use_cmyk,
            );
        }

        let stream_bytes = content.finish();
        pdf.stream(content_ref, &stream_bytes);

        let mut pdf_page = pdf.page(page_ref);
        pdf_page.parent(page_tree_id);
        pdf_page.media_box(PdfRect::new(0.0, 0.0, media_w, media_h));
        pdf_page.bleed_box(PdfRect::new(
            trim_x0 - bleed_pt,
            trim_y0 - bleed_pt,
            trim_x1 + bleed_pt,
            trim_y1 + bleed_pt,
        ));
        pdf_page.trim_box(PdfRect::new(trim_x0, trim_y0, trim_x1, trim_y1));
        pdf_page.contents(content_ref);

        let mut res = pdf_page.resources();
        let mut fonts = res.fonts();
        fonts.pair(Name(b"F1"), font_regular_id);
        fonts.pair(Name(b"F2"), font_bold_id);
        fonts.pair(Name(b"F3"), font_italic_id);
        fonts.finish();
        if !asset_xobj_map.is_empty() {
            let mut xobjs = res.x_objects();
            for (xref, name) in asset_xobj_map.values() {
                xobjs.pair(Name(name.as_bytes()), *xref);
            }
            xobjs.finish();
        }
        res.finish();
        pdf_page.finish();
    }

    pdf.pages(page_tree_id)
        .kids(page_ids.iter().copied())
        .count(page_ids.len() as i32);

    Ok(pdf.finish())
}

fn draw_object_pdf(
    content: &mut Content,
    doc: &Publication,
    obj: &PageObject,
    page_h_pt: f32,
    story_layouts: &BTreeMap<u64, StoryLayout>,
    asset_xobj_map: &BTreeMap<u64, (Ref, String)>,
    use_cmyk: bool,
) {
    let x = obj.bounds.x.to_pt() as f32;
    let y_top = obj.bounds.y.to_pt() as f32;
    let w = obj.bounds.width.to_pt() as f32;
    let h = obj.bounds.height.to_pt() as f32;
    let pdf_y = page_h_pt - y_top - h;

    content.save_state();
    if obj.rotation_deg.abs() > 1e-3 {
        let cx = x + w * 0.5;
        let cy = pdf_y + h * 0.5;
        let rad = (-obj.rotation_deg).to_radians() as f32;
        let (s, c) = (rad.sin(), rad.cos());
        content.transform([1.0, 0.0, 0.0, 1.0, cx, cy]);
        content.transform([c, s, -s, c, 0.0, 0.0]);
        content.transform([1.0, 0.0, 0.0, 1.0, -cx, -cy]);
    }

    match &obj.kind {
        ObjectKind::Shape(sd) => {
            let cmds = shape_to_path(&sd.shape_kind, obj.bounds, &sd.adjustments);
            let has_fill = fill_primary_color(&sd.fill).is_some();
            let has_stroke = !sd.stroke.color.is_none() && sd.stroke.width_pt > 0.0;
            if let Some(col) = fill_primary_color(&sd.fill) {
                set_pdf_fill(content, col, &doc.color_scheme, use_cmyk);
            }
            if has_stroke {
                set_pdf_stroke(content, &sd.stroke.color, &doc.color_scheme, use_cmyk);
                content.set_line_width(sd.stroke.width_pt);
            }
            trace_pdf_path(content, &cmds, page_h_pt);
            match (has_fill, has_stroke) {
                (true, true) => { content.fill_nonzero_and_stroke(); }
                (true, false) => { content.fill_nonzero(); }
                (false, true) => { content.stroke(); }
                (false, false) => { content.end_path(); }
            }
            if let Some(lbl) = &sd.label {
                set_pdf_fill(content, &Color::rgb(255, 255, 255), &doc.color_scheme, use_cmyk);
                draw_pdf_text(content, lbl, x + w * 0.18, pdf_y + h * 0.45, 11.0, b"F2");
            }
        }
        ObjectKind::TextBox(tb) => {
            if let Some(col) = fill_primary_color(&tb.fill) {
                set_pdf_fill(content, col, &doc.color_scheme, use_cmyk);
                content.rect(x, pdf_y, w, h);
                content.fill_nonzero();
            }
            if !tb.stroke.color.is_none() && tb.stroke.width_pt > 0.0 {
                set_pdf_stroke(content, &tb.stroke.color, &doc.color_scheme, use_cmyk);
                content.set_line_width(tb.stroke.width_pt);
                content.rect(x, pdf_y, w, h);
                content.stroke();
            }
            if let Some(sl) = story_layouts.get(&tb.story_id.0) {
                if let Some(fl) = sl.frames.iter().find(|f| f.frame_id == obj.id) {
                    for dc in &fl.drop_caps {
                        set_pdf_fill(content, &dc.color, &doc.color_scheme, use_cmyk);
                        let dy = page_h_pt - (dc.y + dc.height).to_pt() as f32 + 2.0;
                        draw_pdf_text(content, &dc.text, dc.x.to_pt() as f32, dy, dc.font_size_pt, b"F2");
                    }
                    for line in &fl.lines {
                        let by = page_h_pt - line.baseline_y.to_pt() as f32;
                        for sp in &line.spans {
                            if sp.text.trim().is_empty() { continue; }
                            set_pdf_fill(content, &sp.color, &doc.color_scheme, use_cmyk);
                            let font = if sp.bold { b"F2" } else if sp.italic { b"F3" } else { b"F1" };
                            draw_pdf_text(content, &sp.text, sp.x.to_pt() as f32, by, sp.font_size_pt, font);
                        }
                    }
                }
            }
        }
        ObjectKind::Picture(pic) => {
            if let Some(aid) = pic.asset_id {
                if let Some((_, xname)) = asset_xobj_map.get(&aid.0) {
                    content.save_state();
                    content.transform([w, 0.0, 0.0, h, x, pdf_y]);
                    content.x_object(Name(xname.as_bytes()));
                    content.restore_state();
                }
            } else {
                set_pdf_fill(content, &Color::rgb(235, 233, 231), &doc.color_scheme, use_cmyk);
                content.rect(x, pdf_y, w, h);
                content.fill_nonzero();
            }
            if !pic.border.color.is_none() && pic.border.width_pt > 0.0 {
                set_pdf_stroke(content, &pic.border.color, &doc.color_scheme, use_cmyk);
                content.set_line_width(pic.border.width_pt);
                content.rect(x, pdf_y, w, h);
                content.stroke();
            }
        }
        ObjectKind::Table(tbl) => {
            let mut ry = obj.bounds.y;
            for r in 0..tbl.rows {
                let mut rx = obj.bounds.x;
                let rh = tbl.row_heights[r];
                for c in 0..tbl.cols {
                    let cw = tbl.col_widths[c];
                    let cell = &tbl.cells[r][c];
                    if cell.merged_into.is_none() {
                        let sw: Emu = (c..(c + cell.col_span).min(tbl.cols))
                            .map(|cc| tbl.col_widths[cc])
                            .fold(Emu::ZERO, |a, b| a + b);
                        let sh: Emu = (r..(r + cell.row_span).min(tbl.rows))
                            .map(|rr| tbl.row_heights[rr])
                            .fold(Emu::ZERO, |a, b| a + b);
                        let cx = rx.to_pt() as f32;
                        let cy = page_h_pt - (ry + sh).to_pt() as f32;
                        let cw_pt = sw.to_pt() as f32;
                        let ch_pt = sh.to_pt() as f32;
                        if let Some(col) = fill_primary_color(&cell.fill) {
                            set_pdf_fill(content, col, &doc.color_scheme, use_cmyk);
                            content.rect(cx, cy, cw_pt, ch_pt);
                            content.fill_nonzero();
                        }
                        set_pdf_stroke(content, &cell.border_top.color, &doc.color_scheme, use_cmyk);
                        content.set_line_width(cell.border_top.width_pt.max(0.5));
                        content.rect(cx, cy, cw_pt, ch_pt);
                        content.stroke();
                        if !cell.text.is_empty() {
                            set_pdf_fill(content, &cell.text_color, &doc.color_scheme, use_cmyk);
                            let font = if cell.bold { b"F2" } else { b"F1" };
                            draw_pdf_text(content, &cell.text, cx + 4.0, cy + ch_pt * 0.38, cell.font_size_pt, font);
                        }
                    }
                    rx += cw;
                }
                ry += rh;
            }
        }
        ObjectKind::WordArt(wa) => {
            if let Some(col) = fill_primary_color(&wa.fill) {
                set_pdf_fill(content, col, &doc.color_scheme, use_cmyk);
                draw_pdf_text(content, &wa.text, x + w * 0.08, pdf_y + h * 0.35, wa.font_size_pt, b"F2");
            }
        }
        ObjectKind::Group { children } => {
            for ch in children {
                if ch.visible {
                    draw_object_pdf(content, doc, ch, page_h_pt, story_layouts, asset_xobj_map, use_cmyk);
                }
            }
        }
    }
    content.restore_state();
}

#[allow(clippy::too_many_arguments)]
fn draw_prepress_marks(
    content: &mut Content,
    ps: &mypub_model::PrintSettings,
    doc: &Publication,
    sheet_idx: usize,
    sheet_label: &str,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    bleed: f32,
    use_cmyk: bool,
) {
    content.save_state();
    // Registration black (100% CMYK or black RGB)
    if use_cmyk {
        content.set_stroke_cmyk(1.0, 1.0, 1.0, 1.0);
        content.set_fill_cmyk(1.0, 1.0, 1.0, 1.0);
    } else {
        content.set_stroke_rgb(0.0, 0.0, 0.0);
        content.set_fill_rgb(0.0, 0.0, 0.0);
    }
    content.set_line_width(0.5);

    let off = bleed + 6.0;
    let len = 18.0;

    if ps.crop_marks {
        for &(cx, cy, dx, dy) in &[
            (x0, y0, -1.0, -1.0),
            (x1, y0, 1.0, -1.0),
            (x0, y1, -1.0, 1.0),
            (x1, y1, 1.0, 1.0),
        ] {
            content.move_to(cx + dx * off, cy);
            content.line_to(cx + dx * (off + len), cy);
            content.move_to(cx, cy + dy * off);
            content.line_to(cx, cy + dy * (off + len));
            content.stroke();
        }
    }

    if ps.registration_marks {
        let mid_x = (x0 + x1) * 0.5;
        let mid_y = (y0 + y1) * 0.5;
        for &(rx, ry) in &[(mid_x, y1 + off + 9.0), (mid_x, y0 - off - 9.0), (x0 - off - 9.0, mid_y), (x1 + off + 9.0, mid_y)] {
            content.move_to(rx - 6.0, ry);
            content.line_to(rx + 6.0, ry);
            content.move_to(rx, ry - 6.0);
            content.line_to(rx, ry + 6.0);
            content.stroke();
        }
    }

    if ps.color_bars {
        let swatches = [
            (1.0, 0.0, 0.0, 0.0),
            (0.0, 1.0, 0.0, 0.0),
            (0.0, 0.0, 1.0, 0.0),
            (0.0, 0.0, 0.0, 1.0),
            (0.0, 0.0, 0.0, 0.5),
        ];
        for (i, &(c, m, y, k)) in swatches.iter().enumerate() {
            if use_cmyk {
                content.set_fill_cmyk(c, m, y, k);
            } else {
                let (r, g, b) = mypub_model::cmyk_to_rgb(c, m, y, k);
                content.set_fill_rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
            }
            content.rect(x0 + i as f32 * 14.0, y1 + off + 2.0, 12.0, 10.0);
            content.fill_nonzero();
        }
    }

    if ps.page_info {
        if use_cmyk {
            content.set_fill_cmyk(0.0, 0.0, 0.0, 1.0);
        } else {
            content.set_fill_rgb(0.1, 0.1, 0.1);
        }
        let info = format!(
            "{} | Sheet {} ({}) | Mode: {}",
            doc.title,
            sheet_idx + 1,
            sheet_label,
            if use_cmyk { "CMYK" } else { "RGB" }
        );
        draw_pdf_text(content, &info, x0, y0 - off - 12.0, 7.0, b"F1");
    }

    content.restore_state();
}

fn trace_pdf_path(content: &mut Content, cmds: &[PathCmd], page_h_pt: f32) {
    let k = 1.0 / 12_700.0;
    for cmd in cmds {
        match *cmd {
            PathCmd::MoveTo(x, y) => { content.move_to((x * k) as f32, page_h_pt - (y * k) as f32); }
            PathCmd::LineTo(x, y) => { content.line_to((x * k) as f32, page_h_pt - (y * k) as f32); }
            PathCmd::QuadTo(cx, cy, x, y) => {
                let (cxp, cyp, xp, yp) = ((cx * k) as f32, page_h_pt - (cy * k) as f32, (x * k) as f32, page_h_pt - (y * k) as f32);
                content.cubic_to(cxp, cyp, cxp, cyp, xp, yp);
            }
            PathCmd::CubicTo(c1x, c1y, c2x, c2y, x, y) => {
                content.cubic_to(
                    (c1x * k) as f32, page_h_pt - (c1y * k) as f32,
                    (c2x * k) as f32, page_h_pt - (c2y * k) as f32,
                    (x * k) as f32, page_h_pt - (y * k) as f32,
                );
            }
            PathCmd::Close => { content.close_path(); }
        }
    }
}

fn set_pdf_fill(content: &mut Content, color: &Color, scheme: &ColorScheme, use_cmyk: bool) {
    if use_cmyk {
        let (c, m, y, k) = color.resolve_cmyk(scheme);
        content.set_fill_cmyk(c, m, y, k);
    } else {
        let (r, g, b, _) = color.resolve_rgba(scheme);
        content.set_fill_rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    }
}

fn set_pdf_stroke(content: &mut Content, color: &Color, scheme: &ColorScheme, use_cmyk: bool) {
    if use_cmyk {
        let (c, m, y, k) = color.resolve_cmyk(scheme);
        content.set_stroke_cmyk(c, m, y, k);
    } else {
        let (r, g, b, _) = color.resolve_rgba(scheme);
        content.set_stroke_rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    }
}

fn draw_pdf_text(content: &mut Content, text: &str, x: f32, y: f32, size_pt: f32, font: &[u8]) {
    let winansi: Vec<u8> = text
        .chars()
        .map(|ch| {
            let cp = ch as u32;
            if (32..=126).contains(&cp) { cp as u8 }
            else if ch == '•' { 0x95 }
            else if ch == '—' { 0x97 }
            else if ch == '–' { 0x96 }
            else if ch == '«' { 0xAB }
            else if ch == '»' { 0xBB }
            else { b' ' }
        })
        .collect();
    content.begin_text();
    content.set_font(Name(font), size_pt.max(4.0));
    content.next_line(x, y);
    content.show(pdf_writer::Str(&winansi));
    content.end_text();
}

fn fill_primary_color(fill: &FillStyle) -> Option<&Color> {
    match fill {
        FillStyle::None | FillStyle::Picture { .. } => None,
        FillStyle::Solid(c) => if c.is_none() { None } else { Some(c) },
        FillStyle::LinearGradient { stops, .. } | FillStyle::RadialGradient { stops } => {
            stops.first().map(|s| &s.color)
        }
        FillStyle::Pattern { foreground, .. } => Some(foreground),
    }
}

#[allow(dead_code)]
fn _keep(_: &Page) {}

#[cfg(test)]
mod tests {
    use super::*;
    use mypub_model::{PageSetup, Rect};

    #[test]
    fn booklet_imposition_orders_8_pages_correctly() {
        let mut doc = Publication::new_blank("Booklet8", PageSetup::letter());
        for i in 1..8 { doc.insert_page(i, None); }
        doc.print_settings.imposition = LayoutType::BookletSideFold;
        let sheets = compute_imposition_sheets(&doc);
        assert_eq!(sheets.len(), 4);
        // Sheet 1 front: [8, 1] -> 0-based [7, 0]
        assert_eq!(sheets[0].placements[0].page_index, Some(7));
        assert_eq!(sheets[0].placements[1].page_index, Some(0));
        // Sheet 1 back: [2, 7] -> 0-based [1, 6]
        assert_eq!(sheets[1].placements[0].page_index, Some(1));
        assert_eq!(sheets[1].placements[1].page_index, Some(6));
    }

    #[test]
    fn export_cmyk_pdf_with_crop_marks_produces_valid_pdf() {
        let mut doc = Publication::new_blank("CommercialPress", PageSetup::letter());
        doc.add_text_box(0, Rect::from_inches(1.0, 1.0, 5.0, 1.5), "CMYK Commercial Press Output");
        doc.print_settings.color_mode = ColorMode::Cmyk;
        doc.print_settings.include_bleed = true;
        doc.print_settings.crop_marks = true;
        doc.print_settings.color_bars = true;
        doc.print_settings.page_info = true;
        let pdf_bytes = export_pdf(&doc).expect("export_pdf");
        assert!(pdf_bytes.starts_with(b"%PDF-"));
        let text = String::from_utf8_lossy(&pdf_bytes);
        assert!(text.contains("/TrimBox"));
        assert!(text.contains("/BleedBox"));
        assert!(text.contains(" k")); // DeviceCMYK fill operator
    }
}
