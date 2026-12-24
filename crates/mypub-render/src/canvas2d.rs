use base64::Engine;
use js_sys::Array;
use mypub_layout::{adjustment_handle_pos, handle_positions, shape_to_path, PathCmd, SmartGuide};
use mypub_model::{
    ColorScheme, DashStyle, DiagonalKind, Emu, FillStyle, ObjectKind, Page, PageObject,
    Publication, Rect, StrokeStyle, TabLeader, TextAlign, VerticalAlign, WordArtWarp,
};
use mypub_text::{collect_page_obstacles, layout_story, StoryLayout};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use wasm_bindgen::JsValue;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlImageElement};
use crate::RenderOverlay;

thread_local! {
    static IMAGE_CACHE: RefCell<HashMap<u64, HtmlImageElement>> = RefCell::new(HashMap::new());
}

/// Computes the CSS-pixel origin `(page_x, page_y)` of the active page inside the viewport canvas.
pub fn page_origin_px(
    canvas_w: f64,
    canvas_h: f64,
    doc: &Publication,
    overlay: &RenderOverlay,
) -> (f64, f64, f64) {
    let dpi = if overlay.screen_dpi > 10.0 { overlay.screen_dpi } else { 96.0 };
    let px_per_emu = (dpi * doc.view.zoom) / 914_400.0;
    let pw = doc.page_setup.width.0 as f64 * px_per_emu;
    let ph = doc.page_setup.height.0 as f64 * px_per_emu;
    let spread_w = if doc.view.two_page_spread && doc.pages.len() > 1 { pw * 2.0 + 6.0 } else { pw };
    let ox = ((canvas_w - spread_w) * 0.5).max(40.0) + overlay.pan_x_px;
    let oy = ((canvas_h - ph) * 0.5).max(40.0) + overlay.pan_y_px;
    (ox, oy, px_per_emu)
}

