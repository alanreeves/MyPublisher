use mypub_model::{Emu, ObjectId, ObjectKind, Page, PageObject, Point, Publication, Rect};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandleKind {
    TopLeft,
    Top,
    TopRight,
    Right,
    BottomRight,
    Bottom,
    BottomLeft,
    Left,
    Rotate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignOp {
    Left,
    CenterH,
    Right,
    Top,
    MiddleV,
    Bottom,
    DistributeH,
    DistributeV,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZOrderOp {
    BringForward,
    BringToFront,
    SendBackward,
    SendToBack,
}

/// Top-most visible object hit-test (respecting object rotation).
pub fn hit_test_point(page: &Page, pt: Point) -> Option<ObjectId> {
    for obj in page.objects.iter().rev() {
        if !obj.visible {
            continue;
        }
        let local = unrotate_point(pt, obj.bounds.center(), obj.rotation_deg);
        let hit_rect = obj.bounds.inflate(Emu::from_pt(4.0), Emu::from_pt(4.0));
        if hit_rect.contains_point(local) {
            return Some(obj.id);
        }
    }
    None
}

pub fn hit_test_marquee(page: &Page, marquee: Rect) -> Vec<ObjectId> {
    let norm = marquee.normalized();
    page.objects
        .iter()
        .filter(|o| o.visible && o.bounds.intersects(&norm))
        .map(|o| o.id)
        .collect()
}

pub fn unrotate_point(pt: Point, center: Point, deg: f64) -> Point {
    if deg.abs() < 1e-4 {
        return pt;
    }
    let rad = -deg.to_radians();
    let dx = (pt.x - center.x).0 as f64;
    let dy = (pt.y - center.y).0 as f64;
    let rx = dx * rad.cos() - dy * rad.sin();
    let ry = dx * rad.sin() + dy * rad.cos();
    Point::new(
        Emu(center.x.0 + rx.round() as i64),
        Emu(center.y.0 + ry.round() as i64),
    )
}

pub fn handle_positions(bounds: Rect, rotate_offset: Emu) -> [(HandleKind, Point); 9] {
    [
        (HandleKind::TopLeft, Point::new(bounds.left(), bounds.top())),
        (HandleKind::Top, Point::new(bounds.center_x(), bounds.top())),
        (HandleKind::TopRight, Point::new(bounds.right(), bounds.top())),
        (HandleKind::Right, Point::new(bounds.right(), bounds.center_y())),
        (HandleKind::BottomRight, Point::new(bounds.right(), bounds.bottom())),
        (HandleKind::Bottom, Point::new(bounds.center_x(), bounds.bottom())),
        (HandleKind::BottomLeft, Point::new(bounds.left(), bounds.bottom())),
        (HandleKind::Left, Point::new(bounds.left(), bounds.center_y())),
        (HandleKind::Rotate, Point::new(bounds.center_x(), bounds.top() - rotate_offset)),
    ]
}

pub fn hit_test_handle(bounds: Rect, pt: Point, tol: Emu, rotate_offset: Emu) -> Option<HandleKind> {
    for (kind, hp) in handle_positions(bounds, rotate_offset) {
        if (pt.x - hp.x).abs() <= tol && (pt.y - hp.y).abs() <= tol {
            return Some(kind);
        }
    }
    None
}

/// Computes resized bounds given handle drag delta, with optional aspect-ratio lock.
pub fn resize_rect(orig: Rect, handle: HandleKind, dx: Emu, dy: Emu, lock_aspect: bool) -> Rect {
    let min_size = Emu::from_inches(0.15);
    let mut l = orig.left();
    let mut t = orig.top();
    let mut r = orig.right();
    let mut b = orig.bottom();

    match handle {
        HandleKind::TopLeft => { l += dx; t += dy; }
        HandleKind::Top => { t += dy; }
        HandleKind::TopRight => { r += dx; t += dy; }
        HandleKind::Right => { r += dx; }
        HandleKind::BottomRight => { r += dx; b += dy; }
        HandleKind::Bottom => { b += dy; }
        HandleKind::BottomLeft => { l += dx; b += dy; }
        HandleKind::Left => { l += dx; }
        HandleKind::Rotate => return orig,
    }

    if r - l < min_size {
        if matches!(handle, HandleKind::Left | HandleKind::TopLeft | HandleKind::BottomLeft) {
            l = r - min_size;
        } else {
            r = l + min_size;
        }
    }
    if b - t < min_size {
        if matches!(handle, HandleKind::Top | HandleKind::TopLeft | HandleKind::TopRight) {
            t = b - min_size;
        } else {
            b = t + min_size;
        }
    }

    let mut out = Rect::new(l, t, r - l, b - t);
    if lock_aspect && orig.width.0 > 0 && orig.height.0 > 0 {
        let ratio = orig.width.0 as f64 / orig.height.0 as f64;
        let new_h = Emu((out.width.0 as f64 / ratio).round() as i64).max(min_size);
        out.height = new_h;
    }
    out
}

pub fn selection_bounds(page: &Page, ids: &[ObjectId]) -> Option<Rect> {
    let mut acc: Option<Rect> = None;
    for obj in &page.objects {
        if ids.contains(&obj.id) {
            acc = Some(match acc {
                Some(r) => r.union(&obj.bounds),
                None => obj.bounds,
            });
        }
    }
    acc
}

pub fn align_objects(doc: &mut Publication, page_idx: usize, ids: &[ObjectId], op: AlignOp, relative_to_margins: bool) {
    let ref_rect = if ids.len() <= 1 || relative_to_margins {
        doc.page_setup.content_rect()
    } else {
        match doc.pages.get(page_idx).and_then(|p| selection_bounds(p, ids)) {
            Some(r) => r,
            None => return,
        }
    };

    let Some(page) = doc.pages.get_mut(page_idx) else { return; };

    match op {
        AlignOp::Left => {
            for o in &mut page.objects {
                if ids.contains(&o.id) { o.bounds.x = ref_rect.left(); }
            }
        }
        AlignOp::CenterH => {
            for o in &mut page.objects {
                if ids.contains(&o.id) { o.bounds.x = ref_rect.center_x() - o.bounds.width / 2; }
            }
        }
        AlignOp::Right => {
            for o in &mut page.objects {
                if ids.contains(&o.id) { o.bounds.x = ref_rect.right() - o.bounds.width; }
            }
        }
        AlignOp::Top => {
            for o in &mut page.objects {
                if ids.contains(&o.id) { o.bounds.y = ref_rect.top(); }
            }
        }
        AlignOp::MiddleV => {
            for o in &mut page.objects {
                if ids.contains(&o.id) { o.bounds.y = ref_rect.center_y() - o.bounds.height / 2; }
            }
        }
        AlignOp::Bottom => {
            for o in &mut page.objects {
                if ids.contains(&o.id) { o.bounds.y = ref_rect.bottom() - o.bounds.height; }
            }
        }
        AlignOp::DistributeH => {
            let mut indices: Vec<usize> = page.objects.iter().enumerate()
                .filter(|(_, o)| ids.contains(&o.id))
                .map(|(i, _)| i)
                .collect();
            if indices.len() < 3 { return; }
            indices.sort_by_key(|&i| page.objects[i].bounds.x);
            let min_x = page.objects[*indices.first().unwrap()].bounds.left();
            let max_r = page.objects[*indices.last().unwrap()].bounds.right();
            let sum_w: i64 = indices.iter().map(|&i| page.objects[i].bounds.width.0).sum();
            let gap = ((max_r.0 - min_x.0) - sum_w) / (indices.len() as i64 - 1);
            let mut cx = min_x.0;
            for &i in &indices {
                page.objects[i].bounds.x = Emu(cx);
                cx += page.objects[i].bounds.width.0 + gap;
            }
        }
        AlignOp::DistributeV => {
            let mut indices: Vec<usize> = page.objects.iter().enumerate()
                .filter(|(_, o)| ids.contains(&o.id))
                .map(|(i, _)| i)
                .collect();
            if indices.len() < 3 { return; }
            indices.sort_by_key(|&i| page.objects[i].bounds.y);
            let min_y = page.objects[*indices.first().unwrap()].bounds.top();
            let max_b = page.objects[*indices.last().unwrap()].bounds.bottom();
            let sum_h: i64 = indices.iter().map(|&i| page.objects[i].bounds.height.0).sum();
            let gap = ((max_b.0 - min_y.0) - sum_h) / (indices.len() as i64 - 1);
            let mut cy = min_y.0;
            for &i in &indices {
                page.objects[i].bounds.y = Emu(cy);
                cy += page.objects[i].bounds.height.0 + gap;
            }
        }
    }
}

pub fn reorder_object(page: &mut Page, id: ObjectId, op: ZOrderOp) {
    let Some(pos) = page.objects.iter().position(|o| o.id == id) else { return; };
    let len = page.objects.len();
    match op {
        ZOrderOp::BringForward if pos + 1 < len => page.objects.swap(pos, pos + 1),
        ZOrderOp::SendBackward if pos > 0 => page.objects.swap(pos, pos - 1),
        ZOrderOp::BringToFront => {
            let obj = page.objects.remove(pos);
            page.objects.push(obj);
        }
        ZOrderOp::SendToBack => {
            let obj = page.objects.remove(pos);
            page.objects.insert(0, obj);
        }
        _ => {}
    }
}

pub fn group_objects(doc: &mut Publication, page_idx: usize, ids: &[ObjectId]) -> Option<ObjectId> {
    if ids.len() < 2 {
        return None;
    }
    let group_id = doc.alloc_object_id();
    let page = doc.pages.get_mut(page_idx)?;
    let mut children = Vec::new();
    let mut remaining = Vec::new();
    for obj in page.objects.drain(..) {
        if ids.contains(&obj.id) {
            children.push(obj);
        } else {
            remaining.push(obj);
        }
    }
    if children.len() < 2 {
        remaining.extend(children);
        page.objects = remaining;
        return None;
    }
    let mut bounds = children[0].bounds;
    for c in &children[1..] {
        bounds = bounds.union(&c.bounds);
    }
    let group = PageObject::new(group_id, format!("Group {}", group_id.0), bounds, ObjectKind::Group { children });
    remaining.push(group);
    page.objects = remaining;
    Some(group_id)
}

pub fn ungroup_object(doc: &mut Publication, page_idx: usize, group_id: ObjectId) -> Vec<ObjectId> {
    let Some(page) = doc.pages.get_mut(page_idx) else { return Vec::new(); };
    let Some(pos) = page.objects.iter().position(|o| o.id == group_id) else { return Vec::new(); };
    if !page.objects[pos].is_group() {
        return Vec::new();
    }
    let removed = page.objects.remove(pos);
    if let ObjectKind::Group { children } = removed.kind {
        let child_ids: Vec<ObjectId> = children.iter().map(|c| c.id).collect();
        for (offset, child) in children.into_iter().enumerate() {
            page.objects.insert(pos + offset, child);
        }
        return child_ids;
    }
    Vec::new()
}

/// Returns true if the object's center sits on the gray Scratch Area outside the page trim box.
pub fn is_on_scratch_area(doc: &Publication, obj: &PageObject) -> bool {
    let c = obj.bounds.center();
    c.x < Emu::ZERO || c.x > doc.page_setup.width || c.y < Emu::ZERO || c.y > doc.page_setup.height
}

#[cfg(test)]
mod tests {
    use super::*;
    use mypub_model::{ShapeData, ShapeKind};

    #[test]
    fn group_and_ungroup_preserve_children() {
        let mut doc = Publication::default();
        let id1 = doc.alloc_object_id();
        let id2 = doc.alloc_object_id();
        doc.pages[0].objects.push(PageObject::new(id1, "A", Rect::from_inches(1.0, 1.0, 1.0, 1.0), ObjectKind::Shape(ShapeData::new(ShapeKind::Rectangle))));
        doc.pages[0].objects.push(PageObject::new(id2, "B", Rect::from_inches(3.0, 2.0, 1.0, 1.0), ObjectKind::Shape(ShapeData::new(ShapeKind::Oval))));

        let gid = group_objects(&mut doc, 0, &[id1, id2]).unwrap();
        assert_eq!(doc.pages[0].objects.len(), 1);
        let ungrouped = ungroup_object(&mut doc, 0, gid);
        assert_eq!(ungrouped, vec![id1, id2]);
        assert_eq!(doc.pages[0].objects.len(), 2);
    }

    #[test]
    fn snapping_aligns_to_margin() {
        let doc = Publication::default();
        let near_margin = Rect::from_inches(0.52, 1.0, 2.0, 1.0); // margin is 0.50 in
        let res = crate::snap_rect(&doc, &doc.pages[0], near_margin, &[], Emu::from_inches(0.08));
        assert_eq!(near_margin.x + res.dx, Emu::from_inches(0.5));
        assert!(!res.guides.is_empty());
    }
}
