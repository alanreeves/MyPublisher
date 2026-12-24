use mypub_model::{Emu, LayoutType, Margins, Orientation, PageSetup};

#[derive(Debug, Clone)]
pub struct PageSizePreset {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub dimensions_label: &'static str,
    pub setup: PageSetup,
}

pub fn built_in_page_sizes() -> Vec<PageSizePreset> {
    vec![
        PageSizePreset {
            id: "letter-portrait",
            name: "Letter (Portrait)",
            category: "Standard",
            dimensions_label: "8.5 × 11 in",
            setup: PageSetup::letter(),
        },
        PageSizePreset {
            id: "letter-landscape",
            name: "Letter (Landscape)",
            category: "Standard",
            dimensions_label: "11 × 8.5 in",
            setup: {
                let mut s = PageSetup::letter();
                s.preset_name = "Letter Landscape (11 × 8.5 in)".into();
                s.set_orientation(Orientation::Landscape);
                s
            },
        },
        PageSizePreset {
            id: "a4-portrait",
            name: "A4 (Portrait)",
            category: "Standard",
            dimensions_label: "210 × 297 mm",
            setup: PageSetup::a4(),
        },
        PageSizePreset {
            id: "a4-landscape",
            name: "A4 (Landscape)",
            category: "Standard",
            dimensions_label: "297 × 210 mm",
            setup: {
                let mut s = PageSetup::a4();
                s.preset_name = "A4 Landscape (297 × 210 mm)".into();
                s.set_orientation(Orientation::Landscape);
                s
            },
        },
        PageSizePreset {
            id: "legal",
            name: "Legal",
            category: "Standard",
            dimensions_label: "8.5 × 14 in",
            setup: PageSetup {
                preset_name: "Legal (8.5 × 14 in)".into(),
                width: Emu::from_inches(8.5),
                height: Emu::from_inches(14.0),
                margins: Margins::uniform(Emu::from_inches(0.5)),
                bleed: Emu::from_inches(0.125),
                orientation: Orientation::Portrait,
                layout_type: LayoutType::OnePagePerSheet,
                sheet_width: Emu::from_inches(8.5),
                sheet_height: Emu::from_inches(14.0),
            },
        },
        PageSizePreset {
            id: "tabloid",
            name: "Tabloid / Ledger",
            category: "Standard",
            dimensions_label: "11 × 17 in",
            setup: PageSetup {
                preset_name: "Tabloid (11 × 17 in)".into(),
                width: Emu::from_inches(11.0),
                height: Emu::from_inches(17.0),
                margins: Margins::uniform(Emu::from_inches(0.5)),
                bleed: Emu::from_inches(0.125),
                orientation: Orientation::Portrait,
                layout_type: LayoutType::OnePagePerSheet,
                sheet_width: Emu::from_inches(11.0),
                sheet_height: Emu::from_inches(17.0),
            },
        },
        PageSizePreset {
            id: "a5",
            name: "A5 Flyer",
            category: "Standard",
            dimensions_label: "148 × 210 mm",
            setup: PageSetup {
                preset_name: "A5 (148 × 210 mm)".into(),
                width: Emu::from_mm(148.0),
                height: Emu::from_mm(210.0),
                margins: Margins::uniform(Emu::from_mm(10.0)),
                bleed: Emu::from_mm(3.0),
                orientation: Orientation::Portrait,
                layout_type: LayoutType::OnePagePerSheet,
                sheet_width: Emu::from_mm(148.0),
                sheet_height: Emu::from_mm(210.0),
            },
        },
        PageSizePreset {
            id: "booklet-half-letter",
            name: "Booklet (Half-Letter Side-Fold)",
            category: "Folded & Booklets",
            dimensions_label: "5.5 × 8.5 in",
            setup: PageSetup {
                preset_name: "Half-Letter Booklet (5.5 × 8.5 in)".into(),
                width: Emu::from_inches(5.5),
                height: Emu::from_inches(8.5),
                margins: Margins::uniform(Emu::from_inches(0.4)),
                bleed: Emu::from_inches(0.125),
                orientation: Orientation::Portrait,
                layout_type: LayoutType::BookletSideFold,
                sheet_width: Emu::from_inches(11.0),
                sheet_height: Emu::from_inches(8.5),
            },
        },
        PageSizePreset {
            id: "greeting-quarter",
            name: "Greeting Card (Quarter-Fold)",
            category: "Folded & Booklets",
            dimensions_label: "4.25 × 5.5 in",
            setup: PageSetup {
                preset_name: "Quarter-Fold Card (4.25 × 5.5 in)".into(),
                width: Emu::from_inches(4.25),
                height: Emu::from_inches(5.5),
                margins: Margins::uniform(Emu::from_inches(0.35)),
                bleed: Emu::from_inches(0.125),
                orientation: Orientation::Portrait,
                layout_type: LayoutType::QuarterFoldCard,
                sheet_width: Emu::from_inches(8.5),
                sheet_height: Emu::from_inches(11.0),
            },
        },
        PageSizePreset {
            id: "business-card-us",
            name: "Business Card (US 10-up)",
            category: "Cards & Mailers",
            dimensions_label: "3.5 × 2 in",
            setup: PageSetup {
                preset_name: "US Business Card (3.5 × 2 in)".into(),
                width: Emu::from_inches(3.5),
                height: Emu::from_inches(2.0),
                margins: Margins::uniform(Emu::from_inches(0.15)),
                bleed: Emu::from_inches(0.125),
                orientation: Orientation::Landscape,
                layout_type: LayoutType::MultipleCopiesPerSheet,
                sheet_width: Emu::from_inches(8.5),
                sheet_height: Emu::from_inches(11.0),
            },
        },
        PageSizePreset {
            id: "business-card-eu",
            name: "Business Card (European)",
            category: "Cards & Mailers",
            dimensions_label: "85 × 55 mm",
            setup: PageSetup {
                preset_name: "EU Business Card (85 × 55 mm)".into(),
                width: Emu::from_mm(85.0),
                height: Emu::from_mm(55.0),
                margins: Margins::uniform(Emu::from_mm(4.0)),
                bleed: Emu::from_mm(3.0),
                orientation: Orientation::Landscape,
                layout_type: LayoutType::MultipleCopiesPerSheet,
                sheet_width: Emu::from_mm(210.0),
                sheet_height: Emu::from_mm(297.0),
            },
        },
        PageSizePreset {
            id: "postcard-6x4",
            name: "Postcard (6 × 4 in)",
            category: "Cards & Mailers",
            dimensions_label: "6 × 4 in",
            setup: PageSetup {
                preset_name: "Postcard (6 × 4 in)".into(),
                width: Emu::from_inches(6.0),
                height: Emu::from_inches(4.0),
                margins: Margins::uniform(Emu::from_inches(0.25)),
                bleed: Emu::from_inches(0.125),
                orientation: Orientation::Landscape,
                layout_type: LayoutType::MultipleCopiesPerSheet,
                sheet_width: Emu::from_inches(8.5),
                sheet_height: Emu::from_inches(11.0),
            },
        },
        PageSizePreset {
            id: "poster-18x24",
            name: "Tiled Poster (18 × 24 in)",
            category: "Posters & Banners",
            dimensions_label: "18 × 24 in",
            setup: PageSetup {
                preset_name: "Poster (18 × 24 in)".into(),
                width: Emu::from_inches(18.0),
                height: Emu::from_inches(24.0),
                margins: Margins::uniform(Emu::from_inches(0.75)),
                bleed: Emu::from_inches(0.25),
                orientation: Orientation::Portrait,
                layout_type: LayoutType::TiledPoster,
                sheet_width: Emu::from_inches(8.5),
                sheet_height: Emu::from_inches(11.0),
            },
        },
    ]
}