/// Renders the entire Publisher viewport (Scratch Area, Single/Two-Page Spread, Master Page,
/// Guides, Objects, Linked Text Stories, Smart Guides, Selection Handles & Marquee).
pub fn render_viewport_canvas(
    canvas: &HtmlCanvasElement,
    ctx: &CanvasRenderingContext2d,
    doc: &Publication,
    overlay: &RenderOverlay,
    css_w: f64,
    css_h: f64,
    dpr: f64,
) {
    let target_w = (css_w * dpr).round().max(1.0) as u32;
    let target_h = (css_h * dpr).round().max(1.0) as u32;
    if canvas.width() != target_w || canvas.height() != target_h {
        canvas.set_width(target_w);
        canvas.set_height(target_h);
    }

    ctx.save();
    let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);

    // 1. Scratch Area pasteboard background (Publisher gray)
    ctx.set_fill_style_str(if doc.view.show_scratch_area { "#d2d0ce" } else { "#e8e6e4" });
    ctx.fill_rect(0.0, 0.0, css_w, css_h);

    let (ox, oy, px_per_emu) = page_origin_px(css_w, css_h, doc, overlay);
    let pw = doc.page_setup.width.0 as f64 * px_per_emu;
    let ph = doc.page_setup.height.0 as f64 * px_per_emu;

    // Determine visible pages (single or 2-page spread)
    let active_idx = overlay.active_page_index.min(doc.pages.len().saturating_sub(1));
    let mut visible_pages: Vec<(usize, f64)> = vec![(active_idx, ox)];
    if doc.view.two_page_spread && !doc.view.master_page_view && doc.pages.len() > 1 {
        if active_idx + 1 < doc.pages.len() {
            visible_pages.push((active_idx + 1, ox + pw + 4.0));
        }
    }

    // Collect obstacles across all visible pages & lay out stories once
    let obstacles_by_page: Vec<(usize, Vec<mypub_text::TextWrapObstacle>)> = visible_pages
        .iter()
        .filter_map(|&(pi, _)| doc.pages.get(pi).map(|p| (pi, collect_page_obstacles(p))))
        .collect();

    let mut story_layouts: BTreeMap<u64, StoryLayout> = BTreeMap::new();
    for (&sid, story) in &doc.stories {
        story_layouts.insert(sid, layout_story(doc, story.id, &obstacles_by_page));
    }

    // Render each visible page
    for (p_idx, page_x) in &visible_pages {
        let Some(page) = doc.pages.get(*p_idx) else { continue; };

        ctx.save();
        let _ = ctx.translate(*page_x, oy);

        // Bleed boundary (if enabled in print settings)
        if doc.print_settings.include_bleed && doc.page_setup.bleed.0 > 0 {
            let b = doc.page_setup.bleed.0 as f64 * px_per_emu;
            ctx.set_stroke_style_str("#d13438");
            ctx.set_line_width(1.0);
            let _ = ctx.set_line_dash(&dash_arr(&[5.0, 3.0]));
            ctx.stroke_rect(-b, -b, pw + 2.0 * b, ph + 2.0 * b);
            let _ = ctx.set_line_dash(&Array::new());
        }

        // Page drop shadow
        ctx.set_shadow_color("rgba(0, 0, 0, 0.22)");
        ctx.set_shadow_blur(12.0);
        ctx.set_shadow_offset_x(0.0);
        ctx.set_shadow_offset_y(3.0);

        // Page background
        let bg_fill = page
            .background
            .as_ref()
            .map(|b| &b.fill)
            .or_else(|| doc.master_for_page(page).map(|m| &m.background.fill));
        if let Some(fill) = bg_fill {
            apply_fill_style(ctx, fill, &doc.color_scheme, 0.0, 0.0, pw, ph);
        } else {
            ctx.set_fill_style_str("#ffffff");
        }
        ctx.fill_rect(0.0, 0.0, pw, ph);

        // Reset shadow
        ctx.set_shadow_color("transparent");
        ctx.set_shadow_blur(0.0);
        ctx.set_shadow_offset_x(0.0);
        ctx.set_shadow_offset_y(0.0);

        // Page crisp border
        ctx.set_stroke_style_str("#a19f9d");
        ctx.set_line_width(1.0);
        ctx.stroke_rect(0.0, 0.0, pw, ph);

        // Master page elements
        if doc.view.master_page_view {
            if let Some(master) = doc.masters.first() {
                draw_master_header_footer(ctx, doc, master, *p_idx, pw, ph, px_per_emu);
                for obj in &master.objects {
                    if obj.visible {
                        draw_object(ctx, doc, obj, &story_layouts, px_per_emu, overlay);
                    }
                }
            }
            // Master Page visual watermark badge
            ctx.set_fill_style_str("rgba(7, 117, 104, 0.14)");
            ctx.fill_rect(0.0, 0.0, pw, 22.0);
            ctx.set_fill_style_str("#077568");
            ctx.set_font("600 11px Segoe UI, sans-serif");
            let _ = ctx.fill_text("MASTER PAGE VIEW — Edits apply to all linked pages", 10.0, 15.0);
        } else {
            if let Some(master) = doc.master_for_page(page) {
                ctx.save();
                ctx.set_global_alpha(0.92);
                draw_master_header_footer(ctx, doc, master, *p_idx, pw, ph, px_per_emu);
                for obj in &master.objects {
                    if obj.visible {
                        draw_object(ctx, doc, obj, &story_layouts, px_per_emu, overlay);
                    }
                }
                ctx.restore();
            }

            // Catalog Merge repeating area overlay if active on page
            if let Some(cat_rect) = page.catalog_area {
                let cx = cat_rect.x.0 as f64 * px_per_emu;
                let cy = cat_rect.y.0 as f64 * px_per_emu;
                let cw = cat_rect.width.0 as f64 * px_per_emu;
                let ch = cat_rect.height.0 as f64 * px_per_emu;
                ctx.set_fill_style_str("rgba(7, 117, 104, 0.07)");
                ctx.fill_rect(cx, cy, cw, ch);
                ctx.set_stroke_style_str("#077568");
                ctx.set_line_width(1.5);
                let _ = ctx.set_line_dash(&dash_arr(&[6.0, 4.0]));
                ctx.stroke_rect(cx, cy, cw, ch);
                let _ = ctx.set_line_dash(&Array::new());
                ctx.set_fill_style_str("#077568");
                ctx.set_font("600 10px Segoe UI, sans-serif");
                let _ = ctx.fill_text(
                    &format!("Catalog Merge Area ({}×{} grid)", page.catalog_cols, page.catalog_rows),
                    cx + 6.0,
                    cy - 5.0,
                );
            }

            // Page objects (including objects parked on the Scratch Area!)
            for obj in &page.objects {
                if obj.visible {
                    draw_object(ctx, doc, obj, &story_layouts, px_per_emu, overlay);
                }
            }
        }

        // Layout Guides, Margin Guides, Baseline Grid & Ruler Guides
        if doc.view.show_guides {
            draw_guides(ctx, doc, pw, ph, px_per_emu);
        }

        // Smart Alignment Guides & Selection Handles (for active page)
        if *p_idx == active_idx {
            for sg in &overlay.smart_guides {
                ctx.set_stroke_style_str("#e3008c"); // Classic Publisher magenta snap guide
                ctx.set_line_width(1.0);
                let _ = ctx.set_line_dash(&dash_arr(&[4.0, 3.0]));
                ctx.begin_path();
                match *sg {
                    SmartGuide::Vertical(ex) => {
                        let sx = ex.0 as f64 * px_per_emu;
                        ctx.move_to(sx, -24.0);
                        ctx.line_to(sx, ph + 24.0);
                    }
                    SmartGuide::Horizontal(ey) => {
                        let sy = ey.0 as f64 * px_per_emu;
                        ctx.move_to(-24.0, sy);
                        ctx.line_to(pw + 24.0, sy);
                    }
                }
                ctx.stroke();
                let _ = ctx.set_line_dash(&Array::new());
            }

            // Selection handles
            let objects_slice: &[PageObject] = if doc.view.master_page_view {
                doc.masters.first().map(|m| m.objects.as_slice()).unwrap_or(&[])
            } else {
                &page.objects
            };
            for obj in objects_slice {
                if overlay.selected_ids.contains(&obj.id) {
                    draw_selection_handles(ctx, obj, px_per_emu, overlay.editing_text_id == Some(obj.id));
                }
            }

            // Marquee drag box
            if let Some(mr) = overlay.marquee_rect {
                let norm = mr.normalized();
                let mx = norm.x.0 as f64 * px_per_emu;
                let my = norm.y.0 as f64 * px_per_emu;
                let mw = norm.width.0 as f64 * px_per_emu;
                let mh = norm.height.0 as f64 * px_per_emu;
                ctx.set_fill_style_str("rgba(7, 117, 104, 0.12)");
                ctx.fill_rect(mx, my, mw, mh);
                ctx.set_stroke_style_str("#077568");
                ctx.set_line_width(1.0);
                ctx.stroke_rect(mx, my, mw, mh);
            }
        }

        ctx.restore();
    }

    // Scratch Area subtle hint label in top-left corner of pasteboard
    if doc.view.show_scratch_area && ox > 90.0 {
        ctx.set_fill_style_str("rgba(60, 58, 56, 0.45)");
        ctx.set_font("600 10px Segoe UI, sans-serif");
        let _ = ctx.fill_text("SCRATCH AREA", 12.0, 20.0);
    }

    ctx.restore();
}

