use mypub_model::{
    BusinessInfoSet, Color, ColorScheme, DropCapSpec, Emu, FillStyle, FontScheme, LayoutType,
    ObjectKind, Orientation, PageBackground, PageObject, PageSetup, Paragraph, PictureData,
    Publication, Rect, SchemeColorSlot, ShapeData, ShapeKind, StrokeStyle, TableData, TextAlign,
    TextRun, WordArtData, WordArtWarp,
};
use crate::insert_calendar;

#[derive(Debug, Clone)]
pub struct TemplateMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub accent_icon: &'static str,
}

pub fn built_in_templates() -> Vec<TemplateMeta> {
    vec![
        TemplateMeta { id: "blank-letter", name: "Blank 8.5 × 11\"", category: "Blank", description: "Clean US Letter portrait page ready for custom layout.", accent_icon: "📄" },
        TemplateMeta { id: "blank-a4", name: "Blank A4", category: "Blank", description: "Clean ISO A4 portrait page with standard 12.7 mm margins.", accent_icon: "📄" },
        TemplateMeta { id: "newsletter", name: "Monthly Newsletter", category: "Newsletters", description: "2-page facing spread newsletter with Master Page, columns, Drop Cap, and linked text stories.", accent_icon: "📰" },
        TemplateMeta { id: "flyer-event", name: "Community Event Flyer", category: "Flyers", description: "Bold headline banner, accent starburst, event schedule table, and contact footer.", accent_icon: "📢" },
        TemplateMeta { id: "brochure-trifold", name: "Tri-Fold Brochure", category: "Brochures", description: "2-page landscape 3-column brochure with panel layout guides for folding.", accent_icon: "📖" },
        TemplateMeta { id: "business-card", name: "Business Card (10-up)", category: "Business", description: "Standard 3.5 × 2 in business card pre-bound to your Business Information set.", accent_icon: "🪪" },
        TemplateMeta { id: "greeting-card", name: "Celebration Greeting Card", category: "Cards", description: "4-page Quarter-Fold card with WordArt cover and inside greeting message.", accent_icon: "🎉" },
        TemplateMeta { id: "postcard", name: "Promotional Postcard", category: "Cards", description: "2-sided 6 × 4 in mailer with Mail Merge Address Block ready to personalize.", accent_icon: "✉️" },
        TemplateMeta { id: "menu", name: "Bistro Menu", category: "Menus", description: "Two-column restaurant menu with framed borders, headings, and dot-leader pricing.", accent_icon: "🍽️" },
        TemplateMeta { id: "certificate", name: "Certificate of Achievement", category: "Certificates", description: "Landscape award certificate with ornamental frame, seal, and signature lines.", accent_icon: "🏆" },
        TemplateMeta { id: "calendar-wall", name: "Monthly Wall Calendar", category: "Calendars", description: "Landscape photo-top calendar with full auto-generated month grid.", accent_icon: "📅" },
        TemplateMeta { id: "catalog-merge", name: "Product Catalog (Merge)", category: "Catalogs", description: "Pre-configured Catalog Merge repeating area with picture & price merge fields.", accent_icon: "🛍️" },
        TemplateMeta { id: "invoice", name: "Professional Invoice", category: "Business", description: "Clean business invoice with itemized table, totals, and Business Info header.", accent_icon: "🧾" },
        TemplateMeta { id: "booklet-8p", name: "4-Page Mini Booklet", category: "Booklets", description: "Half-Letter saddle-stitch booklet ready for automatic Booklet PDF Imposition.", accent_icon: "📚" },
    ]
}

/// Instantiates any built-in template using the chosen Color Scheme, Font Scheme, and Business Info.
pub fn create_from_template(
    template_id: &str,
    color_scheme: ColorScheme,
    font_scheme: FontScheme,
    biz: BusinessInfoSet,
) -> Publication {
    match template_id {
        "blank-a4" => {
            let mut doc = Publication::new_blank("Publication1", PageSetup::a4());
            doc.color_scheme = color_scheme;
            doc.font_scheme = font_scheme;
            doc.business_info = biz;
            doc
        }
        "newsletter" => build_newsletter(color_scheme, font_scheme, biz),
        "flyer-event" => build_event_flyer(color_scheme, font_scheme, biz),
        "brochure-trifold" => build_trifold_brochure(color_scheme, font_scheme, biz),
        "business-card" => build_business_card(color_scheme, font_scheme, biz),
        "greeting-card" => build_greeting_card(color_scheme, font_scheme, biz),
        "postcard" => build_postcard(color_scheme, font_scheme, biz),
        "menu" => build_menu(color_scheme, font_scheme, biz),
        "certificate" => build_certificate(color_scheme, font_scheme, biz),
        "calendar-wall" => build_calendar(color_scheme, font_scheme, biz),
        "catalog-merge" => build_catalog(color_scheme, font_scheme, biz),
        "invoice" => build_invoice(color_scheme, font_scheme, biz),
        "booklet-8p" => build_booklet(color_scheme, font_scheme, biz),
        _ => {
            let mut doc = Publication::new_blank("Publication1", PageSetup::letter());
            doc.color_scheme = color_scheme;
            doc.font_scheme = font_scheme;
            doc.business_info = biz;
            doc
        }
    }
}

