use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColorMode {
    Rgb,
    Cmyk,
    SpotAndCmyk,
}

impl Default for ColorMode {
    fn default() -> Self {
        ColorMode::Rgb
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SchemeColorSlot {
    Main,
    Accent1,
    Accent2,
    Accent3,
    Accent4,
    Accent5,
    Hyperlink,
    FollowedHyperlink,
    TextDark,
    BackgroundLight,
}

impl SchemeColorSlot {
    pub const ALL_THEME: [SchemeColorSlot; 8] = [
        SchemeColorSlot::Main,
        SchemeColorSlot::Accent1,
        SchemeColorSlot::Accent2,
        SchemeColorSlot::Accent3,
        SchemeColorSlot::Accent4,
        SchemeColorSlot::Accent5,
        SchemeColorSlot::TextDark,
        SchemeColorSlot::BackgroundLight,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SchemeColorSlot::Main => "Main",
            SchemeColorSlot::Accent1 => "Accent 1",
            SchemeColorSlot::Accent2 => "Accent 2",
            SchemeColorSlot::Accent3 => "Accent 3",
            SchemeColorSlot::Accent4 => "Accent 4",
            SchemeColorSlot::Accent5 => "Accent 5",
            SchemeColorSlot::Hyperlink => "Hyperlink",
            SchemeColorSlot::FollowedHyperlink => "Followed Hyperlink",
            SchemeColorSlot::TextDark => "Dark Text",
            SchemeColorSlot::BackgroundLight => "Light Background",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Color {
    None,
    Rgb { r: u8, g: u8, b: u8, a: u8 },
    Cmyk { c: f32, m: f32, y: f32, k: f32 },
    Spot { name: String, tint: f32, fallback_cmyk: [f32; 4] },
    Scheme { slot: SchemeColorSlot, tint_shade: f32 }, // -1.0 (darken) to +1.0 (lighten)
}

impl Default for Color {
    fn default() -> Self {
        Color::rgb(0, 0, 0)
    }
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Color::Rgb { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Color::Rgb { r, g, b, a }
    }

    pub const fn cmyk(c: f32, m: f32, y: f32, k: f32) -> Self {
        Color::Cmyk { c, m, y, k }
    }

    pub const fn scheme(slot: SchemeColorSlot) -> Self {
        Color::Scheme { slot, tint_shade: 0.0 }
    }

    pub const fn scheme_tinted(slot: SchemeColorSlot, tint_shade: f32) -> Self {
        Color::Scheme { slot, tint_shade }
    }

    pub fn from_hex(hex: &str) -> Option<Self> {
        let s = hex.trim().trim_start_matches('#');
        if s.len() == 6 {
            let r = u8::from_str_radix(&s[0..2], 16).ok()?;
            let g = u8::from_str_radix(&s[2..4], 16).ok()?;
            let b = u8::from_str_radix(&s[4..6], 16).ok()?;
            Some(Color::rgb(r, g, b))
        } else if s.len() == 8 {
            let r = u8::from_str_radix(&s[0..2], 16).ok()?;
            let g = u8::from_str_radix(&s[2..4], 16).ok()?;
            let b = u8::from_str_radix(&s[4..6], 16).ok()?;
            let a = u8::from_str_radix(&s[6..8], 16).ok()?;
            Some(Color::rgba(r, g, b, a))
        } else {
            None
        }
    }

    pub fn is_none(&self) -> bool {
        matches!(self, Color::None)
    }

    pub fn is_rgb_explicit(&self) -> bool {
        matches!(self, Color::Rgb { .. })
    }

    /// Resolve any color (including Scheme/CMYK/Spot) to sRGB (r, g, b, a) for display soft-proofing.
    pub fn resolve_rgba(&self, scheme: &ColorScheme) -> (u8, u8, u8, u8) {
        match self {
            Color::None => (0, 0, 0, 0),
            Color::Rgb { r, g, b, a } => (*r, *g, *b, *a),
            Color::Cmyk { c, m, y, k } => {
                let (r, g, b) = cmyk_to_rgb(*c, *m, *y, *k);
                (r, g, b, 255)
            }
            Color::Spot { tint, fallback_cmyk, .. } => {
                let t = tint.clamp(0.0, 1.0);
                let (r, g, b) = cmyk_to_rgb(
                    fallback_cmyk[0] * t,
                    fallback_cmyk[1] * t,
                    fallback_cmyk[2] * t,
                    fallback_cmyk[3] * t,
                );
                (r, g, b, 255)
            }
            Color::Scheme { slot, tint_shade } => {
                let base = scheme.slot_rgb(*slot);
                let (r, g, b) = apply_tint_shade(base, *tint_shade);
                (r, g, b, 255)
            }
        }
    }

    /// Resolve to DeviceCMYK (0.0..=1.0) for commercial PDF export.
    pub fn resolve_cmyk(&self, scheme: &ColorScheme) -> (f32, f32, f32, f32) {
        match self {
            Color::None => (0.0, 0.0, 0.0, 0.0),
            Color::Cmyk { c, m, y, k } => (c.clamp(0.0, 1.0), m.clamp(0.0, 1.0), y.clamp(0.0, 1.0), k.clamp(0.0, 1.0)),
            Color::Spot { tint, fallback_cmyk, .. } => {
                let t = tint.clamp(0.0, 1.0);
                (
                    (fallback_cmyk[0] * t).clamp(0.0, 1.0),
                    (fallback_cmyk[1] * t).clamp(0.0, 1.0),
                    (fallback_cmyk[2] * t).clamp(0.0, 1.0),
                    (fallback_cmyk[3] * t).clamp(0.0, 1.0),
                )
            }
            _ => {
                let (r, g, b, _) = self.resolve_rgba(scheme);
                rgb_to_cmyk(r, g, b)
            }
        }
    }

    pub fn to_css(&self, scheme: &ColorScheme) -> String {
        if self.is_none() {
            return "transparent".to_string();
        }
        let (r, g, b, a) = self.resolve_rgba(scheme);
        if a == 255 {
            format!("#{:02x}{:02x}{:02x}", r, g, b)
        } else {
            format!("rgba({},{},{},{:.3})", r, g, b, a as f32 / 255.0)
        }
    }
}

pub fn cmyk_to_rgb(c: f32, m: f32, y: f32, k: f32) -> (u8, u8, u8) {
    let c = c.clamp(0.0, 1.0);
    let m = m.clamp(0.0, 1.0);
    let y = y.clamp(0.0, 1.0);
    let k = k.clamp(0.0, 1.0);
    let r = (255.0 * (1.0 - c) * (1.0 - k)).round().clamp(0.0, 255.0) as u8;
    let g = (255.0 * (1.0 - m) * (1.0 - k)).round().clamp(0.0, 255.0) as u8;
    let b = (255.0 * (1.0 - y) * (1.0 - k)).round().clamp(0.0, 255.0) as u8;
    (r, g, b)
}

pub fn rgb_to_cmyk(r: u8, g: u8, b: u8) -> (f32, f32, f32, f32) {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    let k = 1.0 - rf.max(gf).max(bf);
    if (1.0 - k).abs() < 1e-6 {
        return (0.0, 0.0, 0.0, 1.0);
    }
    let c = (1.0 - rf - k) / (1.0 - k);
    let m = (1.0 - gf - k) / (1.0 - k);
    let y = (1.0 - bf - k) / (1.0 - k);
    (c.clamp(0.0, 1.0), m.clamp(0.0, 1.0), y.clamp(0.0, 1.0), k.clamp(0.0, 1.0))
}

pub fn apply_tint_shade((r, g, b): (u8, u8, u8), tint_shade: f32) -> (u8, u8, u8) {
    let t = tint_shade.clamp(-1.0, 1.0);
    if t > 0.0 {
        // Tint toward white
        let nr = r as f32 + (255.0 - r as f32) * t;
        let ng = g as f32 + (255.0 - g as f32) * t;
        let nb = b as f32 + (255.0 - b as f32) * t;
        (nr.round() as u8, ng.round() as u8, nb.round() as u8)
    } else if t < 0.0 {
        // Shade toward black
        let f = 1.0 + t;
        (
            (r as f32 * f).round() as u8,
            (g as f32 * f).round() as u8,
            (b as f32 * f).round() as u8,
        )
    } else {
        (r, g, b)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColorScheme {
    pub name: String,
    pub main: (u8, u8, u8),
    pub accent1: (u8, u8, u8),
    pub accent2: (u8, u8, u8),
    pub accent3: (u8, u8, u8),
    pub accent4: (u8, u8, u8),
    pub accent5: (u8, u8, u8),
    pub hyperlink: (u8, u8, u8),
    pub followed_hyperlink: (u8, u8, u8),
    pub text_dark: (u8, u8, u8),
    pub background_light: (u8, u8, u8),
}

impl Default for ColorScheme {
    fn default() -> Self {
        Self::office_teal()
    }
}

impl ColorScheme {
    pub fn office_teal() -> Self {
        Self {
            name: "Office".to_string(),
            main: (7, 117, 104),       // Publisher Teal #077568
            accent1: (43, 87, 154),    // Office Blue
            accent2: (210, 71, 38),    // Warm Terracotta
            accent3: (119, 147, 60),   // Olive Green
            accent4: (128, 100, 162),  // Soft Purple
            accent5: (247, 150, 70),   // Amber Gold
            hyperlink: (5, 99, 193),
            followed_hyperlink: (149, 79, 114),
            text_dark: (32, 31, 30),
            background_light: (255, 255, 255),
        }
    }

    pub fn slot_rgb(&self, slot: SchemeColorSlot) -> (u8, u8, u8) {
        match slot {
            SchemeColorSlot::Main => self.main,
            SchemeColorSlot::Accent1 => self.accent1,
            SchemeColorSlot::Accent2 => self.accent2,
            SchemeColorSlot::Accent3 => self.accent3,
            SchemeColorSlot::Accent4 => self.accent4,
            SchemeColorSlot::Accent5 => self.accent5,
            SchemeColorSlot::Hyperlink => self.hyperlink,
            SchemeColorSlot::FollowedHyperlink => self.followed_hyperlink,
            SchemeColorSlot::TextDark => self.text_dark,
            SchemeColorSlot::BackgroundLight => self.background_light,
        }
    }

    /// Returns the classic Publisher 5-row tint/shade palette matrix for a theme slot.
    pub fn tint_shade_steps(slot: SchemeColorSlot) -> [Color; 5] {
        [
            Color::scheme_tinted(slot, 0.80),
            Color::scheme_tinted(slot, 0.60),
            Color::scheme_tinted(slot, 0.40),
            Color::scheme_tinted(slot, -0.25),
            Color::scheme_tinted(slot, -0.50),
        ]
    }
}