fn draw_master_header_footer(
    ctx: &CanvasRenderingContext2d,
    doc: &Publication,
    master: &mypub_model::MasterPage,
    page_idx: usize,
    pw: f64,
    ph: f64,
    px_per_emu: f64,
) {
    if !master.show_header_footer {
        return;
    }
    let page_num = format!("{}", page_idx + 1);
    let total = format!("{}", doc.pages.len());
    let hdr = master.header_text.replace('#', &page_num).replace("{total}", &total);
    let ftr = master.footer_text.replace('#', &page_num).replace("{total}", &total);
    let ml = doc.page_setup.margins.left.0 as f64 * px_per_emu;
    let mt = doc.page_setup.margins.top.0 as f64 * px_per_emu;
    let mb = doc.page_setup.margins.bottom.0 as f64 * px_per_emu;
    let font_px = (9.0 * 12_700.0 * px_per_emu).max(8.0);
    ctx.set_fill_style_str("#605e5c");
    ctx.set_font(&format!("{font_px:.1}px Calibri, Segoe UI, sans-serif"));
    if !hdr.is_empty() {
        ctx.set_text_align("left");
        let _ = ctx.fill_text(&hdr, ml, (mt * 0.65).max(12.0));
    }
    if !ftr.is_empty() {
        ctx.set_text_align("center");
        let _ = ctx.fill_text(&ftr, pw * 0.5, ph - (mb * 0.45).max(8.0));
        ctx.set_text_align("left");
    }
}

fn draw_guides(ctx: &CanvasRenderingContext2d, doc: &Publication, pw: f64, ph: f64, px_per_emu: f64) {
    let cr = doc.page_setup.content_rect();
    let cx = cr.x.0 as f64 * px_per_emu;
    let cy = cr.y.0 as f64 * px_per_emu;
    let cw = cr.width.0 as f64 * px_per_emu;
    let ch = cr.height.0 as f64 * px_per_emu;

    // Blue margin guides (classic Publisher blue)
    ctx.set_stroke_style_str("rgba(0, 120, 212, 0.55)");
    ctx.set_line_width(1.0);
    ctx.stroke_rect(cx, cy, cw, ch);

    // Pink/magenta column & row grid guides
    let cols = doc.guides.columns.max(1) as i64;
    if cols > 1 {
        ctx.set_stroke_style_str("rgba(227, 0, 140, 0.45)");
        let g = doc.guides.col_gutter;
        let col_w = Emu((cr.width.0 - g.0 * (cols - 1)) / cols);
        for c in 0..cols {
            let lx = (cr.x.0 + c * (col_w.0 + g.0)) as f64 * px_per_emu;
            let rx = (cr.x.0 + c * (col_w.0 + g.0) + col_w.0) as f64 * px_per_emu;
            if c > 0 {
                ctx.begin_path(); ctx.move_to(lx, cy); ctx.line_to(lx, cy + ch); ctx.stroke();
            }
            if c + 1 < cols {
                ctx.begin_path(); ctx.move_to(rx, cy); ctx.line_to(rx, cy + ch); ctx.stroke();
            }
        }
    }
    let rows = doc.guides.rows.max(1) as i64;
    if rows > 1 {
        ctx.set_stroke_style_str("rgba(227, 0, 140, 0.45)");
        let g = doc.guides.row_gutter;
        let row_h = Emu((cr.height.0 - g.0 * (rows - 1)) / rows);
        for r in 0..rows {
            let ty = (cr.y.0 + r * (row_h.0 + g.0)) as f64 * px_per_emu;
            let by = (cr.y.0 + r * (row_h.0 + g.0) + row_h.0) as f64 * px_per_emu;
            if r > 0 {
                ctx.begin_path(); ctx.move_to(cx, ty); ctx.line_to(cx + cw, ty); ctx.stroke();
            }
            if r + 1 < rows {
                ctx.begin_path(); ctx.move_to(cx, by); ctx.line_to(cx + cw, by); ctx.stroke();
            }
        }
    }

    // Green Ruler Guides
    ctx.set_stroke_style_str("#107c10");
    let _ = ctx.set_line_dash(&dash_arr(&[6.0, 4.0]));
    for &vx in &doc.guides.v_ruler_guides {
        let sx = vx.0 as f64 * px_per_emu;
        ctx.begin_path(); ctx.move_to(sx, 0.0); ctx.line_to(sx, ph); ctx.stroke();
    }
    for &hy in &doc.guides.h_ruler_guides {
        let sy = hy.0 as f64 * px_per_emu;
        ctx.begin_path(); ctx.move_to(0.0, sy); ctx.line_to(pw, sy); ctx.stroke();
    }
    let _ = ctx.set_line_dash(&Array::new());

    // Baseline grid
    if doc.view.show_baselines {
        ctx.set_stroke_style_str("rgba(0, 178, 148, 0.35)");
        let step = Emu::from_pt(doc.guides.baseline_spacing_pt.max(6.0) as f64).0 as f64 * px_per_emu;
        let mut by = Emu::from_pt(doc.guides.baseline_offset_pt as f64).0 as f64 * px_per_emu;
        while by < ph {
            ctx.begin_path(); ctx.move_to(cx, by); ctx.line_to(cx + cw, by); ctx.stroke();
            by += step;
        }
    }
}