fn build_newsletter(cs: ColorScheme, fs: FontScheme, biz: BusinessInfoSet) -> Publication {
    let mut doc = Publication::new_blank("Monthly Newsletter", PageSetup::letter());
    doc.color_scheme = cs;
    doc.font_scheme = fs;
    doc.business_info = biz.clone();
    doc.guides.columns = 2;
    doc.view.two_page_spread = true;

    // Master page header & footer
    if let Some(m) = doc.masters.first_mut() {
        m.show_header_footer = true;
        m.header_text = format!("{} — Monthly Newsletter", biz.organization);
        m.footer_text = "Page # of {total}".into();
    }

    // Masthead banner on Page 1
    let ban_id = doc.alloc_object_id();
    let mut ban_sd = ShapeData::new(ShapeKind::Rectangle);
    ban_sd.fill = FillStyle::Solid(Color::scheme(SchemeColorSlot::Main));
    ban_sd.stroke.color = Color::None;
    doc.pages[0].objects.push(PageObject::new(
        ban_id,
        "Masthead Banner",
        Rect::from_inches(0.5, 0.5, 7.5, 1.25),
        ObjectKind::Shape(ban_sd),
    ));

    let mast_tb = doc.add_text_box(0, Rect::from_inches(0.7, 0.62, 7.1, 1.05), "");
    set_story_paragraphs(&mut doc, mast_tb, vec![
        Paragraph {
            runs: vec![TextRun::styled(format!("{} GAZETTE", biz.organization.to_uppercase()), 26.0, true, Color::rgb(255, 255, 255))],
            ..Paragraph::with_style("Title", "")
        },
        Paragraph {
            runs: vec![TextRun::styled(format!("Volume 12 • Issue 4  |  {}", biz.tagline), 10.5, false, Color::scheme_tinted(SchemeColorSlot::Main, 0.78))],
            ..Paragraph::with_style("Normal", "")
        },
    ]);

    // Left sidebar
    let side = doc.add_text_box(
        0,
        Rect::from_inches(0.5, 1.95, 2.2, 8.5),
        format!("IN THIS ISSUE\n• Lead Feature Story\n• Design & Print Tips\n• Upcoming Dates\n• Member Highlights\n\nCONTACT US\n{}\n{}\n{}", biz.phone, biz.email, biz.website),
    );
    if let Some((_, o)) = doc.find_object_mut(side) {
        if let ObjectKind::TextBox(ref mut tb) = o.kind {
            tb.fill = FillStyle::Solid(Color::scheme_tinted(SchemeColorSlot::Main, 0.90));
            tb.stroke = StrokeStyle::solid(Color::scheme(SchemeColorSlot::Main), 1.0);
        }
    }

    // Lead story (linked to Page 2!)
    let lead_text = "Desktop publishing brings precision layout, crisp typography, and print-ready color management to every newsletter, flyer, and brochure. With linked text frames in MyPublisher, long articles flow seamlessly from the front page right onto Page 2—automatically adjusting whenever you edit a headline or resize a picture.\n\nTry resizing this text box or adding more paragraphs: notice how the story reflows smoothly into the linked column on Page 2. You can also switch Color Schemes or Font Schemes on the Page Design tab to rebrand the entire publication in a single click.\n\nWhen you are ready to share your newsletter, open File → Export to create a high-resolution print-ready PDF complete with CMYK color separation, bleed, and crop marks, or save directly to a portable .mypub archive.";
    let f1 = doc.add_text_box(0, Rect::from_inches(2.9, 1.95, 5.1, 4.4), lead_text);
    if let Some((_, o)) = doc.find_object_mut(f1) {
        if let ObjectKind::TextBox(ref mut tb) = o.kind {
            tb.columns = 2;
            let sid = tb.story_id;
            if let Some(st) = doc.get_story_mut(sid) {
                st.paragraphs[0].drop_cap = Some(DropCapSpec::default());
            }
        }
    }

    // Picture placeholder on Page 1
    let pic_id = doc.alloc_object_id();
    let mut pic = PictureData::default();
    pic.border = StrokeStyle::solid(Color::scheme(SchemeColorSlot::Accent1), 1.5);
    pic.caption = Some("Featured Community Photograph — double-click or use Insert → Pictures".into());
    doc.pages[0].objects.push(PageObject::new(
        pic_id,
        "Lead Photo",
        Rect::from_inches(2.9, 6.55, 5.1, 3.9),
        ObjectKind::Picture(pic),
    ));

    // Page 2 with continued linked text box + table
    doc.insert_page(1, None);
    let h2 = doc.add_text_box(1, Rect::from_inches(0.5, 0.55, 7.5, 0.55), "Continued from Page 1");
    if let Some((_, o)) = doc.find_object(h2) {
        if let ObjectKind::TextBox(tb) = &o.kind {
            let sid = tb.story_id;
            if let Some(st) = doc.get_story_mut(sid) {
                st.paragraphs[0].style_name = "Heading 1".into();
            }
        }
    }
    let f2 = doc.add_text_box(1, Rect::from_inches(0.5, 1.2, 7.5, 4.0), "");
    if let Some((_, o)) = doc.find_object_mut(f2) {
        if let ObjectKind::TextBox(ref mut tb) = o.kind {
            tb.columns = 2;
        }
    }
    doc.link_text_boxes(f1, f2);

    // Upcoming events table on Page 2
    let tbl_id = doc.alloc_object_id();
    let mut tbl = TableData::new(4, 3, Emu::from_inches(7.5), Emu::from_inches(2.4));
    tbl.cells[0][0].text = "Date".into();
    tbl.cells[0][1].text = "Event".into();
    tbl.cells[0][2].text = "Location".into();
    let rows = [
        ("May 12", "Annual Design Showcase", "Main Auditorium"),
        ("May 19", "Typography Workshop", "Studio B"),
        ("May 28", "Summer Issue Deadline", "Editorial Desk"),
    ];
    for (i, (d, e, l)) in rows.iter().enumerate() {
        tbl.cells[i + 1][0].text = (*d).into();
        tbl.cells[i + 1][1].text = (*e).into();
        tbl.cells[i + 1][2].text = (*l).into();
    }
    doc.pages[1].objects.push(PageObject::new(
        tbl_id,
        "Events Table",
        Rect::from_inches(0.5, 5.6, 7.5, 2.4),
        ObjectKind::Table(tbl),
    ));
    doc
}

