use serde::{Deserialize, Serialize};
use crate::{Color, Emu, Margins, Rect, SchemeColorSlot, StoryId, TextAlign, TextDirection, TextFitMode, VerticalAlign};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ObjectId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PageId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MasterId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AssetId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WrapMode {
    None,
    Square,
    Tight,
    Through,
    TopAndBottom,
}

impl Default for WrapMode {
    fn default() -> Self { WrapMode::Square }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WrapSettings {
    pub mode: WrapMode,
    pub distance_top: Emu,
    pub distance_bottom: Emu,
    pub distance_left: Emu,
    pub distance_right: Emu,
    /// Optional user-edited normalized wrap contour points in [0.0..=1.0] relative to object bounds.
    pub custom_polygon: Option<Vec<(f64, f64)>>,
}

impl Default for WrapSettings {
    fn default() -> Self {
        let d = Emu::from_inches(0.08);
        Self {
            mode: WrapMode::Square,
            distance_top: d,
            distance_bottom: d,
            distance_left: d,
            distance_right: d,
            custom_polygon: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GradientStop {
    pub offset: f32, // 0.0..=1.0
    pub color: Color,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PatternKind {
    HorizontalStripes,
    VerticalStripes,
    DiagonalForward,
    DiagonalBack,
    Grid,
    Dots,
    Checkerboard,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FillStyle {
    None,
    Solid(Color),
    LinearGradient {
        angle_deg: f32,
        stops: Vec<GradientStop>,
    },
    RadialGradient {
        stops: Vec<GradientStop>,
    },
    Pattern {
        kind: PatternKind,
        foreground: Color,
        background: Color,
    },
    Picture {
        asset_id: AssetId,
    },
}

impl Default for FillStyle {
    fn default() -> Self { FillStyle::None }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DashStyle {
    Solid,
    Dash,
    Dot,
    DashDot,
    LongDash,
}

impl Default for DashStyle {
    fn default() -> Self { DashStyle::Solid }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArrowStyle {
    None,
    Triangle,
    Open,
    Diamond,
    Oval,
}

impl Default for ArrowStyle {
    fn default() -> Self { ArrowStyle::None }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StrokeStyle {
    pub color: Color,
    pub width_pt: f32,
    pub dash: DashStyle,
    pub start_arrow: ArrowStyle,
    pub end_arrow: ArrowStyle,
}

impl Default for StrokeStyle {
    fn default() -> Self {
        Self {
            color: Color::None,
            width_pt: 1.0,
            dash: DashStyle::Solid,
            start_arrow: ArrowStyle::None,
            end_arrow: ArrowStyle::None,
        }
    }
}

impl StrokeStyle {
    pub fn solid(color: Color, width_pt: f32) -> Self {
        Self {
            color,
            width_pt,
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShadowSpec {
    pub color: Color,
    pub offset_x_pt: f32,
    pub offset_y_pt: f32,
    pub blur_pt: f32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ShapeEffects {
    pub shadow: Option<ShadowSpec>,
    pub glow: Option<(Color, f32)>,
    pub reflection: bool,
    pub soft_edges_pt: f32,
    pub bevel: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ShapeKind {
    // Basic & Rectangles
    Rectangle,
    RoundedRect,
    SnipSingleCorner,
    Oval,
    Triangle,
    RightTriangle,
    Diamond,
    Parallelogram,
    Trapezoid,
    Pentagon,
    Hexagon,
    Heptagon,
    Octagon,
    Cross,
    Frame,
    Donut,
    Arc,
    Heart,
    LightningBolt,
    Sun,
    Moon,
    Cloud,
    Cube,
    Cylinder,
    BevelBox,
    // Block Arrows
    RightArrow,
    LeftArrow,
    UpArrow,
    DownArrow,
    LeftRightArrow,
    UpDownArrow,
    Chevron,
    PentagonArrow,
    NotchedRightArrow,
    // Stars & Banners
    Star4,
    Star5,
    Star6,
    Star8,
    Star12,
    Star16,
    Star24,
    RibbonUp,
    RibbonDown,
    Wave,
    DoubleWave,
    Explosion1,
    // Callouts
    CalloutRect,
    CalloutRounded,
    CalloutOval,
    CalloutCloud,
    // Flowchart
    FlowProcess,
    FlowDecision,
    FlowDocument,
    FlowTerminator,
    FlowData,
    // Lines & Freeform
    Line,
    LineArrow,
    ElbowConnector,
    CurvedConnector,
    Freeform { points: Vec<(f64, f64)>, closed: bool },
}

impl ShapeKind {
    pub fn label(&self) -> &'static str {
        match self {
            ShapeKind::Rectangle => "Rectangle",
            ShapeKind::RoundedRect => "Rounded Rectangle",
            ShapeKind::SnipSingleCorner => "Snip Single Corner",
            ShapeKind::Oval => "Oval",
            ShapeKind::Triangle => "Isosceles Triangle",
            ShapeKind::RightTriangle => "Right Triangle",
            ShapeKind::Diamond => "Diamond",
            ShapeKind::Parallelogram => "Parallelogram",
            ShapeKind::Trapezoid => "Trapezoid",
            ShapeKind::Pentagon => "Pentagon",
            ShapeKind::Hexagon => "Hexagon",
            ShapeKind::Heptagon => "Heptagon",
            ShapeKind::Octagon => "Octagon",
            ShapeKind::Cross => "Cross / Plus",
            ShapeKind::Frame => "Frame",
            ShapeKind::Donut => "Donut",
            ShapeKind::Arc => "Arc",
            ShapeKind::Heart => "Heart",
            ShapeKind::LightningBolt => "Lightning Bolt",
            ShapeKind::Sun => "Sun",
            ShapeKind::Moon => "Moon",
            ShapeKind::Cloud => "Cloud",
            ShapeKind::Cube => "Cube",
            ShapeKind::Cylinder => "Cylinder",
            ShapeKind::BevelBox => "Bevel",
            ShapeKind::RightArrow => "Right Arrow",
            ShapeKind::LeftArrow => "Left Arrow",
            ShapeKind::UpArrow => "Up Arrow",
            ShapeKind::DownArrow => "Down Arrow",
            ShapeKind::LeftRightArrow => "Left-Right Arrow",
            ShapeKind::UpDownArrow => "Up-Down Arrow",
            ShapeKind::Chevron => "Chevron",
            ShapeKind::PentagonArrow => "Pentagon Arrow",
            ShapeKind::NotchedRightArrow => "Notched Arrow",
            ShapeKind::Star4 => "4-Point Star",
            ShapeKind::Star5 => "5-Point Star",
            ShapeKind::Star6 => "6-Point Star",
            ShapeKind::Star8 => "8-Point Star",
            ShapeKind::Star12 => "12-Point Star",
            ShapeKind::Star16 => "16-Point Star",
            ShapeKind::Star24 => "24-Point Star",
            ShapeKind::RibbonUp => "Ribbon Up",
            ShapeKind::RibbonDown => "Ribbon Down",
            ShapeKind::Wave => "Wave",
            ShapeKind::DoubleWave => "Double Wave",
            ShapeKind::Explosion1 => "Explosion",
            ShapeKind::CalloutRect => "Rectangular Callout",
            ShapeKind::CalloutRounded => "Rounded Callout",
            ShapeKind::CalloutOval => "Oval Callout",
            ShapeKind::CalloutCloud => "Cloud Callout",
            ShapeKind::FlowProcess => "Flowchart: Process",
            ShapeKind::FlowDecision => "Flowchart: Decision",
            ShapeKind::FlowDocument => "Flowchart: Document",
            ShapeKind::FlowTerminator => "Flowchart: Terminator",
            ShapeKind::FlowData => "Flowchart: Data",
            ShapeKind::Line => "Line",
            ShapeKind::LineArrow => "Arrow Line",
            ShapeKind::ElbowConnector => "Elbow Connector",
            ShapeKind::CurvedConnector => "Curved Connector",
            ShapeKind::Freeform { .. } => "Freeform Shape",
        }
    }

    pub fn default_adjustments(&self) -> Vec<f64> {
        match self {
            ShapeKind::RoundedRect => vec![0.18],
            ShapeKind::SnipSingleCorner => vec![0.2],
            ShapeKind::Parallelogram | ShapeKind::Trapezoid => vec![0.2],
            ShapeKind::Cross | ShapeKind::Frame | ShapeKind::Donut => vec![0.25],
            ShapeKind::RightArrow | ShapeKind::LeftArrow | ShapeKind::UpArrow | ShapeKind::DownArrow => vec![0.35, 0.25],
            ShapeKind::Chevron | ShapeKind::PentagonArrow | ShapeKind::NotchedRightArrow => vec![0.28],
            ShapeKind::Star4 | ShapeKind::Star5 | ShapeKind::Star6 | ShapeKind::Star8
            | ShapeKind::Star12 | ShapeKind::Star16 | ShapeKind::Star24 => vec![0.42],
            ShapeKind::CalloutRect | ShapeKind::CalloutRounded | ShapeKind::CalloutOval | ShapeKind::CalloutCloud => vec![0.25, 1.2],
            _ => vec![],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShapeData {
    pub shape_kind: ShapeKind,
    pub fill: FillStyle,
    pub stroke: StrokeStyle,
    pub effects: ShapeEffects,
    pub adjustments: Vec<f64>,
    /// Optional caption/text inside a shape.
    pub label: Option<String>,
}

impl ShapeData {
    pub fn new(shape_kind: ShapeKind) -> Self {
        let adjustments = shape_kind.default_adjustments();
        let is_line = matches!(
            shape_kind,
            ShapeKind::Line | ShapeKind::LineArrow | ShapeKind::ElbowConnector | ShapeKind::CurvedConnector
        );
        Self {
            fill: if is_line {
                FillStyle::None
            } else {
                FillStyle::Solid(Color::scheme(SchemeColorSlot::Main))
            },
            stroke: StrokeStyle {
                color: Color::scheme_tinted(SchemeColorSlot::Main, -0.35),
                width_pt: if is_line { 2.0 } else { 1.0 },
                dash: DashStyle::Solid,
                start_arrow: ArrowStyle::None,
                end_arrow: if matches!(shape_kind, ShapeKind::LineArrow) {
                    ArrowStyle::Triangle
                } else {
                    ArrowStyle::None
                },
            },
            effects: ShapeEffects::default(),
            adjustments,
            shape_kind,
            label: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextBoxData {
    pub story_id: StoryId,
    pub columns: u8,
    pub col_gutter: Emu,
    pub margins: Margins,
    pub vertical_align: VerticalAlign,
    pub direction: TextDirection,
    pub fit_mode: TextFitMode,
    pub fill: FillStyle,
    pub stroke: StrokeStyle,
    pub effects: ShapeEffects,
}

impl TextBoxData {
    pub fn new(story_id: StoryId) -> Self {
        Self {
            story_id,
            columns: 1,
            col_gutter: Emu::from_inches(0.25),
            margins: Margins {
                top: Emu::from_inches(0.05),
                bottom: Emu::from_inches(0.05),
                left: Emu::from_inches(0.08),
                right: Emu::from_inches(0.08),
            },
            vertical_align: VerticalAlign::Top,
            direction: TextDirection::Horizontal,
            fit_mode: TextFitMode::DoNotAutofit,
            fill: FillStyle::None,
            stroke: StrokeStyle::default(),
            effects: ShapeEffects::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct CropRect {
    pub left: f32,   // 0.0..1.0
    pub top: f32,    // 0.0..1.0
    pub right: f32,  // 0.0..1.0
    pub bottom: f32, // 0.0..1.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RecolorMode {
    None,
    Grayscale,
    Sepia,
    Washout,
    BlackAndWhite,
    Tint(Color),
}

impl Default for RecolorMode {
    fn default() -> Self { RecolorMode::None }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PictureData {
    pub asset_id: Option<AssetId>, // None = Picture Placeholder
    pub crop: CropRect,
    pub crop_shape: Option<ShapeKind>,
    pub brightness: f32, // -1.0..1.0
    pub contrast: f32,   // -1.0..1.0
    pub recolor: RecolorMode,
    pub transparent_color: Option<[u8; 3]>,
    pub border: StrokeStyle,
    pub effects: ShapeEffects,
    pub caption: Option<String>,
    /// Optional Mail Merge picture field name (e.g. "PhotoFile").
    pub merge_field: Option<String>,
}

impl Default for PictureData {
    fn default() -> Self {
        Self {
            asset_id: None,
            crop: CropRect::default(),
            crop_shape: None,
            brightness: 0.0,
            contrast: 0.0,
            recolor: RecolorMode::None,
            transparent_color: None,
            border: StrokeStyle::default(),
            effects: ShapeEffects::default(),
            caption: None,
            merge_field: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiagonalKind {
    None,
    Down,
    Up,
    Cross,
}

impl Default for DiagonalKind {
    fn default() -> Self { DiagonalKind::None }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableCell {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub font_size_pt: f32,
    pub text_color: Color,
    pub align: TextAlign,
    pub v_align: VerticalAlign,
    pub fill: FillStyle,
    pub border_top: StrokeStyle,
    pub border_bottom: StrokeStyle,
    pub border_left: StrokeStyle,
    pub border_right: StrokeStyle,
    pub diagonal: DiagonalKind,
    pub row_span: usize,
    pub col_span: usize,
    /// If covered by a merged cell, points to the top-left owner (row, col).
    pub merged_into: Option<(usize, usize)>,
}

impl Default for TableCell {
    fn default() -> Self {
        let grid_stroke = StrokeStyle::solid(Color::rgb(190, 190, 190), 0.75);
        Self {
            text: String::new(),
            bold: false,
            italic: false,
            font_size_pt: 10.0,
            text_color: Color::scheme(SchemeColorSlot::TextDark),
            align: TextAlign::Left,
            v_align: VerticalAlign::Middle,
            fill: FillStyle::Solid(Color::rgb(255, 255, 255)),
            border_top: grid_stroke.clone(),
            border_bottom: grid_stroke.clone(),
            border_left: grid_stroke.clone(),
            border_right: grid_stroke,
            diagonal: DiagonalKind::None,
            row_span: 1,
            col_span: 1,
            merged_into: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableData {
    pub rows: usize,
    pub cols: usize,
    pub col_widths: Vec<Emu>,
    pub row_heights: Vec<Emu>,
    pub cells: Vec<Vec<TableCell>>,
    pub cell_margins: Margins,
    pub grow_to_fit: bool,
    pub style_name: String,
}

impl TableData {
    pub fn new(rows: usize, cols: usize, total_w: Emu, total_h: Emu) -> Self {
        let rows = rows.max(1);
        let cols = cols.max(1);
        let cw = Emu(total_w.0 / cols as i64);
        let rh = Emu(total_h.0 / rows as i64);
        let mut cells = vec![vec![TableCell::default(); cols]; rows];
        // Style header row cleanly with Main theme color
        for c in 0..cols {
            cells[0][c].fill = FillStyle::Solid(Color::scheme(SchemeColorSlot::Main));
            cells[0][c].text_color = Color::rgb(255, 255, 255);
            cells[0][c].bold = true;
            cells[0][c].text = format!("Header {}", c + 1);
        }
        // Subtle banded rows
        for r in 1..rows {
            if r % 2 == 0 {
                for c in 0..cols {
                    cells[r][c].fill = FillStyle::Solid(Color::scheme_tinted(SchemeColorSlot::Main, 0.88));
                }
            }
        }
        Self {
            rows,
            cols,
            col_widths: vec![cw; cols],
            row_heights: vec![rh; rows],
            cells,
            cell_margins: Margins::uniform(Emu::from_pt(4.0)),
            grow_to_fit: true,
            style_name: "Publisher Teal Banded".into(),
        }
    }

    pub fn merge_cells(&mut self, r0: usize, c0: usize, r1: usize, c1: usize) -> bool {
        let (r_min, r_max) = (r0.min(r1), r0.max(r1).min(self.rows.saturating_sub(1)));
        let (c_min, c_max) = (c0.min(c1), c0.max(c1).min(self.cols.saturating_sub(1)));
        if r_min == r_max && c_min == c_max {
            return false;
        }
        let mut combined = Vec::new();
        for r in r_min..=r_max {
            for c in c_min..=c_max {
                if !self.cells[r][c].text.is_empty() {
                    combined.push(self.cells[r][c].text.clone());
                }
                if r != r_min || c != c_min {
                    self.cells[r][c].text.clear();
                    self.cells[r][c].row_span = 1;
                    self.cells[r][c].col_span = 1;
                    self.cells[r][c].merged_into = Some((r_min, c_min));
                }
            }
        }
        self.cells[r_min][c_min].merged_into = None;
        self.cells[r_min][c_min].row_span = r_max - r_min + 1;
        self.cells[r_min][c_min].col_span = c_max - c_min + 1;
        self.cells[r_min][c_min].text = combined.join(" ");
        true
    }

    pub fn split_cell(&mut self, r: usize, c: usize) -> bool {
        if r >= self.rows || c >= self.cols {
            return false;
        }
        let (or, oc) = self.cells[r][c].merged_into.unwrap_or((r, c));
        let rs = self.cells[or][oc].row_span;
        let cs = self.cells[or][oc].col_span;
        if rs <= 1 && cs <= 1 {
            return false;
        }
        for rr in or..(or + rs).min(self.rows) {
            for cc in oc..(oc + cs).min(self.cols) {
                self.cells[rr][cc].row_span = 1;
                self.cells[rr][cc].col_span = 1;
                self.cells[rr][cc].merged_into = None;
            }
        }
        true
    }

    pub fn insert_row(&mut self, at: usize) {
        let idx = at.min(self.rows);
        let h = self.row_heights.last().copied().unwrap_or(Emu::from_inches(0.35));
        self.row_heights.insert(idx, h);
        self.cells.insert(idx, vec![TableCell::default(); self.cols]);
        self.rows += 1;
    }

    pub fn delete_row(&mut self, at: usize) {
        if self.rows <= 1 || at >= self.rows {
            return;
        }
        self.row_heights.remove(at);
        self.cells.remove(at);
        self.rows -= 1;
    }

    pub fn insert_col(&mut self, at: usize) {
        let idx = at.min(self.cols);
        let w = self.col_widths.last().copied().unwrap_or(Emu::from_inches(1.2));
        self.col_widths.insert(idx, w);
        for row in &mut self.cells {
            row.insert(idx, TableCell::default());
        }
        self.cols += 1;
    }

    pub fn delete_col(&mut self, at: usize) {
        if self.cols <= 1 || at >= self.cols {
            return;
        }
        self.col_widths.remove(at);
        for row in &mut self.cells {
            row.remove(at);
        }
        self.cols -= 1;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WordArtWarp {
    Plain,
    ArchUp,
    ArchDown,
    Wave,
    ChevronUp,
    SlantUp,
    Inflate,
    Circle,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WordArtData {
    pub text: String,
    pub font_family: String,
    pub font_size_pt: f32,
    pub bold: bool,
    pub italic: bool,
    pub warp: WordArtWarp,
    pub fill: FillStyle,
    pub stroke: StrokeStyle,
    pub effects: ShapeEffects,
    pub letter_spacing: f32,
}

impl Default for WordArtData {
    fn default() -> Self {
        Self {
            text: "Your Text Here".to_string(),
            font_family: "Impact, Arial Black, sans-serif".to_string(),
            font_size_pt: 36.0,
            bold: true,
            italic: false,
            warp: WordArtWarp::ArchUp,
            fill: FillStyle::LinearGradient {
                angle_deg: 90.0,
                stops: vec![
                    GradientStop { offset: 0.0, color: Color::scheme(SchemeColorSlot::Main) },
                    GradientStop { offset: 1.0, color: Color::scheme(SchemeColorSlot::Accent1) },
                ],
            },
            stroke: StrokeStyle::solid(Color::scheme_tinted(SchemeColorSlot::Main, -0.4), 1.5),
            effects: ShapeEffects {
                shadow: Some(ShadowSpec {
                    color: Color::rgba(0, 0, 0, 90),
                    offset_x_pt: 2.0,
                    offset_y_pt: 3.0,
                    blur_pt: 4.0,
                }),
                ..Default::default()
            },
            letter_spacing: 0.04,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ObjectKind {
    TextBox(TextBoxData),
    Shape(ShapeData),
    Picture(PictureData),
    Table(TableData),
    WordArt(WordArtData),
    Group { children: Vec<PageObject> },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageObject {
    pub id: ObjectId,
    pub name: String,
    pub bounds: Rect,
    pub rotation_deg: f64,
    pub flip_h: bool,
    pub flip_v: bool,
    pub locked: bool,
    pub visible: bool,
    pub opacity: f32,
    pub wrap: WrapSettings,
    pub hyperlink: Option<String>,
    pub kind: ObjectKind,
}

impl PageObject {
    pub fn new(id: ObjectId, name: impl Into<String>, bounds: Rect, kind: ObjectKind) -> Self {
        Self {
            id,
            name: name.into(),
            bounds,
            rotation_deg: 0.0,
            flip_h: false,
            flip_v: false,
            locked: false,
            visible: true,
            opacity: 1.0,
            wrap: WrapSettings::default(),
            hyperlink: None,
            kind,
        }
    }

    pub fn is_text_box(&self) -> bool {
        matches!(self.kind, ObjectKind::TextBox(_))
    }
    pub fn is_shape(&self) -> bool {
        matches!(self.kind, ObjectKind::Shape(_))
    }
    pub fn is_picture(&self) -> bool {
        matches!(self.kind, ObjectKind::Picture(_))
    }
    pub fn is_table(&self) -> bool {
        matches!(self.kind, ObjectKind::Table(_))
    }
    pub fn is_wordart(&self) -> bool {
        matches!(self.kind, ObjectKind::WordArt(_))
    }
    pub fn is_group(&self) -> bool {
        matches!(self.kind, ObjectKind::Group { .. })
    }
}