fn draw_object(
    ctx: &CanvasRenderingContext2d,
    doc: &Publication,
    obj: &PageObject,
    story_layouts: &BTreeMap<u64, StoryLayout>,
    px_per_emu: f64,
    overlay: &RenderOverlay,
) {
    let x = obj.bounds.x.0 as f64 * px_per_emu;
    let y = obj.bounds.y.0 as f64 * px_per_emu;
    let w = obj.bounds.width.0 as f64 * px_per_emu;
    let h = obj.bounds.height.0 as f64 * px_per_emu;
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;

    ctx.save();
    ctx.set_global_alpha(obj.opacity as f64);
    if obj.rotation_deg.abs() > 1e-3 || obj.flip_h || obj.flip_v {
        let _ = ctx.translate(cx, cy);
        if obj.rotation_deg.abs() > 1e-3 {
            let _ = ctx.rotate(obj.rotation_deg.to_radians());
        }
        if obj.flip_h || obj.flip_v {
            let _ = ctx.scale(if obj.flip_h { -1.0 } else { 1.0 }, if obj.flip_v { -1.0 } else { 1.0 });
        }
        let _ = ctx.translate(-cx, -cy);
    }

    match &obj.kind {
        ObjectKind::Shape(sd) => {
            if let Some(sh) = &sd.effects.shadow {
                ctx.set_shadow_color(&sh.color.to_css(&doc.color_scheme));
                ctx.set_shadow_blur(sh.blur_pt as f64 * 12_700.0 * px_per_emu);
                ctx.set_shadow_offset_x(sh.offset_x_pt as f64 * 12_700.0 * px_per_emu);
                ctx.set_shadow_offset_y(sh.offset_y_pt as f64 * 12_700.0 * px_per_emu);
            }
            let cmds = shape_to_path(&sd.shape_kind, obj.bounds, &sd.adjustments);
            trace_path(ctx, &cmds, px_per_emu);
            if !matches!(sd.fill, FillStyle::None) {
                apply_fill_style(ctx, &sd.fill, &doc.color_scheme, x, y, w, h);
                ctx.fill();
            }
            ctx.set_shadow_color("transparent");
            ctx.set_shadow_blur(0.0);
            if !sd.stroke.color.is_none() && sd.stroke.width_pt > 0.0 {
                apply_stroke_style(ctx, &sd.stroke, &doc.color_scheme, px_per_emu);
                ctx.stroke();
                let _ = ctx.set_line_dash(&Array::new());
            }
            if let Some(lbl) = &sd.label {
                let fp = (11.0 * 12_700.0 * px_per_emu).max(9.0);
                ctx.set_fill_style_str("#ffffff");
                ctx.set_font(&format!("600 {fp:.1}px Calibri, Segoe UI, sans-serif"));
                ctx.set_text_align("center");
                let _ = ctx.fill_text(lbl, cx, cy + fp * 0.35);
                ctx.set_text_align("left");
            }
        }
        ObjectKind::TextBox(tb) => {
            if !matches!(tb.fill, FillStyle::None) {
                apply_fill_style(ctx, &tb.fill, &doc.color_scheme, x, y, w, h);
                ctx.fill_rect(x, y, w, h);
            }
            if !tb.stroke.color.is_none() && tb.stroke.width_pt > 0.0 {
                apply_stroke_style(ctx, &tb.stroke, &doc.color_scheme, px_per_emu);
                ctx.stroke_rect(x, y, w, h);
                let _ = ctx.set_line_dash(&Array::new());
            } else if doc.view.show_boundaries {
                // Classic Publisher dotted gray text box boundary
                ctx.set_stroke_style_str("rgba(120, 120, 120, 0.55)");
                ctx.set_line_width(1.0);
                let _ = ctx.set_line_dash(&dash_arr(&[3.0, 3.0]));
                ctx.stroke_rect(x, y, w, h);
                let _ = ctx.set_line_dash(&Array::new());
            }

            // Clip & render laid-out story lines
            ctx.save();
            ctx.begin_path();
            ctx.rect(x, y, w, h);
            ctx.clip();

            let mut frame_overflow = false;
            if let Some(sl) = story_layouts.get(&tb.story_id.0) {
                if let Some(fl) = sl.frames.iter().find(|f| f.frame_id == obj.id) {
                    frame_overflow = fl.has_overflow;
                    for dc in &fl.drop_caps {
                        let fpx = (dc.font_size_pt as f64 * 12_700.0 * px_per_emu).max(8.0);
                        ctx.set_fill_style_str(&dc.color.to_css(&doc.color_scheme));
                        ctx.set_font(&format!("700 {fpx:.1}px {}", dc.font_family));
                        let _ = ctx.fill_text(&dc.text, dc.x.0 as f64 * px_per_emu, (dc.y + dc.height).0 as f64 * px_per_emu - 2.0);
                    }
                    for line in &fl.lines {
                        let by = line.baseline_y.0 as f64 * px_per_emu;
                        for sp in &line.spans {
                            if let Some((leader, lx0, lx1)) = sp.leader {
                                if leader != TabLeader::None {
                                    let ch = match leader {
                                        TabLeader::Dots => ".",
                                        TabLeader::Dashes => "-",
                                        TabLeader::Underline => "_",
                                        TabLeader::None => "",
                                    };
                                    ctx.set_fill_style_str(&sp.color.to_css(&doc.color_scheme));
                                    let fpx = (sp.font_size_pt as f64 * 12_700.0 * px_per_emu).max(6.0);
                                    ctx.set_font(&format!("{fpx:.1}px {}", sp.font_family));
                                    let mut gx = lx0.0 as f64 * px_per_emu + 2.0;
                                    let end_x = lx1.0 as f64 * px_per_emu - 2.0;
                                    while gx < end_x {
                                        let _ = ctx.fill_text(ch, gx, by);
                                        gx += fpx * 0.45;
                                    }
                                }
                                continue;
                            }
                            if sp.text.is_empty() { continue; }
                            let fpx = (sp.font_size_pt as f64 * 12_700.0 * px_per_emu).max(5.0);
                            let weight = if sp.bold { "700" } else { "400" };
                            let style = if sp.italic { "italic" } else { "normal" };
                            ctx.set_font(&format!("{style} {weight} {fpx:.2}px {}", sp.font_family));
                            ctx.set_fill_style_str(&sp.color.to_css(&doc.color_scheme));
                            let sx = sp.x.0 as f64 * px_per_emu;
                            let sy = if sp.superscript {
                                by - fpx * 0.35
                            } else if sp.subscript {
                                by + fpx * 0.20
                            } else {
                                by
                            };
                            // Highlight Merge Fields gently when Show Fields is on
                            if doc.view.show_fields && sp.text.contains('«') && sp.text.contains('»') {
                                let sw = sp.width.0 as f64 * px_per_emu;
                                ctx.set_fill_style_str("rgba(7, 117, 104, 0.14)");
                                ctx.fill_rect(sx - 1.0, by - fpx * 0.85, sw + 2.0, fpx * 1.1);
                                ctx.set_fill_style_str(&sp.color.to_css(&doc.color_scheme));
                            }
                            let _ = ctx.fill_text(&sp.text, sx, sy);
                            if sp.underline {
                                let sw = sp.width.0 as f64 * px_per_emu;
                                ctx.fill_rect(sx, sy + 1.5, sw, (fpx * 0.07).max(1.0));
                            }
                            if sp.strikethrough {
                                let sw = sp.width.0 as f64 * px_per_emu;
                                ctx.fill_rect(sx, sy - fpx * 0.32, sw, (fpx * 0.07).max(1.0));
                            }
                        }
                        if doc.view.show_non_printing && line.is_para_end {
                            ctx.set_fill_style_str("rgba(0, 120, 212, 0.55)");
                            ctx.set_font("10px Segoe UI, sans-serif");
                            let _ = ctx.fill_text("¶", (line.x + line.width).0 as f64 * px_per_emu + 2.0, by);
                        }
                    }
                }
            }
            ctx.restore();

            // Classic Publisher red "..." Text in Overflow badge at bottom-right
            if frame_overflow {
                ctx.set_fill_style_str("#d13438");
                ctx.fill_rect(x + w - 20.0, y + h - 14.0, 20.0, 14.0);
                ctx.set_fill_style_str("#ffffff");
                ctx.set_font("700 11px Segoe UI, sans-serif");
                let _ = ctx.fill_text("...", x + w - 16.0, y + h - 4.0);
            }
            // Linked Story chain indicator badge
            if let Some(story) = doc.get_story(tb.story_id) {
                if story.linked_frames.len() > 1 {
                    if let Some(idx) = story.linked_frames.iter().position(|id| *id == obj.id) {
                        ctx.set_fill_style_str("#077568");
                        ctx.fill_rect(x + w - 22.0, y - 13.0, 22.0, 13.0);
                        ctx.set_fill_style_str("#ffffff");
                        ctx.set_font("600 9px Segoe UI, sans-serif");
                        let _ = ctx.fill_text(&format!("🔗{}", idx + 1), x + w - 20.0, y - 3.0);
                    }
                }
            }
            // Target highlight when user is in "Create Link" pitcher mode
            if overlay.linking_from_id.is_some() && overlay.linking_from_id != Some(obj.id) {
                ctx.set_stroke_style_str("#077568");
                ctx.set_line_width(2.0);
                ctx.stroke_rect(x - 2.0, y - 2.0, w + 4.0, h + 4.0);
            }
        }
        ObjectKind::Picture(pic) => {
            ctx.save();
            if let Some(shape) = &pic.crop_shape {
                let cmds = shape_to_path(shape, obj.bounds, &shape.default_adjustments());
                trace_path(ctx, &cmds, px_per_emu);
                ctx.clip();
            }
            if let Some(aid) = pic.asset_id {
                if let Some(asset) = doc.get_asset(aid) {
                    let img = get_or_load_image(aid.0, &asset.mime, &asset.bytes);
                    if img.complete() && img.natural_width() > 0 {
                        let filter = build_pic_filter(pic);
                        if !filter.is_empty() {
                            ctx.set_filter(&filter);
                        }
                        let nw = img.natural_width() as f64;
                        let nh = img.natural_height() as f64;
                        let sx = (pic.crop.left as f64 * nw).clamp(0.0, nw - 1.0);
                        let sy = (pic.crop.top as f64 * nh).clamp(0.0, nh - 1.0);
                        let sw = (nw * (1.0 - pic.crop.left as f64 - pic.crop.right as f64)).max(1.0);
                        let sh = (nh * (1.0 - pic.crop.top as f64 - pic.crop.bottom as f64)).max(1.0);
                        let _ = ctx.draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
                            &img, sx, sy, sw, sh, x, y, w, h,
                        );
                        ctx.set_filter("none");
                    } else {
                        draw_placeholder_box(ctx, x, y, w, h, "Loading image…");
                    }
                }
            } else {
                let label = pic.merge_field.as_deref().map(|f| format!("«{f}»")).unwrap_or_else(|| "Picture Placeholder".into());
                draw_placeholder_box(ctx, x, y, w, h, &label);
            }
            ctx.restore();

            if !pic.border.color.is_none() && pic.border.width_pt > 0.0 {
                apply_stroke_style(ctx, &pic.border, &doc.color_scheme, px_per_emu);
                ctx.stroke_rect(x, y, w, h);
                let _ = ctx.set_line_dash(&Array::new());
            }
            if let Some(cap) = &pic.caption {
                ctx.set_fill_style_str("rgba(0,0,0,0.65)");
                ctx.fill_rect(x, y + h - 20.0, w, 20.0);
                ctx.set_fill_style_str("#ffffff");
                ctx.set_font("italic 10px Segoe UI, sans-serif");
                let _ = ctx.fill_text(cap, x + 6.0, y + h - 6.0);
            }
        }
        ObjectKind::Table(tbl) => {
            let mut ry = obj.bounds.y;
            for r in 0..tbl.rows {
                let mut rx = obj.bounds.x;
                let rh = tbl.row_heights.get(r).copied().unwrap_or(Emu::from_inches(0.3));
                for c in 0..tbl.cols {
                    let cw = tbl.col_widths.get(c).copied().unwrap_or(Emu::from_inches(1.0));
                    let cell = &tbl.cells[r][c];
                    if cell.merged_into.is_none() {
                        let span_w: Emu = (c..(c + cell.col_span).min(tbl.cols))
                            .map(|cc| tbl.col_widths.get(cc).copied().unwrap_or(cw))
                            .fold(Emu::ZERO, |a, b| a + b);
                        let span_h: Emu = (r..(r + cell.row_span).min(tbl.rows))
                            .map(|rr| tbl.row_heights.get(rr).copied().unwrap_or(rh))
                            .fold(Emu::ZERO, |a, b| a + b);
                        let cx0 = rx.0 as f64 * px_per_emu;
                        let cy0 = ry.0 as f64 * px_per_emu;
                        let cw0 = span_w.0 as f64 * px_per_emu;
                        let ch0 = span_h.0 as f64 * px_per_emu;
                        apply_fill_style(ctx, &cell.fill, &doc.color_scheme, cx0, cy0, cw0, ch0);
                        ctx.fill_rect(cx0, cy0, cw0, ch0);
                        apply_stroke_style(ctx, &cell.border_top, &doc.color_scheme, px_per_emu);
                        ctx.stroke_rect(cx0, cy0, cw0, ch0);
                        let _ = ctx.set_line_dash(&Array::new());

                        if cell.diagonal != DiagonalKind::None {
                            ctx.begin_path();
                            if matches!(cell.diagonal, DiagonalKind::Down | DiagonalKind::Cross) {
                                ctx.move_to(cx0, cy0); ctx.line_to(cx0 + cw0, cy0 + ch0);
                            }
                            if matches!(cell.diagonal, DiagonalKind::Up | DiagonalKind::Cross) {
                                ctx.move_to(cx0, cy0 + ch0); ctx.line_to(cx0 + cw0, cy0);
                            }
                            ctx.stroke();
                        }
                        if !cell.text.is_empty() {
                            let fpx = (cell.font_size_pt as f64 * 12_700.0 * px_per_emu).max(7.0);
                            let weight = if cell.bold { "700" } else { "400" };
                            let style = if cell.italic { "italic" } else { "normal" };
                            ctx.set_font(&format!("{style} {weight} {fpx:.1}px Calibri, Segoe UI, sans-serif"));
                            ctx.set_fill_style_str(&cell.text_color.to_css(&doc.color_scheme));
                            let (align_str, tx) = match cell.align {
                                TextAlign::Left | TextAlign::Justify => ("left", cx0 + 4.0),
                                TextAlign::Center => ("center", cx0 + cw0 * 0.5),
                                TextAlign::Right => ("right", cx0 + cw0 - 4.0),
                            };
                            let ty = match cell.v_align {
                                VerticalAlign::Top => cy0 + fpx + 2.0,
                                VerticalAlign::Middle => cy0 + ch0 * 0.5 + fpx * 0.35,
                                VerticalAlign::Bottom => cy0 + ch0 - 4.0,
                            };
                            ctx.set_text_align(align_str);
                            let _ = ctx.fill_text(&cell.text, tx, ty);
                            ctx.set_text_align("left");
                        }
                    }
                    rx += cw;
                }
                ry += rh;
            }
        }
        ObjectKind::WordArt(wa) => {
            let fpx = (wa.font_size_pt as f64 * 12_700.0 * px_per_emu).max(10.0);
            ctx.set_font(&format!("700 {fpx:.1}px {}", wa.font_family));
            if let Some(sh) = &wa.effects.shadow {
                ctx.set_shadow_color(&sh.color.to_css(&doc.color_scheme));
                ctx.set_shadow_blur(sh.blur_pt as f64 * 12_700.0 * px_per_emu);
                ctx.set_shadow_offset_x(sh.offset_x_pt as f64 * 12_700.0 * px_per_emu);
                ctx.set_shadow_offset_y(sh.offset_y_pt as f64 * 12_700.0 * px_per_emu);
            }
            apply_fill_style(ctx, &wa.fill, &doc.color_scheme, x, y, w, h);
            let chars: Vec<char> = wa.text.chars().collect();
            let n = chars.len().max(1) as f64;
            ctx.set_text_align("center");
            for (i, ch) in chars.iter().enumerate() {
                let t = if n <= 1.0 { 0.5 } else { i as f64 / (n - 1.0) };
                let px = x + w * (0.08 + 0.84 * t);
                let dy = match wa.warp {
                    WordArtWarp::Plain => 0.0,
                    WordArtWarp::ArchUp => -((t * std::f64::consts::PI).sin()) * h * 0.28,
                    WordArtWarp::ArchDown => ((t * std::f64::consts::PI).sin()) * h * 0.28,
                    WordArtWarp::Wave => ((t * 2.0 * std::f64::consts::PI).sin()) * h * 0.20,
                    WordArtWarp::ChevronUp => -(1.0 - (2.0 * t - 1.0).abs()) * h * 0.26,
                    WordArtWarp::SlantUp => (0.5 - t) * h * 0.30,
                    WordArtWarp::Inflate => 0.0,
                    WordArtWarp::Circle => -((t * std::f64::consts::PI).sin()) * h * 0.35,
                };
                let s = ch.to_string();
                let py = y + h * 0.65 + dy;
                let _ = ctx.fill_text(&s, px, py);
                if !wa.stroke.color.is_none() && wa.stroke.width_pt > 0.0 {
                    apply_stroke_style(ctx, &wa.stroke, &doc.color_scheme, px_per_emu);
                    let _ = ctx.stroke_text(&s, px, py);
                }
            }
            ctx.set_text_align("left");
            ctx.set_shadow_color("transparent");
            ctx.set_shadow_blur(0.0);
        }
        ObjectKind::Group { children } => {
            for ch in children {
                if ch.visible {
                    draw_object(ctx, doc, ch, story_layouts, px_per_emu, overlay);
                }
            }
        }
    }

    ctx.restore();
}

