use mypub_model::{
    Color, DashStyle, Emu, FillStyle, ObjectId, ObjectKind, PageObject, Paragraph, Publication,
    Rect, SchemeColorSlot, ShapeData, ShapeKind, StrokeStyle, TableData, TextAlign, TextRun,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildingBlockKind {
    PagePartHeading,
    PagePartPullQuote,
    PagePartSidebar,
    PagePartStoryBlock,
    BorderDoubleFrame,
    BorderAccentBar,
    AdCouponBox,
    AdSpecialOfferStar,
    AdFreeBadge,
}

impl BuildingBlockKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::PagePartHeading => "Page Part: Accent Title Banner",
            Self::PagePartPullQuote => "Page Part: Pull Quote Callout",
            Self::PagePartSidebar => "Page Part: Info Sidebar",
            Self::PagePartStoryBlock => "Page Part: Feature Story",
            Self::BorderDoubleFrame => "Border: Classic Double Frame",
            Self::BorderAccentBar => "Accent: Vertical Theme Bar",
            Self::AdCouponBox => "Ad: Clip-Out Coupon",
            Self::AdSpecialOfferStar => "Ad: Special Offer Starburst",
            Self::AdFreeBadge => "Ad: FREE! Attention Ribbon",
        }
    }

    pub fn category(self) -> &'static str {
        match self {
            Self::PagePartHeading | Self::PagePartPullQuote | Self::PagePartSidebar | Self::PagePartStoryBlock => "Page Parts",
            Self::BorderDoubleFrame | Self::BorderAccentBar => "Borders & Accents",
            Self::AdCouponBox | Self::AdSpecialOfferStar | Self::AdFreeBadge => "Advertisements",
        }
    }

    pub const ALL: [BuildingBlockKind; 9] = [
        Self::PagePartHeading,
        Self::PagePartPullQuote,
        Self::PagePartSidebar,
        Self::PagePartStoryBlock,
        Self::BorderDoubleFrame,
        Self::BorderAccentBar,
        Self::AdCouponBox,
        Self::AdSpecialOfferStar,
        Self::AdFreeBadge,
    ];
}

