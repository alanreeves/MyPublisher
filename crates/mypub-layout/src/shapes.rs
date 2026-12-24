use mypub_model::{Rect, ShapeKind};
use std::f64::consts::PI;

/// Simple backend-agnostic 2D vector path command in floating-point coordinates (EMU or px).
#[derive(Debug, Clone, PartialEq)]
pub enum PathCmd {
    MoveTo(f64, f64),
    LineTo(f64, f64),
    QuadTo(f64, f64, f64, f64),
    CubicTo(f64, f64, f64, f64, f64, f64),
    Close,
}

/// Generates parametric vector path commands for any `ShapeKind` inside `rect` (in EMU as f64).
pub fn shape_to_path(kind: &ShapeKind, rect: Rect, adjustments: &[f64]) -> Vec<PathCmd> {
    let x = rect.x.0 as f64;
    let y = rect.y.0 as f64;
    let w = rect.width.0 as f64;
    let h = rect.height.0 as f64;
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let adj0 = adjustments.first().copied().unwrap_or(0.2).clamp(0.02, 0.48);

    match kind {
        ShapeKind::Rectangle | ShapeKind::FlowProcess => {
            poly(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], true)
        }
        ShapeKind::RoundedRect | ShapeKind::FlowTerminator => {
            let r = if matches!(kind, ShapeKind::FlowTerminator) {
                w.min(h) * 0.48
            } else {
                w.min(h) * adj0
            };
            rounded_rect(x, y, w, h, r)
        }
        ShapeKind::SnipSingleCorner => {
            let d = w.min(h) * adj0;
            poly(&[(x, y), (x + w - d, y), (x + w, y + d), (x + w, y + h), (x, y + h)], true)
        }
        ShapeKind::Oval => ellipse_path(cx, cy, w * 0.5, h * 0.5),
        ShapeKind::Triangle => poly(&[(cx, y), (x + w, y + h), (x, y + h)], true),
        ShapeKind::RightTriangle => poly(&[(x, y), (x + w, y + h), (x, y + h)], true),
        ShapeKind::Diamond | ShapeKind::FlowDecision => {
            poly(&[(cx, y), (x + w, cy), (cx, y + h), (x, cy)], true)
        }
        ShapeKind::Parallelogram | ShapeKind::FlowData => {
            let dx = w * adj0;
            poly(&[(x + dx, y), (x + w, y), (x + w - dx, y + h), (x, y + h)], true)
        }
        ShapeKind::Trapezoid => {
            let dx = w * adj0;
            poly(&[(x + dx, y), (x + w - dx, y), (x + w, y + h), (x, y + h)], true)
        }
        ShapeKind::Pentagon => regular_polygon(cx, cy, w * 0.5, h * 0.5, 5, -PI / 2.0),
        ShapeKind::Hexagon => regular_polygon(cx, cy, w * 0.5, h * 0.5, 6, 0.0),
        ShapeKind::Heptagon => regular_polygon(cx, cy, w * 0.5, h * 0.5, 7, -PI / 2.0),
        ShapeKind::Octagon => regular_polygon(cx, cy, w * 0.5, h * 0.5, 8, PI / 8.0),
        ShapeKind::Cross => {
            let t = w.min(h) * adj0;
            let lx = cx - t * 0.5;
            let rx = cx + t * 0.5;
            let ty = cy - t * 0.5;
            let by = cy + t * 0.5;
            poly(&[
                (lx, y), (rx, y), (rx, ty), (x + w, ty), (x + w, by), (rx, by),
                (rx, y + h), (lx, y + h), (lx, by), (x, by), (x, ty), (lx, ty),
            ], true)
        }
        ShapeKind::Frame | ShapeKind::BevelBox => {
            let mut p = poly(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], true);
            let t = w.min(h) * adj0;
            p.extend(poly(&[(x + t, y + t), (x + t, y + h - t), (x + w - t, y + h - t), (x + w - t, y + t)], true));
            p
        }
        ShapeKind::Donut => {
            let mut p = ellipse_path(cx, cy, w * 0.5, h * 0.5);
            let inner = (0.5 - adj0).max(0.15);
            p.extend(ellipse_path(cx, cy, w * inner, h * inner));
            p
        }
        ShapeKind::Arc => {
            let mut cmds = Vec::new();
            let steps = 24;
            for i in 0..=steps {
                let a = -PI + (PI * i as f64 / steps as f64);
                let px = cx + (w * 0.5) * a.cos();
                let py = cy + (h * 0.5) * a.sin();
                if i == 0 { cmds.push(PathCmd::MoveTo(px, py)); } else { cmds.push(PathCmd::LineTo(px, py)); }
            }
            cmds
        }
        ShapeKind::Heart => {
            vec![
                PathCmd::MoveTo(cx, y + h * 0.28),
                PathCmd::CubicTo(cx, y, x, y, x, y + h * 0.32),
                PathCmd::CubicTo(x, y + h * 0.62, cx, y + h * 0.80, cx, y + h),
                PathCmd::CubicTo(cx, y + h * 0.80, x + w, y + h * 0.62, x + w, y + h * 0.32),
                PathCmd::CubicTo(x + w, y, cx, y, cx, y + h * 0.28),
                PathCmd::Close,
            ]
        }
        ShapeKind::LightningBolt => poly(&[
            (x + w * 0.42, y), (x + w * 0.78, y), (x + w * 0.55, y + h * 0.40),
            (x + w * 0.82, y + h * 0.40), (x + w * 0.22, y + h), (x + w * 0.42, y + h * 0.54),
            (x + w * 0.18, y + h * 0.54),
        ], true),
        ShapeKind::Sun => star_polygon(cx, cy, w * 0.5, h * 0.5, 12, 0.68),
        ShapeKind::Moon => {
            vec![
                PathCmd::MoveTo(x + w * 0.72, y + h * 0.08),
                PathCmd::CubicTo(x + w * 0.05, y + h * 0.05, x + w * 0.05, y + h * 0.95, x + w * 0.72, y + h * 0.92),
                PathCmd::CubicTo(x + w * 0.38, y + h * 0.78, x + w * 0.38, y + h * 0.22, x + w * 0.72, y + h * 0.08),
                PathCmd::Close,
            ]
        }
        ShapeKind::Cloud | ShapeKind::CalloutCloud => {
            vec![
                PathCmd::MoveTo(x + w * 0.25, y + h * 0.78),
                PathCmd::CubicTo(x + w * 0.04, y + h * 0.78, x + w * 0.02, y + h * 0.45, x + w * 0.20, y + h * 0.42),
                PathCmd::CubicTo(x + w * 0.18, y + h * 0.15, x + w * 0.50, y + h * 0.08, x + w * 0.58, y + h * 0.26),
                PathCmd::CubicTo(x + w * 0.74, y + h * 0.14, x + w * 0.96, y + h * 0.30, x + w * 0.88, y + h * 0.52),
                PathCmd::CubicTo(x + w * 0.98, y + h * 0.68, x + w * 0.84, y + h * 0.82, x + w * 0.68, y + h * 0.78),
                PathCmd::Close,
            ]
        }
        ShapeKind::Cube => {
            let d = w.min(h) * 0.22;
            poly(&[(x, y + d), (x + d, y), (x + w, y), (x + w, y + h - d), (x + w - d, y + h), (x, y + h)], true)
        }
        ShapeKind::Cylinder => rounded_rect(x, y, w, h, h * 0.16),
        ShapeKind::RightArrow => {
            let head_w = w * adj0.clamp(0.15, 0.7);
            let stem_h = h * adjustments.get(1).copied().unwrap_or(0.25).clamp(0.1, 0.45);
            poly(&[
                (x, y + stem_h), (x + w - head_w, y + stem_h), (x + w - head_w, y),
                (x + w, cy), (x + w - head_w, y + h), (x + w - head_w, y + h - stem_h), (x, y + h - stem_h),
            ], true)
        }
        ShapeKind::LeftArrow => {
            let head_w = w * adj0.clamp(0.15, 0.7);
            let stem_h = h * adjustments.get(1).copied().unwrap_or(0.25).clamp(0.1, 0.45);
            poly(&[
                (x, cy), (x + head_w, y), (x + head_w, y + stem_h), (x + w, y + stem_h),
                (x + w, y + h - stem_h), (x + head_w, y + h - stem_h), (x + head_w, y + h),
            ], true)
        }
        ShapeKind::UpArrow => {
            let head_h = h * adj0.clamp(0.15, 0.7);
            let stem_w = w * 0.25;
            poly(&[
                (cx, y), (x + w, y + head_h), (x + w - stem_w, y + head_h),
                (x + w - stem_w, y + h), (x + stem_w, y + h), (x + stem_w, y + head_h), (x, y + head_h),
            ], true)
        }
        ShapeKind::DownArrow => {
            let head_h = h * adj0.clamp(0.15, 0.7);
            let stem_w = w * 0.25;
            poly(&[
                (x + stem_w, y), (x + w - stem_w, y), (x + w - stem_w, y + h - head_h),
                (x + w, y + h - head_h), (cx, y + h), (x, y + h - head_h), (x + stem_w, y + h - head_h),
            ], true)
        }
        ShapeKind::LeftRightArrow => {
            let hw = w * 0.25;
            let sh = h * 0.25;
            poly(&[
                (x, cy), (x + hw, y), (x + hw, y + sh), (x + w - hw, y + sh),
                (x + w - hw, y), (x + w, cy), (x + w - hw, y + h), (x + w - hw, y + h - sh),
                (x + hw, y + h - sh), (x + hw, y + h),
            ], true)
        }
        ShapeKind::UpDownArrow => {
            let hh = h * 0.25;
            let sw = w * 0.25;
            poly(&[
                (cx, y), (x + w, y + hh), (x + w - sw, y + hh), (x + w - sw, y + h - hh),
                (x + w, y + h - hh), (cx, y + h), (x, y + h - hh), (x + sw, y + h - hh),
                (x + sw, y + hh), (x, y + hh),
            ], true)
        }
        ShapeKind::Chevron => {
            let d = w * adj0;
            poly(&[(x, y), (x + w - d, y), (x + w, cy), (x + w - d, y + h), (x, y + h), (x + d, cy)], true)
        }
        ShapeKind::PentagonArrow => {
            let d = w * adj0;
            poly(&[(x, y), (x + w - d, y), (x + w, cy), (x + w - d, y + h), (x, y + h)], true)
        }
        ShapeKind::NotchedRightArrow => {
            let d = w * adj0;
            let sh = h * 0.22;
            poly(&[
                (x, y + sh), (x + w - d, y + sh), (x + w - d, y), (x + w, cy),
                (x + w - d, y + h), (x + w - d, y + h - sh), (x, y + h - sh), (x + d * 0.6, cy),
            ], true)
        }
        ShapeKind::Star4 => star_polygon(cx, cy, w * 0.5, h * 0.5, 4, adj0),
        ShapeKind::Star5 => star_polygon(cx, cy, w * 0.5, h * 0.5, 5, adj0),
        ShapeKind::Star6 => star_polygon(cx, cy, w * 0.5, h * 0.5, 6, adj0),
        ShapeKind::Star8 => star_polygon(cx, cy, w * 0.5, h * 0.5, 8, adj0),
        ShapeKind::Star12 => star_polygon(cx, cy, w * 0.5, h * 0.5, 12, adj0),
        ShapeKind::Star16 => star_polygon(cx, cy, w * 0.5, h * 0.5, 16, adj0),
        ShapeKind::Star24 => star_polygon(cx, cy, w * 0.5, h * 0.5, 24, adj0),
        ShapeKind::Explosion1 => star_polygon(cx, cy, w * 0.5, h * 0.5, 14, 0.56),
        ShapeKind::RibbonUp => poly(&[
            (x, y + h * 0.2), (x + w * 0.14, y + h * 0.2), (x + w * 0.14, y),
            (x + w * 0.86, y), (x + w * 0.86, y + h * 0.2), (x + w, y + h * 0.2),
            (x + w * 0.92, y + h * 0.6), (x + w, y + h), (x + w * 0.80, y + h),
            (x + w * 0.80, y + h * 0.82), (x + w * 0.20, y + h * 0.82), (x + w * 0.20, y + h),
            (x, y + h), (x + w * 0.08, y + h * 0.6),
        ], true),
        ShapeKind::RibbonDown => poly(&[
            (x, y), (x + w * 0.2, y), (x + w * 0.2, y + h * 0.18), (x + w * 0.8, y + h * 0.18),
            (x + w * 0.8, y), (x + w, y), (x + w * 0.92, y + h * 0.4), (x + w, y + h * 0.8),
            (x + w * 0.86, y + h * 0.8), (x + w * 0.86, y + h), (x + w * 0.14, y + h),
            (x + w * 0.14, y + h * 0.8), (x, y + h * 0.8), (x + w * 0.08, y + h * 0.4),
        ], true),
        ShapeKind::Wave | ShapeKind::DoubleWave | ShapeKind::FlowDocument => {
            vec![
                PathCmd::MoveTo(x, y + h * 0.15),
                PathCmd::CubicTo(x + w * 0.33, y - h * 0.1, x + w * 0.66, y + h * 0.35, x + w, y + h * 0.15),
                PathCmd::LineTo(x + w, y + h * 0.85),
                PathCmd::CubicTo(x + w * 0.66, y + h * 1.08, x + w * 0.33, y + h * 0.65, x, y + h * 0.85),
                PathCmd::Close,
            ]
        }
        ShapeKind::CalloutRect | ShapeKind::CalloutRounded | ShapeKind::CalloutOval => {
            let bh = h * 0.78;
            let tx = x + w * adj0.clamp(0.1, 0.9);
            poly(&[
                (x, y), (x + w, y), (x + w, y + bh), (x + w * 0.42, y + bh),
                (tx, y + h), (x + w * 0.25, y + bh), (x, y + bh),
            ], true)
        }
        ShapeKind::Line | ShapeKind::LineArrow => {
            vec![PathCmd::MoveTo(x, y), PathCmd::LineTo(x + w, y + h)]
        }
        ShapeKind::ElbowConnector => {
            vec![
                PathCmd::MoveTo(x, y),
                PathCmd::LineTo(cx, y),
                PathCmd::LineTo(cx, y + h),
                PathCmd::LineTo(x + w, y + h),
            ]
        }
        ShapeKind::CurvedConnector => {
            vec![
                PathCmd::MoveTo(x, y),
                PathCmd::CubicTo(cx, y, cx, y + h, x + w, y + h),
            ]
        }
        ShapeKind::Freeform { points, closed } => {
            let abs: Vec<(f64, f64)> = points.iter().map(|&(nx, ny)| (x + nx * w, y + ny * h)).collect();
            poly(&abs, *closed)
        }
    }
}