fn draw_selection_handles(ctx: &CanvasRenderingContext2d, obj: &PageObject, px_per_emu: f64, is_editing: bool) {
    let x = obj.bounds.x.0 as f64 * px_per_emu;
    let y = obj.bounds.y.0 as f64 * px_per_emu;
    let w = obj.bounds.width.0 as f64 * px_per_emu;
    let h = obj.bounds.height.0 as f64 * px_per_emu;
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;

    ctx.save();
    if obj.rotation_deg.abs() > 1e-3 {
        let _ = ctx.translate(cx, cy);
        let _ = ctx.rotate(obj.rotation_deg.to_radians());
        let _ = ctx.translate(-cx, -cy);
    }

    // Selection border
    ctx.set_stroke_style_str(if is_editing { "#077568" } else { "#0078d4" });
    ctx.set_line_width(if is_editing { 1.5 } else { 1.2 });
    if is_editing {
        let _ = ctx.set_line_dash(&dash_arr(&[4.0, 2.0]));
    }
    ctx.stroke_rect(x, y, w, h);
    let _ = ctx.set_line_dash(&Array::new());

    // Stem to rotation handle
    let rot_offset = Emu((22.0 / px_per_emu) as i64);
    ctx.begin_path();
    ctx.move_to(cx, y);
    ctx.line_to(cx, y - 22.0);
    ctx.stroke();

    // 8 square resize handles + circular rotation handle
    for (kind, pt) in handle_positions(obj.bounds, rot_offset) {
        let hx = pt.x.0 as f64 * px_per_emu;
        let hy = pt.y.0 as f64 * px_per_emu;
        ctx.set_fill_style_str("#ffffff");
        ctx.set_stroke_style_str("#077568");
        ctx.set_line_width(1.5);
        if matches!(kind, mypub_layout::HandleKind::Rotate) {
            ctx.begin_path();
            let _ = ctx.arc(hx, hy, 5.0, 0.0, std::f64::consts::TAU);
            ctx.fill();
            ctx.stroke();
        } else {
            ctx.fill_rect(hx - 4.0, hy - 4.0, 8.0, 8.0);
            ctx.stroke_rect(hx - 4.0, hy - 4.0, 8.0, 8.0);
        }
    }

    // Yellow diamond adjustment handle for parametric AutoShapes
    if let ObjectKind::Shape(sd) = &obj.kind {
        if let Some((ax, ay)) = adjustment_handle_pos(&sd.shape_kind, obj.bounds, &sd.adjustments) {
            let sx = ax * px_per_emu;
            let sy = ay * px_per_emu;
            ctx.set_fill_style_str("#ffb900");
            ctx.set_stroke_style_str("#605e5c");
            ctx.begin_path();
            ctx.move_to(sx, sy - 5.0);
            ctx.line_to(sx + 5.0, sy);
            ctx.line_to(sx, sy + 5.0);
            ctx.line_to(sx - 5.0, sy);
            ctx.close_path();
            ctx.fill();
            ctx.stroke();
        }
    }

    ctx.restore();
}

