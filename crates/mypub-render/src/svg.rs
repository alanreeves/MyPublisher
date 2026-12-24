use base64::Engine;
use mypub_layout::{shape_to_path, PathCmd};
use mypub_model::{
    Color, ColorScheme, DashStyle, DiagonalKind, Emu, FillStyle, ObjectKind, Page, PageObject,
    Publication, Rect, StrokeStyle, TextAlign, VerticalAlign, WordArtWarp,
};
use mypub_text::{collect_page_obstacles, layout_story, StoryLayout};
use std::collections::BTreeMap;
use std::fmt::Write;

/// Renders a single publication page to a standalone, crisp SVG document string.
pub fn render_page_to_svg(doc: &Publication, page_index: usize, include_guides: bool) -> String {
    let Some(page) = doc.pages.get(page_index) else {
        return "<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>".into();
    };
    let w_pt = doc.page_setup.width.to_pt();
    let h_pt = doc.page_setup.height.to_pt();
    let mut defs = String::new();
    let mut body = String::new();
    let mut def_counter = 0usize;

    // Pre-compute story layouts for this page
    let obstacles = vec![(page_index, collect_page_obstacles(page))];
    let mut story_layouts: BTreeMap<u64, StoryLayout> = BTreeMap::new();
    for (&sid, story) in &doc.stories {
        if story.linked_frames.iter().any(|fid| page.objects.iter().any(|o| o.id == *fid)) {
            story_layouts.insert(sid, layout_story(doc, story.id, &obstacles));
        }
    }

    // Background fill
    let bg_fill = page
        .background
        .as_ref()
        .map(|b| &b.fill)
        .or_else(|| doc.master_for_page(page).map(|m| &m.background.fill));
    if let Some(fill) = bg_fill {
        let f_attr = svg_fill_attr(fill, &doc.color_scheme, &mut defs, &mut def_counter);
        let _ = writeln!(body, r#"  <rect x="0" y="0" width="{w_pt:.2}" height="{h_pt:.2}" fill="{f_attr}" />"#);
    } else {
        let _ = writeln!(body, r##"  <rect x="0" y="0" width="{w_pt:.2}" height="{h_pt:.2}" fill="#ffffff" />"##);
    }

    // Master page objects + header/footer
    if let Some(master) = doc.master_for_page(page) {
        for obj in &master.objects {
            if obj.visible {
                render_object_svg(doc, obj, &story_layouts, &mut defs, &mut body, &mut def_counter);
            }
        }
        if master.show_header_footer {
            let page_num_str = format!("{}", page_index + 1);
            let total_str = format!("{}", doc.pages.len());
            let hdr = master.header_text.replace('#', &page_num_str).replace("{total}", &total_str);
            let ftr = master.footer_text.replace('#', &page_num_str).replace("{total}", &total_str);
            let ml = doc.page_setup.margins.left.to_pt();
            let mr = doc.page_setup.margins.right.to_pt();
            if !hdr.is_empty() {
                let _ = writeln!(
                    body,
                    r##"  <text x="{:.2}" y="{:.2}" font-family="Calibri, Arial, sans-serif" font-size="9" fill="#605e5c">{}</text>"##,
                    ml,
                    (doc.page_setup.margins.top.to_pt() * 0.65).max(12.0),
                    xml_escape(&hdr)
                );
            }
            if !ftr.is_empty() {
                let _ = writeln!(
                    body,
                    r##"  <text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Calibri, Arial, sans-serif" font-size="9" fill="#605e5c">{}</text>"##,
                    (w_pt - ml - mr) * 0.5 + ml,
                    h_pt - (doc.page_setup.margins.bottom.to_pt() * 0.45).max(10.0),
                    xml_escape(&ftr)
                );
            }
        }
    }

    // Page objects
    for obj in &page.objects {
        if obj.visible {
            render_object_svg(doc, obj, &story_layouts, &mut defs, &mut body, &mut def_counter);
        }
    }

    if include_guides && doc.view.show_guides {
        let cr = doc.page_setup.content_rect();
        let _ = writeln!(
            body,
            r##"  <rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" fill="none" stroke="#3b82f6" stroke-width="0.6" stroke-dasharray="4 3" opacity="0.65" />"##,
            cr.x.to_pt(), cr.y.to_pt(), cr.width.to_pt(), cr.height.to_pt()
        );
    }

    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w_pt:.2} {h_pt:.2}" width="{w_pt:.2}pt" height="{h_pt:.2}pt">
<defs>
{defs}</defs>
{body}</svg>"#
    )
}