fn build_event_flyer(cs: ColorScheme, fs: FontScheme, biz: BusinessInfoSet) -> Publication {
    let mut doc = Publication::new_blank("Event Flyer", PageSetup::letter());
    doc.color_scheme = cs;
    doc.font_scheme = fs;
    doc.business_info = biz.clone();

    let bg_id = doc.alloc_object_id();
    let mut sd = ShapeData::new(ShapeKind::Rectangle);
    sd.fill = FillStyle::Solid(Color::scheme(SchemeColorSlot::Main));
    sd.stroke.color = Color::None;
    doc.pages[0].objects.push(PageObject::new(bg_id, "Hero Banner", Rect::from_inches(0.0, 0.0, 8.5, 3.0), ObjectKind::Shape(sd)));

    let wa_id = doc.alloc_object_id();
    let mut wa = WordArtData::default();
    wa.text = "ANNUAL OPEN HOUSE".into();
    wa.warp = WordArtWarp::ArchUp;
    wa.fill = FillStyle::Solid(Color::rgb(255, 255, 255));
    wa.stroke = StrokeStyle::solid(Color::scheme_tinted(SchemeColorSlot::Main, -0.45), 1.2);
    doc.pages[0].objects.push(PageObject::new(wa_id, "Headline WordArt", Rect::from_inches(0.6, 0.45, 7.3, 1.5), ObjectKind::WordArt(wa)));

    let sub = doc.add_text_box(0, Rect::from_inches(0.8, 2.05, 6.9, 0.7), "");
    set_story_paragraphs(&mut doc, sub, vec![Paragraph {
        align: Some(TextAlign::Center),
        runs: vec![TextRun::styled("LIVE DEMOS • REFRESHMENTS • DOOR PRIZES • FREE ADMISSION", 13.0, true, Color::scheme_tinted(SchemeColorSlot::Accent5, 0.6))],
        ..Paragraph::with_style("Normal", "")
    }]);

    // Starburst badge
    let star_id = doc.alloc_object_id();
    let mut star = ShapeData::new(ShapeKind::Star12);
    star.fill = FillStyle::Solid(Color::scheme(SchemeColorSlot::Accent2));
    star.label = Some("FREE ENTRY!".into());
    doc.pages[0].objects.push(PageObject::new(star_id, "Badge", Rect::from_inches(6.2, 2.35, 1.85, 1.85), ObjectKind::Shape(star)));

    // Photo placeholder
    let pic_id = doc.alloc_object_id();
    let mut pic = PictureData::default();
    pic.border = StrokeStyle::solid(Color::scheme(SchemeColorSlot::Main), 2.0);
    doc.pages[0].objects.push(PageObject::new(pic_id, "Event Photo", Rect::from_inches(0.6, 3.4, 5.2, 3.3), ObjectKind::Picture(pic)));

    let details = doc.add_text_box(
        0,
        Rect::from_inches(0.6, 7.0, 7.3, 2.4),
        format!("Join {} for an afternoon of inspiration, hands-on workshops, and community networking.\n\nWhen: Saturday, June 14 • 10:00 AM – 4:00 PM\nWhere: {}\nRSVP: {}  |  {}", biz.organization, biz.address, biz.phone, biz.website),
    );
    if let Some((_, o)) = doc.find_object_mut(details) {
        if let ObjectKind::TextBox(ref mut tb) = o.kind {
            tb.fill = FillStyle::Solid(Color::scheme_tinted(SchemeColorSlot::Main, 0.90));
            tb.stroke = StrokeStyle::solid(Color::scheme(SchemeColorSlot::Main), 1.0);
        }
    }
    doc
}