fn draw_placeholder_box(ctx: &CanvasRenderingContext2d, x: f64, y: f64, w: f64, h: f64, label: &str) {
    ctx.set_fill_style_str("#edebe9");
    ctx.fill_rect(x, y, w, h);
    ctx.set_stroke_style_str("#8a8886");
    ctx.set_line_width(1.0);
    let _ = ctx.set_line_dash(&dash_arr(&[5.0, 4.0]));
    ctx.stroke_rect(x, y, w, h);
    let _ = ctx.set_line_dash(&Array::new());
    ctx.set_fill_style_str("#605e5c");
    ctx.set_font("600 11px Segoe UI, sans-serif");
    ctx.set_text_align("center");
    let _ = ctx.fill_text("🖼", x + w * 0.5, y + h * 0.5 - 6.0);
    let _ = ctx.fill_text(label, x + w * 0.5, y + h * 0.5 + 12.0);
    ctx.set_text_align("left");
}

fn trace_path(ctx: &CanvasRenderingContext2d, cmds: &[PathCmd], scale: f64) {
    ctx.begin_path();
    for cmd in cmds {
        match *cmd {
            PathCmd::MoveTo(x, y) => ctx.move_to(x * scale, y * scale),
            PathCmd::LineTo(x, y) => ctx.line_to(x * scale, y * scale),
            PathCmd::QuadTo(cx, cy, x, y) => ctx.quadratic_curve_to(cx * scale, cy * scale, x * scale, y * scale),
            PathCmd::CubicTo(c1x, c1y, c2x, c2y, x, y) => {
                ctx.bezier_curve_to(c1x * scale, c1y * scale, c2x * scale, c2y * scale, x * scale, y * scale);
            }
            PathCmd::Close => ctx.close_path(),
        }
    }
}