/// Inserts a Publisher Building Block onto the specified page and returns the created ObjectIds.
pub fn insert_building_block(doc: &mut Publication, page_idx: usize, kind: BuildingBlockKind, origin: (Emu, Emu)) -> Vec<ObjectId> {
    let (ox, oy) = origin;
    match kind {
        BuildingBlockKind::PagePartHeading => {
            let bg_id = doc.alloc_object_id();
            let mut sd = ShapeData::new(ShapeKind::Rectangle);
            sd.fill = FillStyle::Solid(Color::scheme(SchemeColorSlot::Main));
            sd.stroke.color = Color::None;
            let bg = PageObject::new(bg_id, "Heading Banner", Rect::new(ox, oy, Emu::from_inches(6.5), Emu::from_inches(1.1)), ObjectKind::Shape(sd));
            doc.pages[page_idx].objects.push(bg);

            let tb_id = doc.add_text_box(page_idx, Rect::new(ox + Emu::from_inches(0.2), oy + Emu::from_inches(0.15), Emu::from_inches(6.1), Emu::from_inches(0.85)), "");
            if let Some((_, o)) = doc.find_object(tb_id) {
                if let ObjectKind::TextBox(tb) = &o.kind {
                    let sid = tb.story_id;
                    if let Some(st) = doc.get_story_mut(sid) {
                        st.paragraphs = vec![
                            Paragraph {
                                runs: vec![TextRun::styled("PUBLICATION HEADLINE", 22.0, true, Color::rgb(255, 255, 255))],
                                ..Paragraph::with_style("Title", "")
                            },
                            Paragraph {
                                runs: vec![TextRun::styled("Subtitle or Issue Date — Edit this Page Part freely", 11.0, false, Color::scheme_tinted(SchemeColorSlot::Main, 0.8))],
                                ..Paragraph::with_style("Normal", "")
                            },
                        ];
                    }
                }
            }
            vec![bg_id, tb_id]
        }
        BuildingBlockKind::PagePartPullQuote => {
            let id = doc.add_text_box(page_idx, Rect::new(ox, oy, Emu::from_inches(3.2), Emu::from_inches(1.4)), "“Great design is making something memorable and meaningful.”\n— Featured Quote");
            if let Some((_, o)) = doc.find_object_mut(id) {
                if let ObjectKind::TextBox(ref mut tb) = o.kind {
                    tb.fill = FillStyle::Solid(Color::scheme_tinted(SchemeColorSlot::Main, 0.88));
                    tb.stroke = StrokeStyle::solid(Color::scheme(SchemeColorSlot::Main), 2.0);
                    let sid = tb.story_id;
                    if let Some(st) = doc.get_story_mut(sid) {
                        st.paragraphs[0].style_name = "Pull Quote".into();
                    }
                }
            }
            vec![id]
        }
        BuildingBlockKind::PagePartSidebar => {
            let id = doc.add_text_box(page_idx, Rect::new(ox, oy, Emu::from_inches(2.3), Emu::from_inches(4.2)), "IN THIS ISSUE\n• Lead Feature Story\n• Community Calendar\n• Member Spotlight\n• Upcoming Workshops");
            if let Some((_, o)) = doc.find_object_mut(id) {
                if let ObjectKind::TextBox(ref mut tb) = o.kind {
                    tb.fill = FillStyle::Solid(Color::scheme_tinted(SchemeColorSlot::Accent1, 0.86));
                    tb.stroke = StrokeStyle::solid(Color::scheme(SchemeColorSlot::Accent1), 1.5);
                }
            }
            vec![id]
        }
        BuildingBlockKind::PagePartStoryBlock => {
            let id = doc.add_text_box(page_idx, Rect::new(ox, oy, Emu::from_inches(4.5), Emu::from_inches(2.6)), "Feature Story Title\nReplace this placeholder with your story text. Use Text Box Tools to add columns, Drop Caps, or link overflow text to another page.");
            if let Some((_, o)) = doc.find_object(id) {
                if let ObjectKind::TextBox(tb) = &o.kind {
                    let sid = tb.story_id;
                    if let Some(st) = doc.get_story_mut(sid) {
                        st.paragraphs[0].style_name = "Heading 1".into();
                    }
                }
            }
            vec![id]
        }
        BuildingBlockKind::BorderDoubleFrame => {
            let id = doc.alloc_object_id();
            let mut sd = ShapeData::new(ShapeKind::Frame);
            sd.fill = FillStyle::Solid(Color::scheme_tinted(SchemeColorSlot::Main, 0.65));
            sd.stroke = StrokeStyle::solid(Color::scheme(SchemeColorSlot::Main), 1.5);
            sd.adjustments = vec![0.05];
            let obj = PageObject::new(id, "Double Frame Border", Rect::new(ox, oy, Emu::from_inches(5.5), Emu::from_inches(4.0)), ObjectKind::Shape(sd));
            doc.pages[page_idx].objects.push(obj);
            vec![id]
        }
        BuildingBlockKind::BorderAccentBar => {
            let id = doc.alloc_object_id();
            let mut sd = ShapeData::new(ShapeKind::Rectangle);
            sd.fill = FillStyle::Solid(Color::scheme(SchemeColorSlot::Accent2));
            sd.stroke.color = Color::None;
            let obj = PageObject::new(id, "Accent Bar", Rect::new(ox, oy, Emu::from_inches(0.22), Emu::from_inches(4.5)), ObjectKind::Shape(sd));
            doc.pages[page_idx].objects.push(obj);
            vec![id]
        }
        BuildingBlockKind::AdCouponBox => {
            let id = doc.add_text_box(page_idx, Rect::new(ox, oy, Emu::from_inches(3.4), Emu::from_inches(1.8)), "✂ CLIP & SAVE 20%\nPresent this coupon for 20% off your next purchase.\nValid through December 31.");
            if let Some((_, o)) = doc.find_object_mut(id) {
                if let ObjectKind::TextBox(ref mut tb) = o.kind {
                    tb.fill = FillStyle::Solid(Color::scheme_tinted(SchemeColorSlot::Accent5, 0.82));
                    tb.stroke = StrokeStyle {
                        color: Color::scheme(SchemeColorSlot::Accent2),
                        width_pt: 2.0,
                        dash: DashStyle::Dash,
                        ..Default::default()
                    };
                    let sid = tb.story_id;
                    if let Some(st) = doc.get_story_mut(sid) {
                        st.paragraphs[0].style_name = "Heading 2".into();
                        st.paragraphs[0].align = Some(TextAlign::Center);
                    }
                }
            }
            vec![id]
        }
        BuildingBlockKind::AdSpecialOfferStar => {
            let id = doc.alloc_object_id();
            let mut sd = ShapeData::new(ShapeKind::Star16);
            sd.fill = FillStyle::Solid(Color::scheme(SchemeColorSlot::Accent2));
            sd.stroke = StrokeStyle::solid(Color::scheme_tinted(SchemeColorSlot::Accent2, -0.3), 1.5);
            sd.adjustments = vec![0.68];
            sd.label = Some("SPECIAL OFFER!".into());
            let obj = PageObject::new(id, "Special Offer Starburst", Rect::new(ox, oy, Emu::from_inches(1.9), Emu::from_inches(1.9)), ObjectKind::Shape(sd));
            doc.pages[page_idx].objects.push(obj);
            vec![id]
        }
        BuildingBlockKind::AdFreeBadge => {
            let id = doc.alloc_object_id();
            let mut sd = ShapeData::new(ShapeKind::RibbonUp);
            sd.fill = FillStyle::Solid(Color::scheme(SchemeColorSlot::Main));
            sd.stroke = StrokeStyle::solid(Color::scheme_tinted(SchemeColorSlot::Main, -0.3), 1.2);
            sd.label = Some("FREE!".into());
            let obj = PageObject::new(id, "FREE Ribbon", Rect::new(ox, oy, Emu::from_inches(2.4), Emu::from_inches(0.85)), ObjectKind::Shape(sd));
            doc.pages[page_idx].objects.push(obj);
            vec![id]
        }
    }
}

