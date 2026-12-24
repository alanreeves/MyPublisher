use mypub_model::{Emu, ObjectId, Page, Publication, Rect};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmartGuide {
    Vertical(Emu),
    Horizontal(Emu),
}

#[derive(Debug, Clone)]
pub struct SnapResult {
    pub dx: Emu,
    pub dy: Emu,
    pub guides: Vec<SmartGuide>,
}

/// Computes magnetic snapping deltas and visible Smart Alignment Guides for a moving rect.
pub fn snap_rect(
    doc: &Publication,
    page: &Page,
    moving_rect: Rect,
    ignore_ids: &[ObjectId],
    threshold: Emu,
) -> SnapResult {
    let mut snap_xs: Vec<Emu> = Vec::new();
    let mut snap_ys: Vec<Emu> = Vec::new();

    if doc.view.snap_to_guides {
        let ps = &doc.page_setup;
        // Page edges & center
        snap_xs.extend([Emu::ZERO, ps.width / 2, ps.width]);
        snap_ys.extend([Emu::ZERO, ps.height / 2, ps.height]);
        // Margins
        let cr = ps.content_rect();
        snap_xs.extend([cr.left(), cr.center_x(), cr.right()]);
        snap_ys.extend([cr.top(), cr.center_y(), cr.bottom()]);
        // Column & Row grid guides
        let cols = doc.guides.columns.max(1) as i64;
        if cols > 1 {
            let gutter = doc.guides.col_gutter;
            let cw = Emu((cr.width.0 - gutter.0 * (cols - 1)) / cols);
            for c in 0..cols {
                let l = Emu(cr.x.0 + c * (cw.0 + gutter.0));
                snap_xs.push(l);
                snap_xs.push(l + cw);
            }
        }
        let rows = doc.guides.rows.max(1) as i64;
        if rows > 1 {
            let gutter = doc.guides.row_gutter;
            let rh = Emu((cr.height.0 - gutter.0 * (rows - 1)) / rows);
            for r in 0..rows {
                let t = Emu(cr.y.0 + r * (rh.0 + gutter.0));
                snap_ys.push(t);
                snap_ys.push(t + rh);
            }
        }
        // Ruler guides
        snap_xs.extend(doc.guides.v_ruler_guides.iter().copied());
        snap_ys.extend(doc.guides.h_ruler_guides.iter().copied());
    }

    if doc.view.snap_to_objects {
        for obj in &page.objects {
            if !obj.visible || ignore_ids.contains(&obj.id) {
                continue;
            }
            snap_xs.extend([obj.bounds.left(), obj.bounds.center_x(), obj.bounds.right()]);
            snap_ys.extend([obj.bounds.top(), obj.bounds.center_y(), obj.bounds.bottom()]);
        }
    }

    let obj_xs = [moving_rect.left(), moving_rect.center_x(), moving_rect.right()];
    let obj_ys = [moving_rect.top(), moving_rect.center_y(), moving_rect.bottom()];

    let mut best_dx = Emu::ZERO;
    let mut min_abs_dx = threshold + Emu(1);
    let mut guide_x = None;

    for &ox in &obj_xs {
        for &tx in &snap_xs {
            let d = tx - ox;
            if d.abs() <= threshold && d.abs() < min_abs_dx {
                min_abs_dx = d.abs();
                best_dx = d;
                guide_x = Some(tx);
            }
        }
    }

    let mut best_dy = Emu::ZERO;
    let mut min_abs_dy = threshold + Emu(1);
    let mut guide_y = None;

    for &oy in &obj_ys {
        for &ty in &snap_ys {
            let d = ty - oy;
            if d.abs() <= threshold && d.abs() < min_abs_dy {
                min_abs_dy = d.abs();
                best_dy = d;
                guide_y = Some(ty);
            }
        }
    }

    let mut guides = Vec::new();
    if let Some(gx) = guide_x {
        guides.push(SmartGuide::Vertical(gx));
    }
    if let Some(gy) = guide_y {
        guides.push(SmartGuide::Horizontal(gy));
    }

    SnapResult {
        dx: best_dx,
        dy: best_dy,
        guides,
    }
}