fn apply_fill_style(
    ctx: &CanvasRenderingContext2d,
    fill: &FillStyle,
    scheme: &ColorScheme,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
) {
    match fill {
        FillStyle::None => ctx.set_fill_style_str("transparent"),
        FillStyle::Solid(c) => ctx.set_fill_style_str(&c.to_css(scheme)),
        FillStyle::LinearGradient { angle_deg, stops } => {
            let rad = (*angle_deg as f64).to_radians();
            let dx = rad.cos() * w * 0.5;
            let dy = rad.sin() * h * 0.5;
            let cx = x + w * 0.5;
            let cy = y + h * 0.5;
            let grad = ctx.create_linear_gradient(cx - dx, cy - dy, cx + dx, cy + dy);
            for st in stops {
                let _ = grad.add_color_stop(st.offset.clamp(0.0, 1.0), &st.color.to_css(scheme));
            }
            ctx.set_fill_style_canvas_gradient(&grad);
        }
        FillStyle::RadialGradient { stops } => {
            let cx = x + w * 0.5;
            let cy = y + h * 0.5;
            if let Ok(grad) = ctx.create_radial_gradient(cx, cy, 0.0, cx, cy, w.max(h) * 0.55) {
                for st in stops {
                    let _ = grad.add_color_stop(st.offset.clamp(0.0, 1.0), &st.color.to_css(scheme));
                }
                ctx.set_fill_style_canvas_gradient(&grad);
            }
        }
        FillStyle::Pattern { foreground, .. } => ctx.set_fill_style_str(&foreground.to_css(scheme)),
        FillStyle::Picture { .. } => ctx.set_fill_style_str("#d2d0ce"),
    }
}