fn build_trifold_brochure(cs: ColorScheme, fs: FontScheme, biz: BusinessInfoSet) -> Publication {
    let mut ps = PageSetup::letter();
    ps.preset_name = "Tri-Fold Brochure (11 × 8.5 in)".into();
    ps.set_orientation(Orientation::Landscape);
    let mut doc = Publication::new_blank("Tri-Fold Brochure", ps);
    doc.color_scheme = cs;
    doc.font_scheme = fs;
    doc.business_info = biz.clone();
    doc.guides.columns = 3;
    doc.guides.col_gutter = Emu::from_inches(0.35);

    // 3 Panels on Side 1 (Outside: Inside Flap | Back | Front Cover)
    let _p1 = doc.add_text_box(0, Rect::from_inches(0.5, 0.6, 3.1, 7.3), "INSIDE FLAP\nHighlight key benefits, testimonials, or a quick-start checklist for readers as they unfold your brochure.");
    let _p2 = doc.add_text_box(0, Rect::from_inches(3.95, 0.6, 3.1, 7.3), format!("BACK PANEL / MAILER\n{}\n{}\n{}\n{}", biz.organization, biz.address, biz.phone, biz.website));
    let cover_bg = doc.alloc_object_id();
    let mut sd = ShapeData::new(ShapeKind::Rectangle);
    sd.fill = FillStyle::Solid(Color::scheme(SchemeColorSlot::Main));
    doc.pages[0].objects.push(PageObject::new(cover_bg, "Front Cover Panel", Rect::from_inches(7.35, 0.0, 3.65, 8.5), ObjectKind::Shape(sd)));
    let cover_tb = doc.add_text_box(0, Rect::from_inches(7.6, 1.2, 3.1, 4.0), "");
    set_story_paragraphs(&mut doc, cover_tb, vec![
        Paragraph { runs: vec![TextRun::styled(biz.organization.clone(), 22.0, true, Color::rgb(255, 255, 255))], ..Paragraph::with_style("Title", "") },
        Paragraph { runs: vec![TextRun::styled(biz.tagline, 12.0, false, Color::scheme_tinted(SchemeColorSlot::Main, 0.75))], ..Paragraph::with_style("Normal", "") },
    ]);

    // Side 2 (Inside 3 panels)
    doc.insert_page(1, None);
    for (idx, heading) in ["OUR SERVICES", "WHY CHOOSE US", "GET STARTED TODAY"].iter().enumerate() {
        let x = 0.5 + idx as f64 * 3.45;
        let tb = doc.add_text_box(1, Rect::from_inches(x, 0.6, 3.1, 7.3), format!("{heading}\nAdd your detailed panel copy here. Use Layout Guides to keep text clear of the fold lines."));
        if let Some((_, o)) = doc.find_object(tb) {
            if let ObjectKind::TextBox(t) = &o.kind {
                if let Some(st) = doc.get_story_mut(t.story_id) {
                    st.paragraphs[0].style_name = "Heading 2".into();
                }
            }
        }
    }
    doc
}