fn poly(pts: &[(f64, f64)], closed: bool) -> Vec<PathCmd> {
    let mut cmds = Vec::with_capacity(pts.len() + 1);
    for (i, &(px, py)) in pts.iter().enumerate() {
        if i == 0 {
            cmds.push(PathCmd::MoveTo(px, py));
        } else {
            cmds.push(PathCmd::LineTo(px, py));
        }
    }
    if closed && !pts.is_empty() {
        cmds.push(PathCmd::Close);
    }
    cmds
}

fn rounded_rect(x: f64, y: f64, w: f64, h: f64, r: f64) -> Vec<PathCmd> {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    let k = r * 0.55228475;
    vec![
        PathCmd::MoveTo(x + r, y),
        PathCmd::LineTo(x + w - r, y),
        PathCmd::CubicTo(x + w - r + k, y, x + w, y + r - k, x + w, y + r),
        PathCmd::LineTo(x + w, y + h - r),
        PathCmd::CubicTo(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h),
        PathCmd::LineTo(x + r, y + h),
        PathCmd::CubicTo(x + r - k, y + h, x, y + h - r + k, x, y + h - r),
        PathCmd::LineTo(x, y + r),
        PathCmd::CubicTo(x, y + r - k, x + r - k, y, x + r, y),
        PathCmd::Close,
    ]
}