fn apply_stroke_style(
    ctx: &CanvasRenderingContext2d,
    stroke: &StrokeStyle,
    scheme: &ColorScheme,
    px_per_emu: f64,
) {
    ctx.set_stroke_style_str(&stroke.color.to_css(scheme));
    ctx.set_line_width((stroke.width_pt as f64 * 12_700.0 * px_per_emu).max(0.75));
    let arr = match stroke.dash {
        DashStyle::Solid => Array::new(),
        DashStyle::Dash => dash_arr(&[6.0, 4.0]),
        DashStyle::Dot => dash_arr(&[2.0, 3.0]),
        DashStyle::DashDot => dash_arr(&[6.0, 3.0, 2.0, 3.0]),
        DashStyle::LongDash => dash_arr(&[12.0, 4.0]),
    };
    let _ = ctx.set_line_dash(&arr);
}

fn dash_arr(vals: &[f64]) -> Array {
    let a = Array::new();
    for &v in vals {
        a.push(&JsValue::from_f64(v));
    }
    a
}

fn build_pic_filter(pic: &mypub_model::PictureData) -> String {
    let mut parts = Vec::new();
    if pic.brightness.abs() > 0.01 {
        parts.push(format!("brightness({:.2})", (1.0 + pic.brightness).max(0.1)));
    }
    if pic.contrast.abs() > 0.01 {
        parts.push(format!("contrast({:.2})", (1.0 + pic.contrast).max(0.1)));
    }
    match &pic.recolor {
        mypub_model::RecolorMode::None => {}
        mypub_model::RecolorMode::Grayscale => parts.push("grayscale(100%)".into()),
        mypub_model::RecolorMode::Sepia => parts.push("sepia(100%)".into()),
        mypub_model::RecolorMode::Washout => parts.push("brightness(1.45) contrast(0.65)".into()),
        mypub_model::RecolorMode::BlackAndWhite => parts.push("grayscale(100%) contrast(2.2)".into()),
        mypub_model::RecolorMode::Tint(_) => parts.push("sepia(60%) hue-rotate(130deg) saturate(1.4)".into()),
    }
    parts.join(" ")
}

fn get_or_load_image(asset_id: u64, mime: &str, bytes: &[u8]) -> HtmlImageElement {
    IMAGE_CACHE.with(|cache| {
        let mut map = cache.borrow_mut();
        if let Some(img) = map.get(&asset_id) {
            return img.clone();
        }
        let img = HtmlImageElement::new().expect("HtmlImageElement::new");
        let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
        img.set_src(&format!("data:{mime};base64,{b64}"));
        map.insert(asset_id, img.clone());
        img
    })
}

#[allow(dead_code)]
fn _keep(_: (&Page, &Rect)) {}
