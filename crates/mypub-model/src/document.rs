use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use crate::{
    AssetId, Color, ColorMode, ColorScheme, Emu, FillStyle, FontScheme, Margins, MasterId,
    ObjectId, ObjectKind, PageId, PageObject, Rect, Story, StoryId, TextBoxData, TextStyle, Unit,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Orientation {
    Portrait,
    Landscape,
}

impl Default for Orientation {
    fn default() -> Self { Orientation::Portrait }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayoutType {
    OnePagePerSheet,
    BookletSideFold,
    BookletTopFold,
    QuarterFoldCard,
    TentCard,
    MultipleCopiesPerSheet,
    TiledPoster,
}

impl Default for LayoutType {
    fn default() -> Self { LayoutType::OnePagePerSheet }
}

impl LayoutType {
    pub fn label(self) -> &'static str {
        match self {
            LayoutType::OnePagePerSheet => "One Page Per Sheet",
            LayoutType::BookletSideFold => "Booklet (Side-Fold)",
            LayoutType::BookletTopFold => "Booklet (Top-Fold)",
            LayoutType::QuarterFoldCard => "Quarter-Fold Greeting Card",
            LayoutType::TentCard => "Top-Fold Tent Card",
            LayoutType::MultipleCopiesPerSheet => "Multiple Copies Per Sheet (N-up)",
            LayoutType::TiledPoster => "Tiled Poster / Banner",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageSetup {
    pub preset_name: String,
    pub width: Emu,
    pub height: Emu,
    pub margins: Margins,
    pub bleed: Emu,
    pub orientation: Orientation,
    pub layout_type: LayoutType,
    pub sheet_width: Emu,
    pub sheet_height: Emu,
}

impl Default for PageSetup {
    fn default() -> Self {
        Self::letter()
    }
}

impl PageSetup {
    pub fn letter() -> Self {
        Self {
            preset_name: "Letter (8.5 × 11 in)".into(),
            width: Emu::from_inches(8.5),
            height: Emu::from_inches(11.0),
            margins: Margins::uniform(Emu::from_inches(0.5)),
            bleed: Emu::from_inches(0.125),
            orientation: Orientation::Portrait,
            layout_type: LayoutType::OnePagePerSheet,
            sheet_width: Emu::from_inches(8.5),
            sheet_height: Emu::from_inches(11.0),
        }
    }

    pub fn a4() -> Self {
        Self {
            preset_name: "A4 (210 × 297 mm)".into(),
            width: Emu::from_mm(210.0),
            height: Emu::from_mm(297.0),
            margins: Margins::uniform(Emu::from_mm(12.7)),
            bleed: Emu::from_mm(3.0),
            orientation: Orientation::Portrait,
            layout_type: LayoutType::OnePagePerSheet,
            sheet_width: Emu::from_mm(210.0),
            sheet_height: Emu::from_mm(297.0),
        }
    }

    pub fn set_orientation(&mut self, orient: Orientation) {
        if self.orientation != orient {
            std::mem::swap(&mut self.width, &mut self.height);
            self.orientation = orient;
        }
    }

    pub fn content_rect(&self) -> Rect {
        Rect::new(
            self.margins.left,
            self.margins.top,
            self.width - self.margins.left - self.margins.right,
            self.height - self.margins.top - self.margins.bottom,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuideSet {
    pub columns: u8,
    pub rows: u8,
    pub col_gutter: Emu,
    pub row_gutter: Emu,
    pub h_ruler_guides: Vec<Emu>,
    pub v_ruler_guides: Vec<Emu>,
    pub baseline_spacing_pt: f32,
    pub baseline_offset_pt: f32,
}

impl Default for GuideSet {
    fn default() -> Self {
        Self {
            columns: 1,
            rows: 1,
            col_gutter: Emu::from_inches(0.25),
            row_gutter: Emu::from_inches(0.25),
            h_ruler_guides: Vec::new(),
            v_ruler_guides: Vec::new(),
            baseline_spacing_pt: 14.0,
            baseline_offset_pt: 36.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageBackground {
    pub fill: FillStyle,
}

impl Default for PageBackground {
    fn default() -> Self {
        Self {
            fill: FillStyle::Solid(Color::rgb(255, 255, 255)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MasterPage {
    pub id: MasterId,
    pub name: String,
    pub facing: bool,
    pub header_text: String,
    pub footer_text: String,
    pub show_header_footer: bool,
    pub show_page_number: bool,
    pub background: PageBackground,
    pub objects: Vec<PageObject>,
}

impl MasterPage {
    pub fn default_master(id: MasterId) -> Self {
        Self {
            id,
            name: "Master A".into(),
            facing: false,
            header_text: String::new(),
            footer_text: "Page #".into(),
            show_header_footer: false,
            show_page_number: true,
            background: PageBackground::default(),
            objects: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub id: PageId,
    pub name: String,
    pub master_id: Option<MasterId>,
    pub ignore_master: bool,
    pub background: Option<PageBackground>,
    pub objects: Vec<PageObject>,
    /// Optional Catalog Merge repeating area rect (in page EMU coordinates).
    pub catalog_area: Option<Rect>,
    pub catalog_cols: u8,
    pub catalog_rows: u8,
}

impl Page {
    pub fn new(id: PageId, name: impl Into<String>, master_id: Option<MasterId>) -> Self {
        Self {
            id,
            name: name.into(),
            master_id,
            ignore_master: false,
            background: None,
            objects: Vec::new(),
            catalog_area: None,
            catalog_cols: 2,
            catalog_rows: 3,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MediaAsset {
    pub id: AssetId,
    pub name: String,
    pub mime: String,
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub is_cmyk: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BusinessInfoSet {
    pub set_name: String,
    pub individual_name: String,
    pub job_title: String,
    pub organization: String,
    pub address: String,
    pub phone: String,
    pub email: String,
    pub website: String,
    pub tagline: String,
    pub logo_asset_id: Option<AssetId>,
}

impl Default for BusinessInfoSet {
    fn default() -> Self {
        Self {
            set_name: "Primary Business".into(),
            individual_name: "Alex Morgan".into(),
            job_title: "Creative Director".into(),
            organization: "Northwind Publishing Co.".into(),
            address: "100 Harbor Way, Suite 400, Seattle, WA 98101".into(),
            phone: "(555) 014-8920".into(),
            email: "hello@northwindpub.example".into(),
            website: "www.northwindpub.example".into(),
            tagline: "Crafting ideas that leap off the page.".into(),
            logo_asset_id: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MailMergeRecord {
    pub included: bool,
    pub fields: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MailMergeData {
    pub source_name: String,
    pub columns: Vec<String>,
    pub records: Vec<MailMergeRecord>,
    pub preview_enabled: bool,
    pub preview_index: usize,
}

impl MailMergeData {
    pub fn sample() -> Self {
        let cols = vec![
            "FirstName".into(),
            "LastName".into(),
            "Company".into(),
            "Address".into(),
            "City".into(),
            "State".into(),
            "PostalCode".into(),
            "Email".into(),
            "Offer".into(),
        ];
        let rows = [
            ("Jordan", "Lee", "Cascade Books", "412 Pine St", "Portland", "OR", "97204", "jordan@cascade.example", "20% Off Fall Catalog"),
            ("Maya", "Patel", "Harbor Design", "88 Bay Ave", "Seattle", "WA", "98101", "maya@harbor.example", "Free Express Shipping"),
            ("Liam", "O'Connor", "Summit Press", "1902 Ridge Rd", "Denver", "CO", "80202", "liam@summit.example", "VIP Preview Pass"),
        ];
        let records = rows
            .iter()
            .map(|r| {
                let mut m = BTreeMap::new();
                m.insert("FirstName".into(), r.0.into());
                m.insert("LastName".into(), r.1.into());
                m.insert("Company".into(), r.2.into());
                m.insert("Address".into(), r.3.into());
                m.insert("City".into(), r.4.into());
                m.insert("State".into(), r.5.into());
                m.insert("PostalCode".into(), r.6.into());
                m.insert("Email".into(), r.7.into());
                m.insert("Offer".into(), r.8.into());
                MailMergeRecord { included: true, fields: m }
            })
            .collect();
        Self {
            source_name: "Sample Recipients".into(),
            columns: cols,
            records,
            preview_enabled: false,
            preview_index: 0,
        }
    }

    pub fn active_record(&self) -> Option<&MailMergeRecord> {
        let included: Vec<&MailMergeRecord> = self.records.iter().filter(|r| r.included).collect();
        if included.is_empty() {
            None
        } else {
            Some(included[self.preview_index % included.len()])
        }
    }

    pub fn included_count(&self) -> usize {
        self.records.iter().filter(|r| r.included).count()
    }

    /// Substitutes `«FieldName»` tokens with the given record's values.
    pub fn resolve_text(text: &str, record: &MailMergeRecord) -> String {
        let mut out = text.to_string();
        for (k, v) in &record.fields {
            let token = format!("«{}»", k);
            out = out.replace(&token, v);
        }
        // Standard AddressBlock & GreetingLine shortcuts
        let first = record.fields.get("FirstName").cloned().unwrap_or_default();
        let last = record.fields.get("LastName").cloned().unwrap_or_default();
        let company = record.fields.get("Company").cloned().unwrap_or_default();
        let addr = record.fields.get("Address").cloned().unwrap_or_default();
        let city = record.fields.get("City").cloned().unwrap_or_default();
        let state = record.fields.get("State").cloned().unwrap_or_default();
        let zip = record.fields.get("PostalCode").cloned().unwrap_or_default();
        let address_block = format!("{} {}\n{}\n{}\n{}, {} {}", first, last, company, addr, city, state, zip);
        out = out.replace("«AddressBlock»", address_block.trim());
        let greeting = format!("Dear {} {},", first, last);
        out = out.replace("«GreetingLine»", &greeting);
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrintSettings {
    pub color_mode: ColorMode,
    pub imposition: LayoutType,
    pub include_bleed: bool,
    pub crop_marks: bool,
    pub bleed_marks: bool,
    pub registration_marks: bool,
    pub color_bars: bool,
    pub page_info: bool,
    pub target_dpi: u32,
}

impl Default for PrintSettings {
    fn default() -> Self {
        Self {
            color_mode: ColorMode::Rgb,
            imposition: LayoutType::OnePagePerSheet,
            include_bleed: false,
            crop_marks: false,
            bleed_marks: false,
            registration_marks: false,
            color_bars: false,
            page_info: false,
            target_dpi: 300,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ViewSettings {
    pub unit: Unit,
    pub two_page_spread: bool,
    pub master_page_view: bool,
    pub show_boundaries: bool,
    pub show_guides: bool,
    pub show_fields: bool,
    pub show_rulers: bool,
    pub show_page_nav: bool,
    pub show_scratch_area: bool,
    pub show_baselines: bool,
    pub show_non_printing: bool,
    pub snap_to_guides: bool,
    pub snap_to_objects: bool,
    pub zoom: f64, // 0.1..=4.0
}

impl Default for ViewSettings {
    fn default() -> Self {
        Self {
            unit: Unit::Inches,
            two_page_spread: false,
            master_page_view: false,
            show_boundaries: true,
            show_guides: true,
            show_fields: true,
            show_rulers: true,
            show_page_nav: true,
            show_scratch_area: true,
            show_baselines: false,
            show_non_printing: false,
            snap_to_guides: true,
            snap_to_objects: true,
            zoom: 0.78,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Publication {
    pub schema_version: u32,
    pub title: String,
    pub author: String,
    pub page_setup: PageSetup,
    pub guides: GuideSet,
    pub color_scheme: ColorScheme,
    pub font_scheme: FontScheme,
    pub styles: Vec<TextStyle>,
    pub masters: Vec<MasterPage>,
    pub pages: Vec<Page>,
    pub stories: BTreeMap<u64, Story>,
    pub assets: BTreeMap<u64, MediaAsset>,
    pub business_info: BusinessInfoSet,
    pub mail_merge: MailMergeData,
    pub print_settings: PrintSettings,
    pub view: ViewSettings,
    pub next_id_counter: u64,
}

impl Default for Publication {
    fn default() -> Self {
        Self::new_blank("Publication1", PageSetup::letter())
    }
}

impl Publication {
    pub fn new_blank(title: impl Into<String>, page_setup: PageSetup) -> Self {
        let master_id = MasterId(1);
        let page_id = PageId(2);
        Self {
            schema_version: 1,
            title: title.into(),
            author: String::new(),
            page_setup,
            guides: GuideSet::default(),
            color_scheme: ColorScheme::default(),
            font_scheme: FontScheme::default(),
            styles: TextStyle::built_in_styles(),
            masters: vec![MasterPage::default_master(master_id)],
            pages: vec![Page::new(page_id, "Page 1", Some(master_id))],
            stories: BTreeMap::new(),
            assets: BTreeMap::new(),
            business_info: BusinessInfoSet::default(),
            mail_merge: MailMergeData::sample(),
            print_settings: PrintSettings::default(),
            view: ViewSettings::default(),
            next_id_counter: 10,
        }
    }

    pub fn alloc_id(&mut self) -> u64 {
        let id = self.next_id_counter;
        self.next_id_counter += 1;
        id
    }

    pub fn alloc_object_id(&mut self) -> ObjectId { ObjectId(self.alloc_id()) }
    pub fn alloc_page_id(&mut self) -> PageId { PageId(self.alloc_id()) }
    pub fn alloc_master_id(&mut self) -> MasterId { MasterId(self.alloc_id()) }
    pub fn alloc_story_id(&mut self) -> StoryId { StoryId(self.alloc_id()) }
    pub fn alloc_asset_id(&mut self) -> AssetId { AssetId(self.alloc_id()) }

    pub fn get_style(&self, name: &str) -> TextStyle {
        self.styles
            .iter()
            .find(|s| s.name == name)
            .cloned()
            .unwrap_or_default()
    }

    pub fn get_story(&self, id: StoryId) -> Option<&Story> {
        self.stories.get(&id.0)
    }

    pub fn get_story_mut(&mut self, id: StoryId) -> Option<&mut Story> {
        self.stories.get_mut(&id.0)
    }

    pub fn get_asset(&self, id: AssetId) -> Option<&MediaAsset> {
        self.assets.get(&id.0)
    }

    pub fn add_asset(&mut self, name: impl Into<String>, mime: impl Into<String>, bytes: Vec<u8>, width: u32, height: u32) -> AssetId {
        let id = self.alloc_asset_id();
        self.assets.insert(
            id.0,
            MediaAsset {
                id,
                name: name.into(),
                mime: mime.into(),
                bytes,
                width,
                height,
                is_cmyk: false,
            },
        );
        id
    }

    pub fn add_text_box(&mut self, page_index: usize, bounds: Rect, text: impl Into<String>) -> ObjectId {
        let obj_id = self.alloc_object_id();
        let story_id = self.alloc_story_id();
        let story = Story::new(story_id, obj_id, text);
        self.stories.insert(story_id.0, story);
        let obj = PageObject::new(
            obj_id,
            format!("Text Box {}", obj_id.0),
            bounds,
            ObjectKind::TextBox(TextBoxData::new(story_id)),
        );
        if let Some(page) = self.pages.get_mut(page_index) {
            page.objects.push(obj);
        }
        obj_id
    }

    pub fn link_text_boxes(&mut self, source_id: ObjectId, target_id: ObjectId) -> bool {
        if source_id == target_id {
            return false;
        }
        let source_story_id = match self.find_object(source_id).map(|(_, o)| &o.kind) {
            Some(ObjectKind::TextBox(tb)) => tb.story_id,
            _ => return false,
        };
        let target_old_story = match self.find_object(target_id).map(|(_, o)| &o.kind) {
            Some(ObjectKind::TextBox(tb)) => tb.story_id,
            _ => return false,
        };
        if source_story_id == target_old_story {
            return false;
        }
        // Merge any existing target text into source story
        if let Some(old_story) = self.stories.remove(&target_old_story.0) {
            let old_text = old_story.plain_text();
            if !old_text.trim().is_empty() {
                if let Some(src) = self.stories.get_mut(&source_story_id.0) {
                    src.paragraphs.extend(old_story.paragraphs);
                }
            }
        }
        // Point target TextBox to source_story_id
        if let Some((_, obj)) = self.find_object_mut(target_id) {
            if let ObjectKind::TextBox(ref mut tb) = obj.kind {
                tb.story_id = source_story_id;
            }
        }
        if let Some(story) = self.stories.get_mut(&source_story_id.0) {
            if !story.linked_frames.contains(&target_id) {
                story.linked_frames.push(target_id);
            }
        }
        true
    }

    pub fn break_forward_link(&mut self, frame_id: ObjectId) -> bool {
        let story_id = match self.find_object(frame_id).map(|(_, o)| &o.kind) {
            Some(ObjectKind::TextBox(tb)) => tb.story_id,
            _ => return false,
        };
        let detached: Vec<ObjectId> = {
            let Some(story) = self.stories.get_mut(&story_id.0) else {
                return false;
            };
            let Some(pos) = story.linked_frames.iter().position(|id| *id == frame_id) else {
                return false;
            };
            if pos + 1 >= story.linked_frames.len() {
                return false;
            }
            story.linked_frames.split_off(pos + 1)
        };
        for d_id in detached {
            let new_sid = self.alloc_story_id();
            self.stories.insert(new_sid.0, Story::new(new_sid, d_id, ""));
            if let Some((_, obj)) = self.find_object_mut(d_id) {
                if let ObjectKind::TextBox(ref mut tb) = obj.kind {
                    tb.story_id = new_sid;
                }
            }
        }
        true
    }

    pub fn find_object(&self, id: ObjectId) -> Option<(usize, &PageObject)> {
        for (p_idx, page) in self.pages.iter().enumerate() {
            if let Some(obj) = page.objects.iter().find(|o| o.id == id) {
                return Some((p_idx, obj));
            }
        }
        None
    }

    pub fn find_object_mut(&mut self, id: ObjectId) -> Option<(usize, &mut PageObject)> {
        for (p_idx, page) in self.pages.iter_mut().enumerate() {
            if let Some(obj) = page.objects.iter_mut().find(|o| o.id == id) {
                return Some((p_idx, obj));
            }
        }
        None
    }

    pub fn master_for_page(&self, page: &Page) -> Option<&MasterPage> {
        if page.ignore_master {
            return None;
        }
        let mid = page.master_id?;
        self.masters.iter().find(|m| m.id == mid)
    }

    pub fn insert_page(&mut self, at_index: usize, duplicate_from: Option<usize>) -> PageId {
        let new_id = self.alloc_page_id();
        let master_id = self.masters.first().map(|m| m.id);
        let idx = at_index.min(self.pages.len());
        let mut page = if let Some(src_idx) = duplicate_from {
            if let Some(src) = self.pages.get(src_idx).cloned() {
                let mut dup = src;
                dup.id = new_id;
                dup.name = format!("Page {}", self.pages.len() + 1);
                // Re-allocate ObjectIds and clone stories so duplicated text boxes are independent
                for obj in &mut dup.objects {
                    let old_id = obj.id;
                    let fresh_id = self.alloc_object_id();
                    obj.id = fresh_id;
                    if let ObjectKind::TextBox(ref mut tb) = obj.kind {
                        if let Some(src_story) = self.stories.get(&tb.story_id.0).cloned() {
                            let new_sid = self.alloc_story_id();
                            let mut cloned = src_story;
                            cloned.id = new_sid;
                            cloned.linked_frames = vec![fresh_id];
                            self.stories.insert(new_sid.0, cloned);
                            tb.story_id = new_sid;
                        }
                    }
                    let _ = old_id;
                }
                dup
            } else {
                Page::new(new_id, format!("Page {}", self.pages.len() + 1), master_id)
            }
        } else {
            Page::new(new_id, format!("Page {}", self.pages.len() + 1), master_id)
        };
        page.name = format!("Page {}", idx + 1);
        self.pages.insert(idx, page);
        new_id
    }

    pub fn delete_page(&mut self, index: usize) -> bool {
        if self.pages.len() <= 1 || index >= self.pages.len() {
            return false;
        }
        self.pages.remove(index);
        true
    }

    pub fn total_word_count(&self) -> usize {
        self.stories.values().map(|s| s.word_count()).sum()
    }
}
