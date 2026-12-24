use serde::{Deserialize, Serialize};
use crate::{Color, Emu, ObjectId, SchemeColorSlot};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FontScheme {
    pub name: String,
    pub heading_font: String,
    pub body_font: String,
}

impl Default for FontScheme {
    fn default() -> Self {
        Self {
            name: "Office".to_string(),
            heading_font: "Calibri Light, Segoe UI, Arial, sans-serif".to_string(),
            body_font: "Calibri, Segoe UI, Arial, sans-serif".to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextAlign {
    Left,
    Center,
    Right,
    Justify,
}

impl Default for TextAlign {
    fn default() -> Self { TextAlign::Left }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerticalAlign {
    Top,
    Middle,
    Bottom,
}

impl Default for VerticalAlign {
    fn default() -> Self { VerticalAlign::Top }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextDirection {
    Horizontal,
    Vertical,
}

impl Default for TextDirection {
    fn default() -> Self { TextDirection::Horizontal }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextFitMode {
    DoNotAutofit,
    BestFit,
    ShrinkOnOverflow,
    GrowToFit,
}

impl Default for TextFitMode {
    fn default() -> Self { TextFitMode::DoNotAutofit }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabAlign {
    Left,
    Center,
    Right,
    Decimal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabLeader {
    None,
    Dots,
    Dashes,
    Underline,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabStop {
    pub position: Emu,
    pub align: TabAlign,
    pub leader: TabLeader,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ListSpec {
    None,
    Bullet { glyph: char },
    Numbered { start: u32 },
}

impl Default for ListSpec {
    fn default() -> Self { ListSpec::None }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DropCapSpec {
    pub lines: u8,
    pub chars: u8,
    pub font_family: Option<String>,
    pub distance: Emu,
    pub color: Option<Color>,
}

impl Default for DropCapSpec {
    fn default() -> Self {
        Self {
            lines: 3,
            chars: 1,
            font_family: None,
            distance: Emu::from_pt(4.0),
            color: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct OpenTypeFeatures {
    pub ligatures: bool,
    pub oldstyle_figures: bool,
    pub small_caps: bool,
    pub swash: bool,
    pub stylistic_set: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextStyle {
    pub name: String,
    pub font_family: String,
    pub font_size_pt: f32,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub subscript: bool,
    pub superscript: bool,
    pub all_caps: bool,
    pub small_caps: bool,
    pub tracking_em: f32,
    pub color: Color,
    pub align: TextAlign,
    pub space_before_pt: f32,
    pub space_after_pt: f32,
    pub line_spacing: f32, // 1.0 = single, 1.15 = default, 1.5, 2.0
    pub first_line_indent: Emu,
    pub left_indent: Emu,
    pub right_indent: Emu,
    pub snap_to_baseline: bool,
    pub hyphenate: bool,
    pub opentype: OpenTypeFeatures,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            name: "Normal".to_string(),
            font_family: "Calibri".to_string(),
            font_size_pt: 11.0,
            bold: false,
            italic: false,
            underline: false,
            strikethrough: false,
            subscript: false,
            superscript: false,
            all_caps: false,
            small_caps: false,
            tracking_em: 0.0,
            color: Color::scheme(SchemeColorSlot::TextDark),
            align: TextAlign::Left,
            space_before_pt: 0.0,
            space_after_pt: 6.0,
            line_spacing: 1.18,
            first_line_indent: Emu::ZERO,
            left_indent: Emu::ZERO,
            right_indent: Emu::ZERO,
            snap_to_baseline: false,
            hyphenate: false,
            opentype: OpenTypeFeatures::default(),
        }
    }
}

impl TextStyle {
    pub fn built_in_styles() -> Vec<TextStyle> {
        let normal = TextStyle::default();
        let mut h1 = TextStyle::default();
        h1.name = "Heading 1".into();
        h1.font_size_pt = 22.0;
        h1.bold = true;
        h1.color = Color::scheme(SchemeColorSlot::Main);
        h1.space_before_pt = 8.0;
        h1.space_after_pt = 6.0;

        let mut h2 = TextStyle::default();
        h2.name = "Heading 2".into();
        h2.font_size_pt = 16.0;
        h2.bold = true;
        h2.color = Color::scheme(SchemeColorSlot::Accent1);
        h2.space_before_pt = 6.0;
        h2.space_after_pt = 4.0;

        let mut title = TextStyle::default();
        title.name = "Title".into();
        title.font_size_pt = 28.0;
        title.bold = true;
        title.color = Color::scheme(SchemeColorSlot::Main);
        title.space_after_pt = 10.0;

        let mut subtitle = TextStyle::default();
        subtitle.name = "Subtitle".into();
        subtitle.font_size_pt = 14.0;
        subtitle.italic = true;
        subtitle.color = Color::scheme(SchemeColorSlot::Accent2);

        let mut quote = TextStyle::default();
        quote.name = "Pull Quote".into();
        quote.font_size_pt = 14.0;
        quote.italic = true;
        quote.color = Color::scheme(SchemeColorSlot::Main);
        quote.left_indent = Emu::from_inches(0.25);
        quote.right_indent = Emu::from_inches(0.25);

        let mut caption = TextStyle::default();
        caption.name = "Caption".into();
        caption.font_size_pt = 9.0;
        caption.italic = true;
        caption.color = Color::rgb(96, 94, 92);

        vec![normal, title, subtitle, h1, h2, quote, caption]
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextRun {
    pub text: String,
    pub font_family: Option<String>,
    pub font_size_pt: Option<f32>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub strikethrough: Option<bool>,
    pub subscript: Option<bool>,
    pub superscript: Option<bool>,
    pub all_caps: Option<bool>,
    pub small_caps: Option<bool>,
    pub tracking_em: Option<f32>,
    pub color: Option<Color>,
}

impl TextRun {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            font_family: None,
            font_size_pt: None,
            bold: None,
            italic: None,
            underline: None,
            strikethrough: None,
            subscript: None,
            superscript: None,
            all_caps: None,
            small_caps: None,
            tracking_em: None,
            color: None,
        }
    }

    pub fn styled(text: impl Into<String>, size_pt: f32, bold: bool, color: Color) -> Self {
        let mut r = Self::plain(text);
        r.font_size_pt = Some(size_pt);
        r.bold = Some(bold);
        r.color = Some(color);
        r
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Paragraph {
    pub style_name: String,
    pub align: Option<TextAlign>,
    pub space_before_pt: Option<f32>,
    pub space_after_pt: Option<f32>,
    pub line_spacing: Option<f32>,
    pub first_line_indent: Option<Emu>,
    pub left_indent: Option<Emu>,
    pub right_indent: Option<Emu>,
    pub list: ListSpec,
    pub drop_cap: Option<DropCapSpec>,
    pub tab_stops: Vec<TabStop>,
    pub runs: Vec<TextRun>,
}

impl Default for Paragraph {
    fn default() -> Self {
        Self::from_text("")
    }
}

impl Paragraph {
    pub fn from_text(text: impl Into<String>) -> Self {
        Self {
            style_name: "Normal".to_string(),
            align: None,
            space_before_pt: None,
            space_after_pt: None,
            line_spacing: None,
            first_line_indent: None,
            left_indent: None,
            right_indent: None,
            list: ListSpec::None,
            drop_cap: None,
            tab_stops: Vec::new(),
            runs: vec![TextRun::plain(text)],
        }
    }

    pub fn with_style(style_name: impl Into<String>, text: impl Into<String>) -> Self {
        let mut p = Self::from_text(text);
        p.style_name = style_name.into();
        p
    }

    pub fn plain_text(&self) -> String {
        self.runs.iter().map(|r| r.text.as_str()).collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct StoryId(pub u64);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Story {
    pub id: StoryId,
    pub paragraphs: Vec<Paragraph>,
    /// Ordered sequence of linked TextBox ObjectIds through which this story flows.
    pub linked_frames: Vec<ObjectId>,
}

impl Story {
    pub fn new(id: StoryId, first_frame: ObjectId, text: impl Into<String>) -> Self {
        let raw = text.into();
        let paragraphs = if raw.is_empty() {
            vec![Paragraph::from_text("")]
        } else {
            raw.split('\n').map(Paragraph::from_text).collect()
        };
        Self {
            id,
            paragraphs,
            linked_frames: vec![first_frame],
        }
    }

    pub fn plain_text(&self) -> String {
        self.paragraphs
            .iter()
            .map(|p| p.plain_text())
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn set_plain_text(&mut self, text: &str) {
        let default_style = self
            .paragraphs
            .first()
            .map(|p| p.style_name.clone())
            .unwrap_or_else(|| "Normal".into());
        let first_run_template = self
            .paragraphs
            .first()
            .and_then(|p| p.runs.first())
            .cloned();
        let first_align = self.paragraphs.first().and_then(|p| p.align);
        let first_list = self.paragraphs.first().map(|p| p.list.clone()).unwrap_or_default();
        let first_drop_cap = self.paragraphs.first().and_then(|p| p.drop_cap.clone());

        self.paragraphs = text
            .split('\n')
            .enumerate()
            .map(|(idx, line)| {
                let mut run = first_run_template.clone().unwrap_or_else(|| TextRun::plain(""));
                run.text = line.to_string();
                let mut p = Paragraph::with_style(default_style.clone(), "");
                p.align = first_align;
                p.list = first_list.clone();
                if idx == 0 {
                    p.drop_cap = first_drop_cap.clone();
                }
                p.runs = vec![run];
                p
            })
            .collect();
        if self.paragraphs.is_empty() {
            self.paragraphs.push(Paragraph::with_style(default_style, ""));
        }
    }

    pub fn word_count(&self) -> usize {
        self.paragraphs
            .iter()
            .flat_map(|p| p.runs.iter())
            .map(|r| r.text.split_whitespace().count())
            .sum()
    }

    pub fn char_count(&self) -> usize {
        self.paragraphs
            .iter()
            .flat_map(|p| p.runs.iter())
            .map(|r| r.text.chars().count())
            .sum()
    }
}
