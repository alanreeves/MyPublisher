use serde::{Deserialize, Serialize};
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

/// English Metric Units (EMU): exact integer unit used by Office/Publisher.
/// 1 inch = 914,400 EMU | 1 point = 12,700 EMU | 1 cm = 360,000 EMU | 1 mm = 36,000 EMU
pub const EMU_PER_INCH: i64 = 914_400;
pub const EMU_PER_PT: i64 = 12_700;
pub const EMU_PER_CM: i64 = 360_000;
pub const EMU_PER_MM: i64 = 36_000;
pub const EMU_PER_PICA: i64 = 152_400; // 12 pt

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct Emu(pub i64);

impl Emu {
    pub const ZERO: Emu = Emu(0);

    pub fn from_inches(v: f64) -> Self {
        Emu((v * EMU_PER_INCH as f64).round() as i64)
    }

    pub fn from_pt(v: f64) -> Self {
        Emu((v * EMU_PER_PT as f64).round() as i64)
    }

    pub fn from_cm(v: f64) -> Self {
        Emu((v * EMU_PER_CM as f64).round() as i64)
    }

    pub fn from_mm(v: f64) -> Self {
        Emu((v * EMU_PER_MM as f64).round() as i64)
    }

    pub fn from_picas(v: f64) -> Self {
        Emu((v * EMU_PER_PICA as f64).round() as i64)
    }

    pub fn from_px(px: f64, dpi: f64) -> Self {
        Self::from_inches(px / dpi)
    }

    pub fn to_inches(self) -> f64 {
        self.0 as f64 / EMU_PER_INCH as f64
    }

    pub fn to_pt(self) -> f64 {
        self.0 as f64 / EMU_PER_PT as f64
    }

    pub fn to_cm(self) -> f64 {
        self.0 as f64 / EMU_PER_CM as f64
    }

    pub fn to_mm(self) -> f64 {
        self.0 as f64 / EMU_PER_MM as f64
    }

    pub fn to_picas(self) -> f64 {
        self.0 as f64 / EMU_PER_PICA as f64
    }

    pub fn to_px(self, dpi: f64) -> f64 {
        self.to_inches() * dpi
    }

    pub fn abs(self) -> Self {
        Emu(self.0.abs())
    }

    pub fn min(self, other: Self) -> Self {
        Emu(self.0.min(other.0))
    }

    pub fn max(self, other: Self) -> Self {
        Emu(self.0.max(other.0))
    }

    pub fn clamp(self, min: Self, max: Self) -> Self {
        Emu(self.0.clamp(min.0, max.0))
    }
}

