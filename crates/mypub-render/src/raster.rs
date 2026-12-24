use image::{ImageBuffer, ImageFormat, Rgba};
use mypub_layout::{shape_to_path, PathCmd};
use mypub_model::{Color, ColorScheme, FillStyle, ObjectKind, PageObject, Publication};
use std::io::Cursor;
use tiny_skia::{Color as SkColor, FillRule, Paint, PathBuilder, Pixmap, Stroke, Transform};

/// Pure-Rust deterministic pixel rasterizer via `tiny-skia` for PNG/JPEG export & thumbnails.
pub fn render_page_to_pixmap(doc: &Publication, page_index: usize, dpi: f64) -> Option<Pixmap> {
    let page = doc.pages.get(page_index)?;
    let w_px = (doc.page_setup.width.to_px(dpi).round() as u32).clamp(16, 8192);
    let h_px = (doc.page_setup.height.to_px(dpi).round() as u32).clamp(16, 8192);
    let mut pixmap = Pixmap::new(w_px, h_px)?;
    let scale = (dpi / 914_400.0) as f32; // EMU -> px

    // Page background
    let bg_color = page
        .background
        .as_ref()
        .and_then(|b| match &b.fill {
            FillStyle::Solid(c) => Some(c.resolve_rgba(&doc.color_scheme)),
            _ => None,
        })
        .unwrap_or((255, 255, 255, 255));
    pixmap.fill(SkColor::from_rgba8(bg_color.0, bg_color.1, bg_color.2, bg_color.3));

    if let Some(master) = doc.master_for_page(page) {
        for obj in &master.objects {
            if obj.visible {
                draw_object_skia(doc, obj, scale, &mut pixmap);
            }
        }
    }

    for obj in &page.objects {
        if obj.visible {
            draw_object_skia(doc, obj, scale, &mut pixmap);
        }
    }

    Some(pixmap)
}

pub fn export_page_png(doc: &Publication, page_index: usize, dpi: f64) -> Result<Vec<u8>, String> {
    let pm = render_page_to_pixmap(doc, page_index, dpi)
        .ok_or_else(|| "Failed to allocate raster surface for page".to_string())?;
    pm.encode_png().map_err(|e| format!("PNG encode error: {e}"))
}

pub fn export_page_jpeg(doc: &Publication, page_index: usize, dpi: f64, quality: u8) -> Result<Vec<u8>, String> {
    let pm = render_page_to_pixmap(doc, page_index, dpi)
        .ok_or_else(|| "Failed to allocate raster surface for page".to_string())?;
    let w = pm.width();
    let h = pm.height();
    // tiny-skia uses premultiplied RGBA; unpremultiply onto white for JPEG
    let mut rgb_buf = Vec::with_capacity((w * h * 3) as usize);
    for px in pm.data().chunks_exact(4) {
        let a = px[3] as f32 / 255.0;
        let inv = 1.0 - a;
        rgb_buf.push((px[0] as f32 + 255.0 * inv).clamp(0.0, 255.0) as u8);
        rgb_buf.push((px[1] as f32 + 255.0 * inv).clamp(0.0, 255.0) as u8);
        rgb_buf.push((px[2] as f32 + 255.0 * inv).clamp(0.0, 255.0) as u8);
    }
    let img: ImageBuffer<image::Rgb<u8>, Vec<u8>> =
        ImageBuffer::from_raw(w, h, rgb_buf).ok_or_else(|| "JPEG buffer mismatch".to_string())?;
    let mut out = Cursor::new(Vec::new());
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality.clamp(10, 100));
    encoder
        .encode_image(&img)
        .map_err(|e| format!("JPEG encode error: {e}"))?;
    Ok(out.into_inner())
}