fn build_business_card(cs: ColorScheme, fs: FontScheme, biz: BusinessInfoSet) -> Publication {
    let ps = PageSetup {
        preset_name: "US Business Card (3.5 × 2 in)".into(),
        width: Emu::from_inches(3.5),
        height: Emu::from_inches(2.0),
        margins: mypub_model::Margins::uniform(Emu::from_inches(0.15)),
        bleed: Emu::from_inches(0.125),
        orientation: Orientation::Landscape,
        layout_type: LayoutType::MultipleCopiesPerSheet,
        sheet_width: Emu::from_inches(8.5),
        sheet_height: Emu::from_inches(11.0),
    };
    let mut doc = Publication::new_blank("Business Card", ps);
    doc.color_scheme = cs;
    doc.font_scheme = fs;
    doc.business_info = biz.clone();
    doc.print_settings.imposition = LayoutType::MultipleCopiesPerSheet;
    doc.view.zoom = 1.6;

    let stripe_id = doc.alloc_object_id();
    let mut sd = ShapeData::new(ShapeKind::Rectangle);
    sd.fill = FillStyle::Solid(Color::scheme(SchemeColorSlot::Main));
    sd.stroke.color = Color::None;
    doc.pages[0].objects.push(PageObject::new(stripe_id, "Left Accent", Rect::from_inches(0.0, 0.0, 0.35, 2.0), ObjectKind::Shape(sd)));

    let info_tb = doc.add_text_box(0, Rect::from_inches(0.5, 0.2, 2.85, 1.65), "");
    set_story_paragraphs(&mut doc, info_tb, vec![
        Paragraph { runs: vec![TextRun::styled(biz.individual_name, 14.0, true, Color::scheme(SchemeColorSlot::Main))], ..Paragraph::with_style("Normal", "") },
        Paragraph { runs: vec![TextRun::styled(format!("{} — {}", biz.job_title, biz.organization), 9.0, false, Color::scheme(SchemeColorSlot::Accent1))], ..Paragraph::with_style("Normal", "") },
        Paragraph { runs: vec![TextRun::styled(format!("{}\n{}\n{}", biz.phone, biz.email, biz.website), 8.5, false, Color::scheme(SchemeColorSlot::TextDark))], ..Paragraph::with_style("Normal", "") },
    ]);
    doc
}

fn build_greeting_card(cs: ColorScheme, fs: FontScheme, biz: BusinessInfoSet) -> Publication {
    let ps = PageSetup {
        preset_name: "Quarter-Fold Card (4.25 × 5.5 in)".into(),
        width: Emu::from_inches(4.25),
        height: Emu::from_inches(5.5),
        margins: mypub_model::Margins::uniform(Emu::from_inches(0.35)),
        bleed: Emu::from_inches(0.125),
        orientation: Orientation::Portrait,
        layout_type: LayoutType::QuarterFoldCard,
        sheet_width: Emu::from_inches(8.5),
        sheet_height: Emu::from_inches(11.0),
    };
    let mut doc = Publication::new_blank("Greeting Card", ps);
    doc.color_scheme = cs;
    doc.font_scheme = fs;
    doc.business_info = biz.clone();
    doc.print_settings.imposition = LayoutType::QuarterFoldCard;

    // Page 1: Front Cover
    let frame_id = doc.alloc_object_id();
    let mut fr = ShapeData::new(ShapeKind::RoundedRect);
    fr.fill = FillStyle::Solid(Color::scheme_tinted(SchemeColorSlot::Main, 0.88));
    fr.stroke = StrokeStyle::solid(Color::scheme(SchemeColorSlot::Main), 2.5);
    doc.pages[0].objects.push(PageObject::new(frame_id, "Cover Frame", Rect::from_inches(0.35, 0.35, 3.55, 4.8), ObjectKind::Shape(fr)));

    let wa_id = doc.alloc_object_id();
    let mut wa = WordArtData::default();
    wa.text = "CELEBRATE!".into();
    wa.font_size_pt = 28.0;
    doc.pages[0].objects.push(PageObject::new(wa_id, "Cover WordArt", Rect::from_inches(0.5, 1.8, 3.25, 1.2), ObjectKind::WordArt(wa)));

    // Pages 2, 3, 4
    doc.insert_page(1, None);
    doc.insert_page(2, None);
    doc.insert_page(3, None);
    let _inside = doc.add_text_box(2, Rect::from_inches(0.5, 1.8, 3.25, 2.0), "Wishing you warmth, joy, and wonderful moments all year long!");
    let _back = doc.add_text_box(3, Rect::from_inches(0.75, 4.4, 2.75, 0.7), format!("Created with MyPublisher\n{}", biz.organization));
    doc
}