fn render_object_svg(
    doc: &Publication,
    obj: &PageObject,
    story_layouts: &BTreeMap<u64, StoryLayout>,
    defs: &mut String,
    body: &mut String,
    def_counter: &mut usize,
) {
    let cx = obj.bounds.center_x().to_pt();
    let cy = obj.bounds.center_y().to_pt();
    let mut transforms = Vec::new();
    if obj.rotation_deg.abs() > 1e-3 {
        transforms.push(format!("rotate({:.2} {cx:.2} {cy:.2})", obj.rotation_deg));
    }
    if obj.flip_h || obj.flip_v {
        let sx = if obj.flip_h { -1.0 } else { 1.0 };
        let sy = if obj.flip_v { -1.0 } else { 1.0 };
        transforms.push(format!("translate({cx:.2} {cy:.2}) scale({sx} {sy}) translate({:.2} {:.2})", -cx, -cy));
    }
    let open_g = if !transforms.is_empty() || (obj.opacity - 1.0).abs() > 1e-3 {
        format!(r#"  <g transform="{}" opacity="{:.3}">"#, transforms.join(" "), obj.opacity)
    } else {
        String::new()
    };
    if !open_g.is_empty() {
        let _ = writeln!(body, "{open_g}");
    }

    match &obj.kind {
        ObjectKind::Shape(sd) => {
            let cmds = shape_to_path(&sd.shape_kind, obj.bounds, &sd.adjustments);
            let d = path_cmds_to_svg_d(&cmds);
            let fill = svg_fill_attr(&sd.fill, &doc.color_scheme, defs, def_counter);
            let stroke = svg_stroke_attrs(&sd.stroke, &doc.color_scheme);
            let _ = writeln!(body, r#"  <path d="{d}" fill="{fill}" {stroke} />"#);
            if let Some(lbl) = &sd.label {
                let _ = writeln!(
                    body,
                    r##"  <text x="{cx:.2}" y="{:.2}" text-anchor="middle" font-family="Calibri, Arial, sans-serif" font-size="11" fill="#ffffff">{}</text>"##,
                    cy + 4.0,
                    xml_escape(lbl)
                );
            }
        }
        ObjectKind::TextBox(tb) => {
            let x = obj.bounds.x.to_pt();
            let y = obj.bounds.y.to_pt();
            let w = obj.bounds.width.to_pt();
            let h = obj.bounds.height.to_pt();
            if !matches!(tb.fill, FillStyle::None) || !tb.stroke.color.is_none() {
                let fill = svg_fill_attr(&tb.fill, &doc.color_scheme, defs, def_counter);
                let stroke = svg_stroke_attrs(&tb.stroke, &doc.color_scheme);
                let _ = writeln!(body, r#"  <rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" fill="{fill}" {stroke} />"#);
            }
            if let Some(sl) = story_layouts.get(&tb.story_id.0) {
                if let Some(fl) = sl.frames.iter().find(|f| f.frame_id == obj.id) {
                    for dc in &fl.drop_caps {
                        let col = dc.color.to_css(&doc.color_scheme);
                        let _ = writeln!(
                            body,
                            r#"  <text x="{:.2}" y="{:.2}" font-family="{}" font-size="{:.1}" font-weight="700" fill="{col}">{}</text>"#,
                            dc.x.to_pt(),
                            (dc.y + dc.height).to_pt() - 2.0,
                            xml_escape(&dc.font_family),
                            dc.font_size_pt,
                            xml_escape(&dc.text)
                        );
                    }
                    for line in &fl.lines {
                        let by = line.baseline_y.to_pt();
                        for sp in &line.spans {
                            if sp.text.trim().is_empty() {
                                continue;
                            }
                            let col = sp.color.to_css(&doc.color_scheme);
                            let weight = if sp.bold { "700" } else { "400" };
                            let style = if sp.italic { "italic" } else { "normal" };
                            let deco = match (sp.underline, sp.strikethrough) {
                                (true, true) => r#" text-decoration="underline line-through""#,
                                (true, false) => r#" text-decoration="underline""#,
                                (false, true) => r#" text-decoration="line-through""#,
                                _ => "",
                            };
                            let _ = writeln!(
                                body,
                                r#"  <text x="{:.2}" y="{by:.2}" font-family="{}" font-size="{:.2}" font-weight="{weight}" font-style="{style}" fill="{col}"{deco}>{}</text>"#,
                                sp.x.to_pt(),
                                xml_escape(&sp.font_family),
                                sp.font_size_pt,
                                xml_escape(&sp.text)
                            );
                        }
                    }
                }
            }
        }
        ObjectKind::Picture(pic) => {
            let x = obj.bounds.x.to_pt();
            let y = obj.bounds.y.to_pt();
            let w = obj.bounds.width.to_pt();
            let h = obj.bounds.height.to_pt();
            if let Some(aid) = pic.asset_id {
                if let Some(asset) = doc.get_asset(aid) {
                    let b64 = base64::engine::general_purpose::STANDARD.encode(&asset.bytes);
                    let data_uri = format!("data:{};base64,{}", asset.mime, b64);
                    let _ = writeln!(
                        body,
                        r#"  <image x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" preserveAspectRatio="none" href="{data_uri}" />"#
                    );
                }
            } else {
                let _ = writeln!(
                    body,
                    r##"  <rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" fill="#e1dfdd" stroke="#8a8886" stroke-width="1" stroke-dasharray="4 3" />"##
                );
                let _ = writeln!(
                    body,
                    r##"  <text x="{cx:.2}" y="{:.2}" text-anchor="middle" font-family="Calibri, Arial, sans-serif" font-size="11" fill="#605e5c">Picture Placeholder</text>"##,
                    cy + 4.0
                );
            }
            if !pic.border.color.is_none() {
                let stroke = svg_stroke_attrs(&pic.border, &doc.color_scheme);
                let _ = writeln!(body, r#"  <rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" fill="none" {stroke} />"#);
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
                        let fill = svg_fill_attr(&cell.fill, &doc.color_scheme, defs, def_counter);
                        let stroke = svg_stroke_attrs(&cell.border_top, &doc.color_scheme);
                        let _ = writeln!(
                            body,
                            r#"  <rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" fill="{fill}" {stroke} />"#,
                            rx.to_pt(), ry.to_pt(), span_w.to_pt(), span_h.to_pt()
                        );
                        if cell.diagonal != DiagonalKind::None {
                            let x0 = rx.to_pt();
                            let y0 = ry.to_pt();
                            let x1 = (rx + span_w).to_pt();
                            let y1 = (ry + span_h).to_pt();
                            if matches!(cell.diagonal, DiagonalKind::Down | DiagonalKind::Cross) {
                                let _ = writeln!(body, r##"  <line x1="{x0:.2}" y1="{y0:.2}" x2="{x1:.2}" y2="{y1:.2}" stroke="#888" stroke-width="0.7" />"##);
                            }
                            if matches!(cell.diagonal, DiagonalKind::Up | DiagonalKind::Cross) {
                                let _ = writeln!(body, r##"  <line x1="{x0:.2}" y1="{y1:.2}" x2="{x1:.2}" y2="{y0:.2}" stroke="#888" stroke-width="0.7" />"##);
                            }
                        }
                        if !cell.text.is_empty() {
                            let anchor = match cell.align {
                                TextAlign::Left | TextAlign::Justify => "start",
                                TextAlign::Center => "middle",
                                TextAlign::Right => "end",
                            };
                            let tx = match cell.align {
                                TextAlign::Left | TextAlign::Justify => rx.to_pt() + 4.0,
                                TextAlign::Center => rx.to_pt() + span_w.to_pt() * 0.5,
                                TextAlign::Right => (rx + span_w).to_pt() - 4.0,
                            };
                            let ty = match cell.v_align {
                                VerticalAlign::Top => ry.to_pt() + cell.font_size_pt as f64 + 2.0,
                                VerticalAlign::Middle => ry.to_pt() + span_h.to_pt() * 0.5 + cell.font_size_pt as f64 * 0.35,
                                VerticalAlign::Bottom => (ry + span_h).to_pt() - 4.0,
                            };
                            let col = cell.text_color.to_css(&doc.color_scheme);
                            let weight = if cell.bold { "700" } else { "400" };
                            let _ = writeln!(
                                body,
                                r#"  <text x="{tx:.2}" y="{ty:.2}" text-anchor="{anchor}" font-family="Calibri, Arial, sans-serif" font-size="{:.1}" font-weight="{weight}" fill="{col}">{}</text>"#,
                                cell.font_size_pt,
                                xml_escape(&cell.text)
                            );
                        }
                    }
                    rx += cw;
                }
                ry += rh;
            }
        }
        ObjectKind::WordArt(wa) => {
            let fill = svg_fill_attr(&wa.fill, &doc.color_scheme, defs, def_counter);
            let stroke = svg_stroke_attrs(&wa.stroke, &doc.color_scheme);
            let x = obj.bounds.x.to_pt();
            let y = obj.bounds.y.to_pt();
            let w = obj.bounds.width.to_pt();
            let h = obj.bounds.height.to_pt();
            let warp_transform = match wa.warp {
                WordArtWarp::SlantUp => format!(r#" transform="skewY(-8)""#),
                _ => String::new(),
            };
            let _ = writeln!(
                body,
                r#"  <text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="{}" font-size="{:.1}" font-weight="700" fill="{fill}" {stroke}{warp_transform}>{}</text>"#,
                x + w * 0.5,
                y + h * 0.72,
                xml_escape(&wa.font_family),
                wa.font_size_pt,
                xml_escape(&wa.text)
            );
        }
        ObjectKind::Group { children } => {
            for child in children {
                if child.visible {
                    render_object_svg(doc, child, story_layouts, defs, body, def_counter);
                }
            }
        }
    }

    if !open_g.is_empty() {
        let _ = writeln!(body, "  </g>");
    }
}

fn path_cmds_to_svg_d(cmds: &[PathCmd]) -> String {
    let mut d = String::new();
    let k = 1.0 / 12_700.0; // EMU -> pt
    for cmd in cmds {
        match *cmd {
            PathCmd::MoveTo(x, y) => { let _ = write!(d, "M{:.2} {:.2} ", x * k, y * k); }
            PathCmd::LineTo(x, y) => { let _ = write!(d, "L{:.2} {:.2} ", x * k, y * k); }
            PathCmd::QuadTo(cx, cy, x, y) => { let _ = write!(d, "Q{:.2} {:.2} {:.2} {:.2} ", cx * k, cy * k, x * k, y * k); }
            PathCmd::CubicTo(c1x, c1y, c2x, c2y, x, y) => {
                let _ = write!(d, "C{:.2} {:.2} {:.2} {:.2} {:.2} {:.2} ", c1x * k, c1y * k, c2x * k, c2y * k, x * k, y * k);
            }
            PathCmd::Close => { d.push_str("Z "); }
        }
    }
    d
}

fn svg_fill_attr(fill: &FillStyle, scheme: &ColorScheme, defs: &mut String, counter: &mut usize) -> String {
    match fill {
        FillStyle::None => "none".into(),
        FillStyle::Solid(c) => if c.is_none() { "none".into() } else { c.to_css(scheme) },
        FillStyle::LinearGradient { angle_deg, stops } => {
            *counter += 1;
            let id = format!("lg{}", *counter);
            let rad = (*angle_deg as f64).to_radians();
            let x2 = 50.0 + 50.0 * rad.cos();
            let y2 = 50.0 + 50.0 * rad.sin();
            let x1 = 100.0 - x2;
            let y1 = 100.0 - y2;
            let _ = writeln!(defs, r#"  <linearGradient id="{id}" x1="{x1:.1}%" y1="{y1:.1}%" x2="{x2:.1}%" y2="{y2:.1}%">"#);
            for st in stops {
                let _ = writeln!(defs, r#"    <stop offset="{:.1}%" stop-color="{}" />"#, st.offset * 100.0, st.color.to_css(scheme));
            }
            let _ = writeln!(defs, "  </linearGradient>");
            format!("url(#{id})")
        }
        FillStyle::RadialGradient { stops } => {
            *counter += 1;
            let id = format!("rg{}", *counter);
            let _ = writeln!(defs, r#"  <radialGradient id="{id}">"#);
            for st in stops {
                let _ = writeln!(defs, r#"    <stop offset="{:.1}%" stop-color="{}" />"#, st.offset * 100.0, st.color.to_css(scheme));
            }
            let _ = writeln!(defs, "  </radialGradient>");
            format!("url(#{id})")
        }
        FillStyle::Pattern { foreground, .. } => foreground.to_css(scheme),
        FillStyle::Picture { .. } => "#d0d0d0".into(),
    }
}

fn svg_stroke_attrs(stroke: &StrokeStyle, scheme: &ColorScheme) -> String {
    if stroke.color.is_none() || stroke.width_pt <= 0.0 {
        return r#"stroke="none""#.into();
    }
    let dash = match stroke.dash {
        DashStyle::Solid => "",
        DashStyle::Dash => r#" stroke-dasharray="6 4""#,
        DashStyle::Dot => r#" stroke-dasharray="2 3""#,
        DashStyle::DashDot => r#" stroke-dasharray="6 3 2 3""#,
        DashStyle::LongDash => r#" stroke-dasharray="12 4""#,
    };
    format!(r#"stroke="{}" stroke-width="{:.2}"{dash}"#, stroke.color.to_css(scheme), stroke.width_pt)
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn page_thumbnail_svg_data_uri(doc: &Publication, page_index: usize) -> String {
    let svg = render_page_to_svg(doc, page_index, false);
    let b64 = base64::engine::general_purpose::STANDARD.encode(svg.as_bytes());
    format!("data:image/svg+xml;base64,{b64}")
}

#[allow(dead_code)]
fn _keep_imports(_: (&Color, &Page, &Rect)) {}