fn draw_object_skia(doc: &Publication, obj: &PageObject, scale: f32, pixmap: &mut Pixmap) {
    let cx = obj.bounds.center_x().0 as f32 * scale;
    let cy = obj.bounds.center_y().0 as f32 * scale;
    let transform = if obj.rotation_deg.abs() > 1e-3 {
        Transform::from_rotate_at(obj.rotation_deg as f32, cx, cy)
    } else {
        Transform::identity()
    };

    match &obj.kind {
        ObjectKind::Shape(sd) => {
            let cmds = shape_to_path(&sd.shape_kind, obj.bounds, &sd.adjustments);
            if let Some(path) = cmds_to_skia_path(&cmds, scale) {
                if let Some(c) = first_fill_color(&sd.fill, &doc.color_scheme) {
                    let mut paint = Paint::default();
                    paint.set_color(c);
                    paint.anti_alias = true;
                    pixmap.fill_path(&path, &paint, FillRule::Winding, transform, None);
                }
                if !sd.stroke.color.is_none() && sd.stroke.width_pt > 0.0 {
                    let (r, g, b, a) = sd.stroke.color.resolve_rgba(&doc.color_scheme);
                    let mut paint = Paint::default();
                    paint.set_color(SkColor::from_rgba8(r, g, b, a));
                    paint.anti_alias = true;
                    let stroke = Stroke {
                        width: (sd.stroke.width_pt * 12_700.0 * scale).max(1.0),
                        ..Stroke::default()
                    };
                    pixmap.stroke_path(&path, &paint, &stroke, transform, None);
                }
            }
        }
        ObjectKind::TextBox(tb) => {
            let rect_path = rect_to_skia_path(obj.bounds, scale);
            if let Some(path) = rect_path {
                if let Some(c) = first_fill_color(&tb.fill, &doc.color_scheme) {
                    let mut paint = Paint::default();
                    paint.set_color(c);
                    pixmap.fill_path(&path, &paint, FillRule::Winding, transform, None);
                }
                if !tb.stroke.color.is_none() && tb.stroke.width_pt > 0.0 {
                    let (r, g, b, a) = tb.stroke.color.resolve_rgba(&doc.color_scheme);
                    let mut paint = Paint::default();
                    paint.set_color(SkColor::from_rgba8(r, g, b, a));
                    let stroke = Stroke {
                        width: (tb.stroke.width_pt * 12_700.0 * scale).max(1.0),
                        ..Stroke::default()
                    };
                    pixmap.stroke_path(&path, &paint, &stroke, transform, None);
                }
            }
            // Draw schematic text bars in raster fallback so thumbnails & PNGs reflect text density
            let layout = mypub_text::layout_story(doc, tb.story_id, &[]);
            if let Some(fl) = layout.frames.iter().find(|f| f.frame_id == obj.id) {
                for line in &fl.lines {
                    for sp in &line.spans {
                        if sp.text.trim().is_empty() {
                            continue;
                        }
                        let (r, g, b, a) = sp.color.resolve_rgba(&doc.color_scheme);
                        let mut paint = Paint::default();
                        paint.set_color(SkColor::from_rgba8(r, g, b, (a as f32 * 0.85) as u8));
                        let lx = sp.x.0 as f32 * scale;
                        let ly = (line.y.0 as f32 + line.height.0 as f32 * 0.25) * scale;
                        let lw = (sp.width.0 as f32 * scale).max(1.0);
                        let lh = (sp.font_size_pt * 12_700.0 * scale * 0.65).max(1.5);
                        if let Some(rect) = tiny_skia::Rect::from_xywh(lx, ly, lw, lh) {
                            let p = PathBuilder::from_rect(rect);
                            pixmap.fill_path(&p, &paint, FillRule::Winding, transform, None);
                        }
                    }
                }
            }
        }
        ObjectKind::Picture(pic) => {
            let x = obj.bounds.x.0 as f32 * scale;
            let y = obj.bounds.y.0 as f32 * scale;
            let w = (obj.bounds.width.0 as f32 * scale).max(1.0);
            let h = (obj.bounds.height.0 as f32 * scale).max(1.0);
            if let Some(aid) = pic.asset_id {
                if let Some(asset) = doc.get_asset(aid) {
                    if let Ok(decoded) = image::load_from_memory(&asset.bytes) {
                        let resized = decoded.resize_exact(w.round() as u32, h.round() as u32, image::imageops::FilterType::Triangle).to_rgba8();
                        blit_rgba(&resized, x.round() as i32, y.round() as i32, pixmap);
                    }
                }
            } else if let Some(rect) = tiny_skia::Rect::from_xywh(x, y, w, h) {
                let p = PathBuilder::from_rect(rect);
                let mut paint = Paint::default();
                paint.set_color(SkColor::from_rgba8(225, 223, 221, 255));
                pixmap.fill_path(&p, &paint, FillRule::Winding, transform, None);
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
                        let cell_rect = mypub_model::Rect::new(rx, ry, cw, rh);
                        if let Some(path) = rect_to_skia_path(cell_rect, scale) {
                            if let Some(col) = first_fill_color(&cell.fill, &doc.color_scheme) {
                                let mut paint = Paint::default();
                                paint.set_color(col);
                                pixmap.fill_path(&path, &paint, FillRule::Winding, transform, None);
                            }
                            let mut sp = Paint::default();
                            sp.set_color(SkColor::from_rgba8(180, 180, 180, 255));
                            let st = Stroke { width: 1.0, ..Stroke::default() };
                            pixmap.stroke_path(&path, &sp, &st, transform, None);
                        }
                    }
                    rx += cw;
                }
                ry += rh;
            }
        }
        ObjectKind::WordArt(wa) => {
            if let Some(path) = rect_to_skia_path(obj.bounds, scale) {
                if let Some(col) = first_fill_color(&wa.fill, &doc.color_scheme) {
                    let mut paint = Paint::default();
                    paint.set_color(col);
                    pixmap.fill_path(&path, &paint, FillRule::Winding, transform, None);
                }
            }
        }
        ObjectKind::Group { children } => {
            for ch in children {
                if ch.visible {
                    draw_object_skia(doc, ch, scale, pixmap);
                }
            }
        }
    }
}

