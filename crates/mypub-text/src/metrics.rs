use mypub_model::Emu;

/// Proportional character advance width in ems, tuned for Calibri / Segoe UI / Arial.
pub fn char_advance_em(ch: char, bold: bool, monospace: bool) -> f64 {
    if monospace {
        return 0.60;
    }
    let base = match ch {
        ' ' => 0.25,
        'i' | 'l' | 'I' | '!' | '|' | '.' | ',' | ':' | ';' | '\'' | '`' => 0.26,
        'f' | 'j' | 'r' | 't' | '(' | ')' | '[' | ']' | '-' | '/' => 0.34,
        'a' | 'c' | 'e' | 'g' | 'k' | 's' | 'v' | 'x' | 'y' | 'z' => 0.49,
        'b' | 'd' | 'h' | 'n' | 'o' | 'p' | 'q' | 'u' | '0'..='9' => 0.54,
        'm' | 'w' => 0.78,
        'M' | 'W' => 0.86,
        'A' | 'B' | 'C' | 'D' | 'G' | 'H' | 'K' | 'N' | 'O' | 'Q' | 'R' | 'U' | 'V' => 0.68,
        'E' | 'F' | 'J' | 'L' | 'P' | 'S' | 'T' | 'X' | 'Y' | 'Z' => 0.58,
        '—' => 0.95,
        '–' => 0.55,
        _ => 0.54,
    };
    if bold { base * 1.06 } else { base }
}

pub fn is_monospace_font(font_family: &str) -> bool {
    let f = font_family.to_lowercase();
    f.contains("mono") || f.contains("courier") || f.contains("consolas")
}

pub fn measure_text_pt(text: &str, font_family: &str, size_pt: f32, bold: bool, tracking_em: f32) -> f64 {
    let mono = is_monospace_font(font_family);
    let mut ems = 0.0;
    let mut count = 0usize;
    for ch in text.chars() {
        ems += char_advance_em(ch, bold, mono);
        count += 1;
    }
    if count > 1 {
        ems += tracking_em as f64 * (count - 1) as f64;
    }
    ems * size_pt as f64
}

pub fn measure_text_emu(text: &str, font_family: &str, size_pt: f32, bold: bool, tracking_em: f32) -> Emu {
    Emu::from_pt(measure_text_pt(text, font_family, size_pt, bold, tracking_em))
}

/// Pure-Rust English hyphenation candidate split indices (byte offsets) for a word.
pub fn hyphenation_points(word: &str) -> Vec<usize> {
    let chars: Vec<(usize, char)> = word.char_indices().collect();
    if chars.len() < 6 {
        return Vec::new();
    }
    let is_vowel = |c: char| matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u' | 'y');
    let mut splits = Vec::new();
    // Look for VC-CV or V-CV syllable boundaries leaving at least 2 chars before and 3 after
    for i in 2..(chars.len().saturating_sub(3)) {
        let c_prev = chars[i - 1].1;
        let c_curr = chars[i].1;
        let c_next = chars[i + 1].1;
        if !c_prev.is_alphabetic() || !c_curr.is_alphabetic() || !c_next.is_alphabetic() {
            continue;
        }
        // Double consonant split (e.g. pub-lish, let-ter)
        if !is_vowel(c_prev) && !is_vowel(c_curr) && is_vowel(c_next) {
            splits.push(chars[i].0);
        } else if is_vowel(c_prev) && !is_vowel(c_curr) && is_vowel(c_next) && i >= 3 {
            splits.push(chars[i].0);
        }
    }
    splits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hyphenation_finds_valid_splits() {
        let pts = hyphenation_points("publishing");
        assert!(!pts.is_empty());
        assert!(pts.iter().all(|&p| p >= 2 && p <= "publishing".len() - 3));
    }
}