fn build_postcard(cs: ColorScheme, fs: FontScheme, biz: BusinessInfoSet) -> Publication {
    let ps = PageSetup {
        preset_name: "Postcard (6 × 4 in)".into(),
        width: Emu::from_inches(6.0),
        height: Emu::from_inches(4.0),
        margins: mypub_model::Margins::uniform(Emu::from_inches(0.25)),
        bleed: Emu::from_inches(0.125),
        orientation: Orientation::Landscape,
        layout_type: LayoutType::MultipleCopiesPerSheet,
        sheet_width: Emu::from_inches(8.5),
        sheet_height: Emu::from_inches(11.0),
    };
    let mut doc = Publication::new_blank("Promotional Postcard", ps);
    doc.color_scheme = cs;
    doc.font_scheme = fs;
    doc.business_info = biz.clone();

    let bg = doc.alloc_object_id();
    let mut sd = ShapeData::new(ShapeKind::Rectangle);
    sd.fill = FillStyle::Solid(Color::scheme(SchemeColorSlot::Main));
    doc.pages[0].objects.push(PageObject::new(bg, "Front Banner", Rect::from_inches(0.0, 0.0, 6.0, 1.4), ObjectKind::Shape(sd)));
    let _t = doc.add_text_box(0, Rect::from_inches(0.35, 1.6, 5.3, 2.0), "Exclusive Offer for «FirstName»!\nEnjoy «Offer» when you visit us this month.");

    // Back side with Mail Merge Address Block
    doc.insert_page(1, None);
    let _ret = doc.add_text_box(1, Rect::from_inches(0.3, 0.3, 2.6, 1.0), format!("{}\n{}", biz.organization, biz.address));
    let _addr = doc.add_text_box(1, Rect::from_inches(3.1, 1.8, 2.6, 1.6), "«AddressBlock»");
    doc
}

fn build_menu(cs: ColorScheme, fs: FontScheme, biz: BusinessInfoSet) -> Publication {
    let mut doc = Publication::new_blank("Bistro Menu", PageSetup::letter());
    doc.color_scheme = cs;
    doc.font_scheme = fs;
    doc.business_info = biz;
    doc.pages[0].background = Some(PageBackground { fill: FillStyle::Solid(Color::rgb(252, 249, 242)) });

    let border = doc.alloc_object_id();
    let mut fr = ShapeData::new(ShapeKind::Frame);
    fr.fill = FillStyle::Solid(Color::scheme(SchemeColorSlot::Main));
    fr.adjustments = vec![0.03];
    doc.pages[0].objects.push(PageObject::new(border, "Menu Border", Rect::from_inches(0.4, 0.4, 7.7, 10.2), ObjectKind::Shape(fr)));

    let title = doc.add_text_box(0, Rect::from_inches(1.0, 0.85, 6.5, 0.9), "SEASONAL BISTRO MENU");
    if let Some((_, o)) = doc.find_object(title) {
        if let ObjectKind::TextBox(t) = &o.kind {
            if let Some(st) = doc.get_story_mut(t.story_id) {
                st.paragraphs[0].style_name = "Title".into();
                st.paragraphs[0].align = Some(TextAlign::Center);
            }
        }
    }
    let _left = doc.add_text_box(0, Rect::from_inches(0.9, 2.0, 3.2, 7.8), "STARTERS\nHeirloom Tomato Bisque — $9\nArtisan Burrata & Fig — $13\nCrispy Calamari — $14\n\nSALADS\nHarvest Kale Caesar — $12\nRoasted Beet & Goat Cheese — $13");
    let _right = doc.add_text_box(0, Rect::from_inches(4.4, 2.0, 3.2, 7.8), "MAIN COURSES\nPan-Seared Wild Salmon — $28\nHerb-Crusted Chicken — $24\nWild Mushroom Risotto — $22\n\nDESSERTS\nCrème Brûlée — $10\nWarm Chocolate Tart — $11");
    doc
}