fn blit_rgba(src: &ImageBuffer<Rgba<u8>, Vec<u8>>, dx: i32, dy: i32, dst: &mut Pixmap) {
    let dw = dst.width() as i32;
    let dh = dst.height() as i32;
    let data = dst.data_mut();
    for (sy, row) in src.rows().enumerate() {
        let ty = dy + sy as i32;
        if ty < 0 || ty >= dh { continue; }
        for (sx, px) in row.enumerate() {
            let tx = dx + sx as i32;
            if tx < 0 || tx >= dw { continue; }
            let idx = ((ty * dw + tx) * 4) as usize;
            let a = px[3] as f32 / 255.0;
            data[idx] = (px[0] as f32 * a) as u8;
            data[idx + 1] = (px[1] as f32 * a) as u8;
            data[idx + 2] = (px[2] as f32 * a) as u8;
            data[idx + 3] = px[3];
        }
    }
}

fn rect_to_skia_path(r: mypub_model::Rect, scale: f32) -> Option<tiny_skia::Path> {
    let sr = tiny_skia::Rect::from_xywh(
        r.x.0 as f32 * scale,
        r.y.0 as f32 * scale,
        (r.width.0 as f32 * scale).max(1.0),
        (r.height.0 as f32 * scale).max(1.0),
    )?;
    Some(PathBuilder::from_rect(sr))
}

fn cmds_to_skia_path(cmds: &[PathCmd], scale: f32) -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    for cmd in cmds {
        match *cmd {
            PathCmd::MoveTo(x, y) => pb.move_to(x as f32 * scale, y as f32 * scale),
            PathCmd::LineTo(x, y) => pb.line_to(x as f32 * scale, y as f32 * scale),
            PathCmd::QuadTo(cx, cy, x, y) => pb.quad_to(cx as f32 * scale, cy as f32 * scale, x as f32 * scale, y as f32 * scale),
            PathCmd::CubicTo(c1x, c1y, c2x, c2y, x, y) => {
                pb.cubic_to(c1x as f32 * scale, c1y as f32 * scale, c2x as f32 * scale, c2y as f32 * scale, x as f32 * scale, y as f32 * scale);
            }
            PathCmd::Close => pb.close(),
        }
    }
    pb.finish()
}

fn first_fill_color(fill: &FillStyle, scheme: &ColorScheme) -> Option<SkColor> {
    let color: &Color = match fill {
        FillStyle::None | FillStyle::Picture { .. } => return None,
        FillStyle::Solid(c) => c,
        FillStyle::LinearGradient { stops, .. } | FillStyle::RadialGradient { stops } => {
            &stops.first()?.color
        }
        FillStyle::Pattern { foreground, .. } => foreground,
    };
    if color.is_none() {
        return None;
    }
    let (r, g, b, a) = color.resolve_rgba(scheme);
    Some(SkColor::from_rgba8(r, g, b, a))
}

#[allow(dead_code)]
fn _keep(_: ImageFormat) {}
