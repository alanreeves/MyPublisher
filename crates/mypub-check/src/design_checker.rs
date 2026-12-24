use mypub_model::{ColorMode, Emu, FillStyle, ObjectId, ObjectKind, PageId, Publication};
use mypub_text::{collect_page_obstacles, layout_story};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IssueSeverity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuickFix {
    ShrinkTextToFit(ObjectId),
    DeleteEmptyObject(usize, ObjectId),
    NudgeOntoPage(usize, ObjectId),
    FixPictureAspectRatio(usize, ObjectId),
    ConvertPublicationToRgb,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesignIssue {
    pub id: usize,
    pub severity: IssueSeverity,
    pub code: &'static str,
    pub title: String,
    pub detail: String,
    pub page_index: usize,
    pub page_id: PageId,
    pub object_id: Option<ObjectId>,
    pub quick_fix: Option<QuickFix>,
}

/// Runs MS Publisher's full **Design Checker** preflight audit across the publication.
pub fn run_design_checker(doc: &Publication) -> Vec<DesignIssue> {
    let mut issues = Vec::new();
    let mut next_id = 1usize;
    let pw = doc.page_setup.width;
    let ph = doc.page_setup.height;
    let is_cmyk = matches!(doc.print_settings.color_mode, ColorMode::Cmyk | ColorMode::SpotAndCmyk);
    let min_dpi = if is_cmyk { 300.0 } else { 150.0 };

    let obstacles_by_page: Vec<(usize, Vec<mypub_text::TextWrapObstacle>)> = doc
        .pages
        .iter()
        .enumerate()
        .map(|(pi, p)| (pi, collect_page_obstacles(p)))
        .collect();

    // Check linked stories for Text in Overflow
    for (&_sid, story) in &doc.stories {
        let layout = layout_story(doc, story.id, &obstacles_by_page);
        if layout.has_overflow {
            if let Some(&last_fid) = story.linked_frames.last() {
                if let Some((p_idx, obj)) = doc.find_object(last_fid) {
                    issues.push(DesignIssue {
                        id: next_id,
                        severity: IssueSeverity::Error,
                        code: "TEXT_OVERFLOW",
                        title: format!("Text in Overflow ({})", obj.name),
                        detail: "Some text does not fit inside this Text Box. Enlarge the frame, link it to another Text Box, or enable Shrink Text on Overflow.".into(),
                        page_index: p_idx,
                        page_id: doc.pages[p_idx].id,
                        object_id: Some(last_fid),
                        quick_fix: Some(QuickFix::ShrinkTextToFit(last_fid)),
                    });
                    next_id += 1;
                }
            }
        }
    }

    for (p_idx, page) in doc.pages.iter().enumerate() {
        if page.objects.is_empty() {
            issues.push(DesignIssue {
                id: next_id,
                severity: IssueSeverity::Info,
                code: "BLANK_PAGE",
                title: format!("{} is completely blank", page.name),
                detail: "Blank pages may produce unexpected empty sheets when printing.".into(),
                page_index: p_idx,
                page_id: page.id,
                object_id: None,
                quick_fix: None,
            });
            next_id += 1;
        }

        for obj in &page.objects {
            if !obj.visible { continue; }
            let b = obj.bounds;
            // Partially off page (straddling page edge, not cleanly parked on Scratch Area)
            let wholly_off = b.right() <= Emu::ZERO || b.left() >= pw || b.bottom() <= Emu::ZERO || b.top() >= ph;
            let wholly_on = b.left() >= -doc.page_setup.bleed
                && b.top() >= -doc.page_setup.bleed
                && b.right() <= pw + doc.page_setup.bleed
                && b.bottom() <= ph + doc.page_setup.bleed;
            if !wholly_off && !wholly_on {
                issues.push(DesignIssue {
                    id: next_id,
                    severity: IssueSeverity::Warning,
                    code: "PARTIALLY_OFF_PAGE",
                    title: format!("Object partially off page ({})", obj.name),
                    detail: "Part of this object extends beyond the page trim & bleed area and will be clipped when printed.".into(),
                    page_index: p_idx,
                    page_id: page.id,
                    object_id: Some(obj.id),
                    quick_fix: Some(QuickFix::NudgeOntoPage(p_idx, obj.id)),
                });
                next_id += 1;
            }

            match &obj.kind {
                ObjectKind::TextBox(tb) => {
                    if let Some(st) = doc.get_story(tb.story_id) {
                        if st.plain_text().trim().is_empty() && st.linked_frames.len() == 1 {
                            issues.push(DesignIssue {
                                id: next_id,
                                severity: IssueSeverity::Warning,
                                code: "EMPTY_TEXT_BOX",
                                title: format!("Empty Text Box ({})", obj.name),
                                detail: "This Text Box contains no text and is not linked to a story.".into(),
                                page_index: p_idx,
                                page_id: page.id,
                                object_id: Some(obj.id),
                                quick_fix: Some(QuickFix::DeleteEmptyObject(p_idx, obj.id)),
                            });
                            next_id += 1;
                        }
                    }
                }
                ObjectKind::Picture(pic) => {
                    if let Some(aid) = pic.asset_id {
                        if let Some(asset) = doc.get_asset(aid) {
                            let w_in = obj.bounds.width.to_inches().max(0.05);
                            let h_in = obj.bounds.height.to_inches().max(0.05);
                            let eff_dpi_x = asset.width as f64 / w_in;
                            let eff_dpi_y = asset.height as f64 / h_in;
                            let eff_dpi = eff_dpi_x.min(eff_dpi_y);
                            if eff_dpi < min_dpi {
                                issues.push(DesignIssue {
                                    id: next_id,
                                    severity: IssueSeverity::Warning,
                                    code: "LOW_RES_IMAGE",
                                    title: format!("Low-resolution picture ({} — {:.0} DPI)", asset.name, eff_dpi),
                                    detail: format!("Effective resolution is {:.0} DPI; recommended minimum for current print mode is {:.0} DPI.", eff_dpi, min_dpi),
                                    page_index: p_idx,
                                    page_id: page.id,
                                    object_id: Some(obj.id),
                                    quick_fix: None,
                                });
                                next_id += 1;
                            }
                            let nat_ratio = asset.width as f64 / asset.height.max(1) as f64;
                            let box_ratio = w_in / h_in;
                            if ((nat_ratio - box_ratio).abs() / nat_ratio) > 0.06 {
                                issues.push(DesignIssue {
                                    id: next_id,
                                    severity: IssueSeverity::Warning,
                                    code: "DISPROPORTIONATE_PICTURE",
                                    title: format!("Disproportionately scaled picture ({})", asset.name),
                                    detail: "Picture aspect ratio differs from its original dimensions by more than 6%.".into(),
                                    page_index: p_idx,
                                    page_id: page.id,
                                    object_id: Some(obj.id),
                                    quick_fix: Some(QuickFix::FixPictureAspectRatio(p_idx, obj.id)),
                                });
                                next_id += 1;
                            }
                        }
                    }
                }
                ObjectKind::Shape(sd) => {
                    if is_cmyk {
                        if let FillStyle::Solid(c) = &sd.fill {
                            if c.is_rgb_explicit() {
                                issues.push(DesignIssue {
                                    id: next_id,
                                    severity: IssueSeverity::Info,
                                    code: "RGB_IN_CMYK",
                                    title: format!("Explicit RGB fill in CMYK publication ({})", obj.name),
                                    detail: "This shape uses an explicit RGB fill and will be converted to DeviceCMYK on commercial PDF export.".into(),
                                    page_index: p_idx,
                                    page_id: page.id,
                                    object_id: Some(obj.id),
                                    quick_fix: Some(QuickFix::ConvertPublicationToRgb),
                                });
                                next_id += 1;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    issues
}

/// Applies a one-click Design Checker Quick Fix directly to the publication.
pub fn apply_quick_fix(doc: &mut Publication, fix: &QuickFix) {
    match *fix {
        QuickFix::ShrinkTextToFit(oid) => {
            if let Some((_, obj)) = doc.find_object_mut(oid) {
                if let ObjectKind::TextBox(ref mut tb) = obj.kind {
                    tb.fit_mode = mypub_model::TextFitMode::ShrinkOnOverflow;
                }
            }
        }
        QuickFix::DeleteEmptyObject(p_idx, oid) => {
            if let Some(page) = doc.pages.get_mut(p_idx) {
                page.objects.retain(|o| o.id != oid);
            }
        }
        QuickFix::NudgeOntoPage(p_idx, oid) => {
            let pw = doc.page_setup.width;
            let ph = doc.page_setup.height;
            if let Some(page) = doc.pages.get_mut(p_idx) {
                if let Some(obj) = page.objects.iter_mut().find(|o| o.id == oid) {
                    if obj.bounds.left() < Emu::ZERO { obj.bounds.x = Emu::ZERO; }
                    if obj.bounds.top() < Emu::ZERO { obj.bounds.y = Emu::ZERO; }
                    if obj.bounds.right() > pw { obj.bounds.x = (pw - obj.bounds.width).max(Emu::ZERO); }
                    if obj.bounds.bottom() > ph { obj.bounds.y = (ph - obj.bounds.height).max(Emu::ZERO); }
                }
            }
        }
        QuickFix::FixPictureAspectRatio(p_idx, oid) => {
            let target_ratio = doc.pages.get(p_idx)
                .and_then(|p| p.objects.iter().find(|o| o.id == oid))
                .and_then(|o| match &o.kind {
                    ObjectKind::Picture(pic) => pic.asset_id,
                    _ => None,
                })
                .and_then(|aid| doc.get_asset(aid))
                .map(|a| a.width as f64 / a.height.max(1) as f64);
            if let Some(ratio) = target_ratio {
                if let Some(obj) = doc.pages.get_mut(p_idx).and_then(|p| p.objects.iter_mut().find(|o| o.id == oid)) {
                    obj.bounds.height = Emu((obj.bounds.width.0 as f64 / ratio).round() as i64);
                }
            }
        }
        QuickFix::ConvertPublicationToRgb => {
            doc.print_settings.color_mode = ColorMode::Rgb;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mypub_model::Rect;

    #[test]
    fn design_checker_catches_overflow_and_empty_box() {
        let mut doc = Publication::default();
        doc.add_text_box(0, Rect::from_inches(1.0, 1.0, 2.0, 0.4), "Overflow ".repeat(40));
        doc.add_text_box(0, Rect::from_inches(4.0, 1.0, 2.0, 1.0), "   ");
        let issues = run_design_checker(&doc);
        assert!(issues.iter().any(|i| i.code == "TEXT_OVERFLOW"));
        assert!(issues.iter().any(|i| i.code == "EMPTY_TEXT_BOX"));
    }
}