fn build_certificate(cs: ColorScheme, fs: FontScheme, biz: BusinessInfoSet) -> Publication {
    let mut ps = PageSetup::letter();
    ps.preset_name = "Certificate (11 × 8.5 in)".into();
    ps.set_orientation(Orientation::Landscape);
    let mut doc = Publication::new_blank("Certificate of Achievement", ps);
    doc.color_scheme = cs;
    doc.font_scheme = fs;
    doc.business_info = biz.clone();

    let border = doc.alloc_object_id();
    let mut fr = ShapeData::new(ShapeKind::Frame);
    fr.fill = FillStyle::Solid(Color::scheme(SchemeColorSlot::Main));
    fr.stroke = StrokeStyle::solid(Color::scheme(SchemeColorSlot::Accent5), 2.5);
    fr.adjustments = vec![0.04];
    doc.pages[0].objects.push(PageObject::new(border, "Certificate Frame", Rect::from_inches(0.45, 0.45, 10.1, 7.6), ObjectKind::Shape(fr)));

    let body = doc.add_text_box(0, Rect::from_inches(1.2, 1.3, 8.6, 5.2), "");
    set_story_paragraphs(&mut doc, body, vec![
        Paragraph { align: Some(TextAlign::Center), runs: vec![TextRun::styled("CERTIFICATE OF ACHIEVEMENT", 30.0, true, Color::scheme(SchemeColorSlot::Main))], ..Paragraph::with_style("Title", "") },
        Paragraph { align: Some(TextAlign::Center), runs: vec![TextRun::styled("PROUDLY PRESENTED TO", 12.0, false, Color::scheme(SchemeColorSlot::TextDark))], ..Paragraph::with_style("Normal", "") },
        Paragraph { align: Some(TextAlign::Center), runs: vec![TextRun::styled("«FirstName» «LastName»", 26.0, true, Color::scheme(SchemeColorSlot::Accent1))], ..Paragraph::with_style("Normal", "") },
        Paragraph { align: Some(TextAlign::Center), runs: vec![TextRun::styled(format!("In recognition of outstanding dedication and excellence.\nAwarded by {}", biz.organization), 13.0, false, Color::scheme(SchemeColorSlot::TextDark))], ..Paragraph::with_style("Normal", "") },
    ]);

    let seal = doc.alloc_object_id();
    let mut st = ShapeData::new(ShapeKind::Star24);
    st.fill = FillStyle::Solid(Color::scheme(SchemeColorSlot::Accent5));
    st.label = Some("AWARD".into());
    doc.pages[0].objects.push(PageObject::new(seal, "Gold Seal", Rect::from_inches(4.85, 5.9, 1.3, 1.3), ObjectKind::Shape(st)));
    doc
}

fn build_calendar(cs: ColorScheme, fs: FontScheme, biz: BusinessInfoSet) -> Publication {
    let mut ps = PageSetup::letter();
    ps.preset_name = "Wall Calendar (11 × 8.5 in)".into();
    ps.set_orientation(Orientation::Landscape);
    let mut doc = Publication::new_blank("Monthly Calendar", ps);
    doc.color_scheme = cs;
    doc.font_scheme = fs;
    doc.business_info = biz;

    let pic_id = doc.alloc_object_id();
    let mut pic = PictureData::default();
    pic.border = StrokeStyle::solid(Color::scheme(SchemeColorSlot::Main), 1.5);
    pic.caption = Some("Monthly Feature Photograph".into());
    doc.pages[0].objects.push(PageObject::new(pic_id, "Calendar Photo", Rect::from_inches(0.5, 0.5, 10.0, 2.7), ObjectKind::Picture(pic)));
    insert_calendar(&mut doc, 0, 2026, 12, false, Rect::from_inches(0.5, 3.4, 10.0, 4.6));
    doc
}

fn build_catalog(cs: ColorScheme, fs: FontScheme, biz: BusinessInfoSet) -> Publication {
    let mut doc = Publication::new_blank("Product Catalog", PageSetup::letter());
    doc.color_scheme = cs;
    doc.font_scheme = fs;
    doc.business_info = biz.clone();

    let hdr = doc.add_text_box(0, Rect::from_inches(0.5, 0.5, 7.5, 0.7), format!("{} — PRODUCT CATALOG", biz.organization.to_uppercase()));
    if let Some((_, o)) = doc.find_object(hdr) {
        if let ObjectKind::TextBox(t) = &o.kind {
            if let Some(st) = doc.get_story_mut(t.story_id) {
                st.paragraphs[0].style_name = "Title".into();
            }
        }
    }
    // Repeating Catalog Merge Area (2x3 grid)
    doc.pages[0].catalog_area = Some(Rect::from_inches(0.5, 1.4, 3.6, 2.8));
    doc.pages[0].catalog_cols = 2;
    doc.pages[0].catalog_rows = 3;

    let pic_id = doc.alloc_object_id();
    let mut pic = PictureData::default();
    pic.merge_field = Some("ProductPhoto".into());
    doc.pages[0].objects.push(PageObject::new(pic_id, "Catalog Photo", Rect::from_inches(0.65, 1.55, 3.3, 1.5), ObjectKind::Picture(pic)));
    let _tb = doc.add_text_box(0, Rect::from_inches(0.65, 3.15, 3.3, 0.95), "«Company» — «Offer»\nContact: «Email»");
    doc
}