fn ellipse_path(cx: f64, cy: f64, rx: f64, ry: f64) -> Vec<PathCmd> {
    let kx = rx * 0.55228475;
    let ky = ry * 0.55228475;
    vec![
        PathCmd::MoveTo(cx, cy - ry),
        PathCmd::CubicTo(cx + kx, cy - ry, cx + rx, cy - ky, cx + rx, cy),
        PathCmd::CubicTo(cx + rx, cy + ky, cx + kx, cy + ry, cx, cy + ry),
        PathCmd::CubicTo(cx - kx, cy + ry, cx - rx, cy + ky, cx - rx, cy),
        PathCmd::CubicTo(cx - rx, cy - ky, cx - kx, cy - ry, cx, cy - ry),
        PathCmd::Close,
    ]
}

fn regular_polygon(cx: f64, cy: f64, rx: f64, ry: f64, n: usize, start_angle: f64) -> Vec<PathCmd> {
    let pts: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            let a = start_angle + (2.0 * PI * i as f64 / n as f64);
            (cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect();
    poly(&pts, true)
}

fn star_polygon(cx: f64, cy: f64, rx: f64, ry: f64, points: usize, inner_ratio: f64) -> Vec<PathCmd> {
    let total = points * 2;
    let pts: Vec<(f64, f64)> = (0..total)
        .map(|i| {
            let a = -PI / 2.0 + (2.0 * PI * i as f64 / total as f64);
            let r = if i % 2 == 0 { 1.0 } else { inner_ratio };
            (cx + rx * r * a.cos(), cy + ry * r * a.sin())
        })
        .collect();
    poly(&pts, true)
}

/// Returns the yellow diamond adjustment handle position (if applicable) in page EMU.
pub fn adjustment_handle_pos(kind: &ShapeKind, rect: Rect, adjustments: &[f64]) -> Option<(f64, f64)> {
    let adj0 = adjustments.first().copied().unwrap_or(0.2);
    let x = rect.x.0 as f64;
    let y = rect.y.0 as f64;
    let w = rect.width.0 as f64;
    let h = rect.height.0 as f64;
    match kind {
        ShapeKind::RoundedRect => Some((x + w.min(h) * adj0, y)),
        ShapeKind::RightArrow | ShapeKind::Chevron | ShapeKind::PentagonArrow => {
            Some((x + w * (1.0 - adj0), y + h * 0.15))
        }
        ShapeKind::Star4 | ShapeKind::Star5 | ShapeKind::Star6 | ShapeKind::Star8 => {
            Some((x + w * 0.5, y + h * 0.5 * (1.0 - adj0)))
        }
        ShapeKind::CalloutRect | ShapeKind::CalloutRounded | ShapeKind::CalloutOval => {
            Some((x + w * adj0, y + h))
        }
        _ => None,
    }
}