/// Pure-Rust Gregorian calendar generator (no external date crate needed).
pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if is_leap_year(year) { 29 } else { 28 },
        _ => 30,
    }
}

/// Sakamoto's algorithm: returns 0 = Sunday, 1 = Monday, ..., 6 = Saturday.
pub fn day_of_week(year: i32, month: u32, day: u32) -> u32 {
    let t = [0i32, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    let dow = (y + y / 4 - y / 100 + y / 400 + t[(month.clamp(1, 12) - 1) as usize] + day as i32) % 7;
    ((dow + 7) % 7) as u32
}

pub fn month_name(month: u32) -> &'static str {
    match month {
        1 => "January", 2 => "February", 3 => "March", 4 => "April",
        5 => "May", 6 => "June", 7 => "July", 8 => "August",
        9 => "September", 10 => "October", 11 => "November", 12 => "December",
        _ => "Month",
    }
}

/// Generates a theme-styled Publisher Calendar Building Block for any month & year!
pub fn insert_calendar(
    doc: &mut Publication,
    page_idx: usize,
    year: i32,
    month: u32,
    monday_start: bool,
    bounds: Rect,
) -> ObjectId {
    let month = month.clamp(1, 12);
    let total_days = days_in_month(year, month);
    let first_dow = day_of_week(year, month, 1);
    let offset = if monday_start { (first_dow + 6) % 7 } else { first_dow };
    let weeks = ((offset + total_days + 6) / 7).max(5) as usize;
    let total_rows = weeks + 2; // Title row + Day-of-week header + week rows

    let mut tbl = TableData::new(total_rows, 7, bounds.width, bounds.height);
    tbl.style_name = format!("{} {} Calendar", month_name(month), year);

    // Row 0: Merged Month + Year banner
    tbl.merge_cells(0, 0, 0, 6);
    tbl.cells[0][0].text = format!("{} {}", month_name(month).to_uppercase(), year);
    tbl.cells[0][0].align = TextAlign::Center;
    tbl.cells[0][0].font_size_pt = 14.0;
    tbl.cells[0][0].bold = true;
    tbl.cells[0][0].fill = FillStyle::Solid(Color::scheme(SchemeColorSlot::Main));
    tbl.cells[0][0].text_color = Color::rgb(255, 255, 255);

    // Row 1: Weekday names
    let headers = if monday_start {
        ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
    } else {
        ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
    };
    for c in 0..7 {
        tbl.cells[1][c].text = headers[c].into();
        tbl.cells[1][c].align = TextAlign::Center;
        tbl.cells[1][c].bold = true;
        tbl.cells[1][c].font_size_pt = 9.5;
        tbl.cells[1][c].fill = FillStyle::Solid(Color::scheme_tinted(SchemeColorSlot::Main, 0.72));
        tbl.cells[1][c].text_color = Color::scheme(SchemeColorSlot::TextDark);
    }

    // Fill day cells
    for r in 2..total_rows {
        for c in 0..7 {
            let cell_idx = (r - 2) * 7 + c;
            let cell = &mut tbl.cells[r][c];
            cell.align = TextAlign::Right;
            cell.font_size_pt = 10.0;
            cell.bold = false;
            cell.fill = FillStyle::Solid(if (!monday_start && (c == 0 || c == 6)) || (monday_start && c >= 5) {
                Color::scheme_tinted(SchemeColorSlot::Accent1, 0.90)
            } else {
                Color::rgb(255, 255, 255)
            });
            if cell_idx >= offset as usize && (cell_idx - offset as usize) < total_days as usize {
                let day = cell_idx - offset as usize + 1;
                cell.text = day.to_string();
                cell.text_color = Color::scheme(SchemeColorSlot::TextDark);
            } else {
                cell.text.clear();
            }
        }
    }

    let id = doc.alloc_object_id();
    let obj = PageObject::new(id, format!("Calendar {} {}", month_name(month), year), bounds, ObjectKind::Table(tbl));
    doc.pages[page_idx].objects.push(obj);
    id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_math_matches_known_dates() {
        // Dec 25, 2026 is Friday (5)
        assert_eq!(day_of_week(2026, 12, 25), 5);
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
    }
}