fn build_invoice(cs: ColorScheme, fs: FontScheme, biz: BusinessInfoSet) -> Publication {
    let mut doc = Publication::new_blank("Invoice", PageSetup::letter());
    doc.color_scheme = cs;
    doc.font_scheme = fs;
    doc.business_info = biz.clone();

    let _h = doc.add_text_box(0, Rect::from_inches(0.5, 0.5, 4.5, 1.3), format!("{}\n{}\n{}\n{}", biz.organization, biz.address, biz.phone, biz.email));
    let inv = doc.add_text_box(0, Rect::from_inches(5.3, 0.5, 2.7, 1.1), "INVOICE #1042\nDate: Dec 24, 2026\nTerms: Net 30");
    if let Some((_, o)) = doc.find_object(inv) {
        if let ObjectKind::TextBox(t) = &o.kind {
            if let Some(st) = doc.get_story_mut(t.story_id) {
                st.paragraphs[0].style_name = "Heading 1".into();
                st.paragraphs[0].align = Some(TextAlign::Right);
            }
        }
    }
    let tbl_id = doc.alloc_object_id();
    let mut tbl = TableData::new(5, 4, Emu::from_inches(7.5), Emu::from_inches(3.0));
    tbl.cells[0][0].text = "Description".into();
    tbl.cells[0][1].text = "Qty".into();
    tbl.cells[0][2].text = "Unit Price".into();
    tbl.cells[0][3].text = "Amount".into();
    let items = [
        ("Layout & Typography Design", "1", "$450.00", "$450.00"),
        ("CMYK Commercial Prepress", "1", "$150.00", "$150.00"),
        ("Brochure Print Run (500 copies)", "500", "$0.65", "$325.00"),
        ("TOTAL DUE", "", "", "$925.00"),
    ];
    for (i, row) in items.iter().enumerate() {
        tbl.cells[i + 1][0].text = row.0.into();
        tbl.cells[i + 1][1].text = row.1.into();
        tbl.cells[i + 1][2].text = row.2.into();
        tbl.cells[i + 1][3].text = row.3.into();
        if i == 3 {
            tbl.cells[i + 1][0].bold = true;
            tbl.cells[i + 1][3].bold = true;
        }
    }
    doc.pages[0].objects.push(PageObject::new(tbl_id, "Invoice Table", Rect::from_inches(0.5, 2.3, 7.5, 3.0), ObjectKind::Table(tbl)));
    doc
}

fn build_booklet(cs: ColorScheme, fs: FontScheme, biz: BusinessInfoSet) -> Publication {
    let ps = PageSetup {
        preset_name: "Half-Letter Booklet (5.5 × 8.5 in)".into(),
        width: Emu::from_inches(5.5),
        height: Emu::from_inches(8.5),
        margins: mypub_model::Margins::uniform(Emu::from_inches(0.4)),
        bleed: Emu::from_inches(0.125),
        orientation: Orientation::Portrait,
        layout_type: LayoutType::BookletSideFold,
        sheet_width: Emu::from_inches(11.0),
        sheet_height: Emu::from_inches(8.5),
    };
    let mut doc = Publication::new_blank("Program Booklet", ps);
    doc.color_scheme = cs;
    doc.font_scheme = fs;
    doc.business_info = biz.clone();
    doc.print_settings.imposition = LayoutType::BookletSideFold;
    doc.view.two_page_spread = true;

    let _cover = doc.add_text_box(0, Rect::from_inches(0.5, 2.5, 4.5, 2.5), format!("{}\nPROGRAM GUIDE\n{}", biz.organization.to_uppercase(), biz.tagline));
    doc.insert_page(1, None);
    doc.insert_page(2, None);
    doc.insert_page(3, None);
    let _p2 = doc.add_text_box(1, Rect::from_inches(0.45, 0.6, 4.6, 7.2), "Welcome Message\nUse Two-Page Spread view to design facing pages together. When exporting PDF, MyPublisher automatically reorders pages into saddle-stitch booklet sheets [4,1] and [2,3]!");
    let _p3 = doc.add_text_box(2, Rect::from_inches(0.45, 0.6, 4.6, 7.2), "Schedule & Notes\nAdd tables, photos, or Building Blocks to complete your inside spread.");
    let _p4 = doc.add_text_box(3, Rect::from_inches(0.5, 6.2, 4.5, 1.5), format!("Back Cover\n{}\n{}", biz.organization, biz.website));
    doc
}

fn set_story_paragraphs(doc: &mut Publication, tb_id: mypub_model::ObjectId, paras: Vec<Paragraph>) {
    if let Some((_, o)) = doc.find_object(tb_id) {
        if let ObjectKind::TextBox(tb) = &o.kind {
            if let Some(st) = doc.get_story_mut(tb.story_id) {
                st.paragraphs = paras;
            }
        }
    }
}