impl Add for Emu {
    type Output = Self;
    fn add(self, rhs: Self) -> Self { Emu(self.0 + rhs.0) }
}
impl AddAssign for Emu {
    fn add_assign(&mut self, rhs: Self) { self.0 += rhs.0; }
}
impl Sub for Emu {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self { Emu(self.0 - rhs.0) }
}
impl SubAssign for Emu {
    fn sub_assign(&mut self, rhs: Self) { self.0 -= rhs.0; }
}
impl Neg for Emu {
    type Output = Self;
    fn neg(self) -> Self { Emu(-self.0) }
}
impl Mul<f64> for Emu {
    type Output = Self;
    fn mul(self, rhs: f64) -> Self { Emu((self.0 as f64 * rhs).round() as i64) }
}
impl Div<i64> for Emu {
    type Output = Self;
    fn div(self, rhs: i64) -> Self { Emu(self.0 / rhs) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unit {
    Inches,
    Centimeters,
    Millimeters,
    Points,
    Picas,
}

impl Default for Unit {
    fn default() -> Self {
        Unit::Inches
    }
}

impl Unit {
    pub fn suffix(self) -> &'static str {
        match self {
            Unit::Inches => "in",
            Unit::Centimeters => "cm",
            Unit::Millimeters => "mm",
            Unit::Points => "pt",
            Unit::Picas => "pi",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Unit::Inches => "Inches (in)",
            Unit::Centimeters => "Centimeters (cm)",
            Unit::Millimeters => "Millimeters (mm)",
            Unit::Points => "Points (pt)",
            Unit::Picas => "Picas (pi)",
        }
    }

    pub fn from_value(self, v: f64) -> Emu {
        match self {
            Unit::Inches => Emu::from_inches(v),
            Unit::Centimeters => Emu::from_cm(v),
            Unit::Millimeters => Emu::from_mm(v),
            Unit::Points => Emu::from_pt(v),
            Unit::Picas => Emu::from_picas(v),
        }
    }

    pub fn to_value(self, e: Emu) -> f64 {
        match self {
            Unit::Inches => e.to_inches(),
            Unit::Centimeters => e.to_cm(),
            Unit::Millimeters => e.to_mm(),
            Unit::Points => e.to_pt(),
            Unit::Picas => e.to_picas(),
        }
    }

    pub fn format(self, e: Emu) -> String {
        let val = self.to_value(e);
        match self {
            Unit::Inches => format!("{:.2} in", val),
            Unit::Centimeters => format!("{:.2} cm", val),
            Unit::Millimeters => format!("{:.1} mm", val),
            Unit::Points => format!("{:.1} pt", val),
            Unit::Picas => format!("{:.2} pi", val),
        }
    }
}

/// Parses user measurement strings like `2.5 in`, `60mm`, `12 pt`, `3.5"`, or plain numbers.
pub fn parse_measurement(input: &str, default_unit: Unit) -> Option<Emu> {
    let trimmed = input.trim().to_lowercase();
    if trimmed.is_empty() {
        return None;
    }
    let (num_str, unit) = if let Some(s) = trimmed.strip_suffix("in") {
        (s.trim(), Unit::Inches)
    } else if let Some(s) = trimmed.strip_suffix('"') {
        (s.trim(), Unit::Inches)
    } else if let Some(s) = trimmed.strip_suffix("cm") {
        (s.trim(), Unit::Centimeters)
    } else if let Some(s) = trimmed.strip_suffix("mm") {
        (s.trim(), Unit::Millimeters)
    } else if let Some(s) = trimmed.strip_suffix("pt") {
        (s.trim(), Unit::Points)
    } else if let Some(s) = trimmed.strip_suffix("pi") {
        (s.trim(), Unit::Picas)
    } else if let Some(s) = trimmed.strip_suffix("pc") {
        (s.trim(), Unit::Picas)
    } else {
        (trimmed.as_str(), default_unit)
    };
    let val: f64 = num_str.parse().ok()?;
    Some(unit.from_value(val))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Point {
    pub x: Emu,
    pub y: Emu,
}

impl Point {
    pub const fn new(x: Emu, y: Emu) -> Self { Self { x, y } }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Size {
    pub width: Emu,
    pub height: Emu,
}

impl Size {
    pub const fn new(width: Emu, height: Emu) -> Self { Self { width, height } }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Rect {
    pub x: Emu,
    pub y: Emu,
    pub width: Emu,
    pub height: Emu,
}

impl Rect {
    pub const fn new(x: Emu, y: Emu, width: Emu, height: Emu) -> Self {
        Self { x, y, width, height }
    }

    pub fn from_inches(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self {
            x: Emu::from_inches(x),
            y: Emu::from_inches(y),
            width: Emu::from_inches(w),
            height: Emu::from_inches(h),
        }
    }

    pub fn left(&self) -> Emu { self.x }
    pub fn top(&self) -> Emu { self.y }
    pub fn right(&self) -> Emu { self.x + self.width }
    pub fn bottom(&self) -> Emu { self.y + self.height }
    pub fn center_x(&self) -> Emu { Emu(self.x.0 + self.width.0 / 2) }
    pub fn center_y(&self) -> Emu { Emu(self.y.0 + self.height.0 / 2) }
    pub fn center(&self) -> Point { Point::new(self.center_x(), self.center_y()) }

    pub fn contains_point(&self, p: Point) -> bool {
        p.x >= self.left() && p.x <= self.right() && p.y >= self.top() && p.y <= self.bottom()
    }

    pub fn intersects(&self, other: &Rect) -> bool {
        self.left() < other.right()
            && self.right() > other.left()
            && self.top() < other.bottom()
            && self.bottom() > other.top()
    }

    pub fn union(&self, other: &Rect) -> Rect {
        let l = self.left().min(other.left());
        let t = self.top().min(other.top());
        let r = self.right().max(other.right());
        let b = self.bottom().max(other.bottom());
        Rect::new(l, t, r - l, b - t)
    }

    pub fn inflate(&self, dx: Emu, dy: Emu) -> Rect {
        Rect::new(
            self.x - dx,
            self.y - dy,
            self.width + Emu(dx.0 * 2),
            self.height + Emu(dy.0 * 2),
        )
    }

    pub fn normalized(&self) -> Rect {
        let (x, w) = if self.width.0 < 0 {
            (self.x + self.width, -self.width)
        } else {
            (self.x, self.width)
        };
        let (y, h) = if self.height.0 < 0 {
            (self.y + self.height, -self.height)
        } else {
            (self.y, self.height)
        };
        Rect::new(x, y, w, h)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Margins {
    pub top: Emu,
    pub bottom: Emu,
    pub left: Emu,
    pub right: Emu,
}

impl Default for Margins {
    fn default() -> Self {
        Self::uniform(Emu::from_inches(0.5))
    }
}

impl Margins {
    pub const fn uniform(v: Emu) -> Self {
        Self { top: v, bottom: v, left: v, right: v }
    }
}
