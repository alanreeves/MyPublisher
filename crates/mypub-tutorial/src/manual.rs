use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManualSection {
    pub id: String,
    pub chapter: String,
    pub title: String,
    pub keywords: Vec<String>,
    pub body: String,
}

pub fn full_reference_manual() -> Vec<ManualSection> {
    vec![
        ManualSection {
            id: "getting-started".into(),
            chapter: "1. Getting Started".into(),
            title: "Welcome to MyPublisher & Workspace Overview".into(),
            keywords: vec!["workspace", "ribbon", "scratch area", "rulers", "navigation", "pwa", "offline"].into_iter().map(Into::into).collect(),
            body: r#"MyPublisher is a 100% pure-Rust, offline-first Progressive Web App clone of Microsoft Publisher (Office 2019–2021 / Microsoft 365). Every page calculation, typography layout, text wrap contour, and print-ready CMYK PDF is generated locally inside your browser via WebAssembly—no cloud account or internet connection is required.

Key Workspace Regions:
• Title Bar & Quick Access Toolbar (QAT): Always-visible Save (Ctrl+S), Undo (Ctrl+Z), Redo (Ctrl+Y), Print Preview, and the 'Tell me what you want to do' (Alt+Q) command search bar.
• Fluent Ribbon: 7 permanent tabs (File, Home, Insert, Page Design, Mailings, Review, View, Help/Learn) plus 5 color-coded Contextual Tabs that appear automatically whenever you select a Text Box, Shape, Picture, Table, or open Master Page view.
• Left Page Navigation Pane: Live thumbnails of every page or two-page spread. Click to switch pages, or use the quick actions to Insert, Duplicate, Reorder, or Delete pages.
• Horizontal & Vertical Rulers: Displays measurements in your chosen unit (Inches, cm, mm, Points, or Picas) with a live cursor tick. Click the ruler to add green Ruler Guides.
• Central Canvas & Scratch Area: The gray pasteboard surrounding your page is the Scratch Area. Drag photos, text boxes, or shapes off the page onto the Scratch Area to stage or compare options without printing them.
• Bottom Status Bar: Live page counter, cursor (X, Y) position, selected object (W × H) size, Overflow alert badge, Single/Two-Page Spread toggles, and Zoom Slider (10%–400%)."#.into(),
        },
        ManualSection {
            id: "file-backstage".into(),
            chapter: "2. File & Backstage View".into(),
            title: "Opening, Saving (.mypub), Templates, Printing & Offline PWA Storage".into(),
            keywords: vec!["file", "backstage", "save", "open", "mypub", "autosave", "indexeddb", "install", "templates"].into_iter().map(Into::into).collect(),
            body: r#"Click the teal 'File' tab at the far left of the Ribbon to open Backstage View:
• Info: Inspect trim dimensions, bleed, color mode (RGB vs. CMYK), run the Design Checker, or launch Pack and Go.
• New: Choose from Blank Page Sizes (Letter, A4, Legal, Tabloid, Business Cards, Postcards, Booklets, Folded Cards, Posters) or 14 built-in styled Templates. Preview and select your Color Scheme, Font Scheme, and Business Information set before creating.
• Open & Recent: Opens any local .mypub archive from disk (using the File System Access API on Chromium/Edge or standard file picker on Firefox/Safari) or restores recent publications saved automatically in IndexedDB.
• Save / Save As (.mypub): Writes a portable ZIP archive containing manifest.json, document.json, all embedded media assets, and a page thumbnail. Ctrl+S overwrites your active local file directly when opened via File System Access API.
• Autosave & Crash Recovery: Every edit is automatically snapshotted to IndexedDB so your work survives browser restarts or offline sessions.
• Print & Export: Live Imposition Preview (Booklets, Quarter-Fold Greeting Cards, Multi-up Business Cards, Tiled Posters), Print-Ready PDF (RGB or DeviceCMYK with Bleed & Printer Marks), PNG/JPEG/SVG export, and Pack and Go commercial bundles."#.into(),
        },
        ManualSection {
            id: "home-tab".into(),
            chapter: "3. Ribbon Reference".into(),
            title: "Home Tab — Clipboard, Font, Paragraph, Styles, Objects & Arrange".into(),
            keywords: vec!["home", "font", "paragraph", "styles", "align", "group", "wrap", "find", "replace", "clipboard"].into_iter().map(Into::into).collect(),
            body: r#"The Home tab holds your everyday desktop publishing controls:
• Clipboard: Cut (Ctrl+X), Copy (Ctrl+C), Paste (Ctrl+V), Duplicate (Ctrl+D), and Format Painter (copies font, fill, and border styles from one object to another).
• Font: Font family, font size, Grow/Shrink font, Bold (Ctrl+B), Italic (Ctrl+I), Underline (Ctrl+U), Strikethrough, Subscript/Superscript, All Caps / Small Caps, Character Tracking, and Theme-aware Font Color.
• Paragraph: Bulleted & Numbered lists, Indentation, Line Spacing (1.0, 1.15, 1.5, 2.0), Horizontal Alignment (Left, Center, Right, Justify), Multi-Column text boxes (1–4 columns), and Show/Hide Non-Printing Marks (¶).
• Styles: Live gallery of publication styles (Normal, Title, Subtitle, Heading 1, Heading 2, Pull Quote, Caption). Applying a style ensures uniform typography across every page.
• Objects: Quick buttons to Draw Text Box, insert Pictures, insert Tables, and draw Shapes.
• Arrange: Wrap Text (None, Square, Tight, Through, Top and Bottom), Z-Order (Bring Forward, Bring to Front, Send Backward, Send to Back), Align (Left, Center, Right, Top, Middle, Bottom, Distribute H/V), Group (Ctrl+G) / Ungroup (Ctrl+Shift+G), and Rotate/Flip.
• Editing: Find & Replace (Ctrl+F / Ctrl+H) across every story in the publication."#.into(),
        },
        ManualSection {
            id: "insert-tab".into(),
            chapter: "3. Ribbon Reference".into(),
            title: "Insert Tab — Pages, Tables, Pictures, Shapes, Building Blocks & WordArt".into(),
            keywords: vec!["insert", "pages", "tables", "pictures", "shapes", "building blocks", "calendar", "wordart", "business info"].into_iter().map(Into::into).collect(),
            body: r#"Use the Insert tab to populate pages with rich layout elements:
• Pages: Insert Blank Page, Duplicate Current Page, or add a Catalog Merge repeating page.
• Tables: Insert formatted tables with banded rows, headers, merged cells, and editable grid dimensions.
• Illustrations: Insert local PNG/JPEG/WebP/SVG Pictures, reserve layout space with Picture Placeholders, or choose from 60+ parametric AutoShapes (Rectangles, Arrows, Stars, Ribbons, Callouts, Flowchart symbols, Connectors).
• Building Blocks: Drop reusable design modules straight onto the page:
  - Page Parts: Accent Title Banners, Pull Quote Callouts, Info Sidebars, and Feature Story blocks.
  - Calendars: Dynamic Gregorian Calendar Generator for any month and year (Sunday or Monday start), styled with your active Color Scheme.
  - Borders & Accents: Double Frames and Theme Accent Bars.
  - Advertisements: Clip-Out Dashed Coupons, Special Offer Starbursts, and FREE! Ribbons.
• Text: Draw Text Box, Business Information editor (Organization, Name, Title, Address, Phone, Email, Website, Tagline), and Stylized Warped WordArt (Arch Up/Down, Wave, Chevron, Slant, Circle).
• Header & Footer: Enable Master Page Headers, Footers, and live Page Number tokens (`#`)."#.into(),
        },
        ManualSection {
            id: "page-design-tab".into(),
            chapter: "3. Ribbon Reference".into(),
            title: "Page Design Tab — Setup, Layout Guides, Color & Font Schemes, Master Pages".into(),
            keywords: vec!["page design", "margins", "orientation", "size", "guides", "color scheme", "font scheme", "background", "master page"].into_iter().map(Into::into).collect(),
            body: r#"Control publication-wide geometry and branding from the Page Design tab:
• Page Setup: Switch Margins (Narrow, Moderate, Normal, Wide), Orientation (Portrait/Landscape), Page Size presets, and Bleed width (e.g. 0.125 in / 3 mm for commercial printing).
• Layout Guides: Configure Column and Row Grid Guides (e.g., 3 columns for a Tri-Fold Brochure or 2 columns for a Newsletter), add horizontal/vertical green Ruler Guides, and toggle Magnetic Snapping to Guides and Objects.
• Color Schemes: Choose from 25 built-in Publisher Color Schemes (Office, Aqua, Alpine, Berry, Midnight, Emerald, etc.). Every object linked to a Theme Color Slot (Main, Accent 1–5) updates instantly across all pages.
• Font Schemes: Pair harmonious Heading and Body fonts across all stories in one click.
• Page Background: Apply solid tints, linear/radial gradients, or custom fills to individual pages or Master Pages.
• Master Pages: Edit shared Headers, Footers, Page Numbers (`#`), and recurring watermarks or sidebars that appear behind linked pages."#.into(),
        },
        ManualSection {
            id: "text-stories".into(),
            chapter: "4. Deep Dive Guides".into(),
            title: "Linked Text Boxes, Story Flow, AutoFit, Drop Caps & Text Wrapping".into(),
            keywords: vec!["text box", "linked", "story", "overflow", "autofit", "drop cap", "wrap", "columns", "hyphenation", "tabs"].into_iter().map(Into::into).collect(),
            body: r#"Text Box Tools → Format appears whenever a Text Box is selected:
• Text in Overflow: When a story is too long for its Text Box, a red '...' badge appears at the bottom-right corner and the Status Bar alerts you.
• Linking Text Boxes: Select the overflowing box → click 'Create Link' → click any empty Text Box (on the same page or another page!). The two frames display teal chain badges (🔗1, 🔗2) and text flows dynamically between them. Use 'Break Forward Link' to detach downstream frames.
• Text Fit Modes:
  - Do Not Autofit: Keeps exact font size and flags overflow.
  - Shrink Text on Overflow: Automatically scales text down just enough to eliminate overflow.
  - Best Fit: Scales text up or down to fill the frame cleanly (ideal for headlines and flyers).
  - Grow Text Box to Fit: Expands the frame downward as you type.
• Drop Caps & Columns: Set 1–4 internal columns per Text Box, enable automatic Hyphenation, snap paragraphs to the Baseline Grid, and toggle 2–6 line editorial Drop Caps.
• Text Wrapping: Select any overlapping Shape, Picture, or Table and set Home → Wrap Text to Square, Tight (contour), Through, Top and Bottom, or None. MyPublisher slices every intersecting line around the obstacle in real time."#.into(),
        },
        ManualSection {
            id: "pictures-tables-shapes".into(),
            chapter: "4. Deep Dive Guides".into(),
            title: "Picture Tools, Graphics Manager, Parametric Shapes & Tables".into(),
            keywords: vec!["picture", "crop", "recolor", "dpi", "graphics manager", "scratch area", "swap", "table", "merge cells", "shape"].into_iter().map(Into::into).collect(),
            body: r#"• Picture Tools → Format: Non-destructive Crop & Crop to Shape (Oval, Rounded Rect, Star, Heart), Brightness & Contrast sliders, Recolor modes (Grayscale, Sepia, Washout, Black & White, Theme Tint), Picture Borders, Captions, and 'Swap Picture' to exchange two photos (including images parked on the Scratch Area!).
• Graphics Manager (View → Graphics Manager): Lists every embedded picture with its pixel dimensions, effective print DPI at current scale, and one-click Replace or Aspect Ratio repair.
• Drawing Tools → Format: Edit Shape Fill (Solid, Linear/Radial Gradient, Pattern), Outline Weight & Dash styles, Shadows, Exact W/H/Rotation spinboxes, and drag the yellow diamond Adjustment Handle on Rounded Rectangles, Stars, Arrows, and Callouts.
• Table Tools: Add/delete rows and columns, Merge & Split cells, toggle cell diagonal rules, style headers & banded shading, and edit cell text directly in the Format/Table pane."#.into(),
        },
        ManualSection {
            id: "mail-catalog-merge".into(),
            chapter: "4. Deep Dive Guides".into(),
            title: "Mail Merge & Catalog Merge (CSV / JSON Data Publishing)".into(),
            keywords: vec!["mailings", "mail merge", "catalog merge", "csv", "json", "recipients", "address block", "greeting line", "fields"].into_iter().map(Into::into).collect(),
            body: r#"Automate personalized postcards, letters, certificates, and multi-item product catalogs from the Mailings tab:
1. Select Recipients: Use the built-in Sample Recipients, edit or add rows in the Recipient List Editor ('Type a New List'), or import any local CSV, TSV, or JSON file.
2. Insert Merge Fields: Click 'Insert Merge Field' to insert «FirstName», «Company», «Offer», «AddressBlock», or «GreetingLine» into any Text Box (or bind a Picture Placeholder to a Picture Merge Field).
3. Preview Results: Toggle 'Preview Results' and use First / Previous / Next / Last to inspect live merged pages before committing.
4. Finish & Merge:
   - Mail Merge to New Publication: Generates a personalized copy of your publication for every checked recipient.
   - Catalog Merge: Define a repeating Catalog Merge Area (rows × columns) on Page 1; MyPublisher tiles every recipient record into cards across as many pages as needed!"#.into(),
        },
        ManualSection {
            id: "prepress-pdf-printing".into(),
            chapter: "5. Printing & Commercial Prepress".into(),
            title: "Print-Ready PDF (CMYK, Bleed, Crop Marks), Imposition & Pack and Go".into(),
            keywords: vec!["pdf", "cmyk", "bleed", "crop marks", "registration", "color bars", "booklet", "imposition", "pack and go", "print"].into_iter().map(Into::into).collect(),
            body: r#"MyPublisher's pure-Rust PDF 1.7 engine supports both home desktop printing and professional commercial print shops:
• Color Modes: Switch between RGB (screen/home inkjet) and CMYK Commercial Press (emits true DeviceCMYK operators directly in the PDF stream).
• Bleed & Prepress Marks: Enable Bleed (e.g., 0.125 in / 3 mm) so edge-to-edge banners extend past the trim line, plus Crop Marks, Registration Targets, CMYK Color Bars, and Page Information headers—with exact PDF /MediaBox, /BleedBox, and /TrimBox definitions.
• Automatic Print Imposition:
  - One Page Per Sheet: Standard sequential pages.
  - Booklet (Side-Fold / Top-Fold): Pads page count to a multiple of 4 and automatically reorders saddle-stitch sheet pairs (e.g., 8-page booklet → [8|1], [2|7], [6|3], [4|5]).
  - Quarter-Fold Greeting Card: Places 4 panels on one sheet with the top two panels rotated 180° so folding twice creates a ready-to-mail card.
  - Multiple Copies Per Sheet (N-up): Tiles Business Cards (10-up on Letter) or Postcards automatically with cut spacing.
  - Tiled Poster: Splits oversized posters across standard Letter/A4 sheets with 0.25 in overlap for taping.
• Pack and Go: Exports one commercial ZIP containing your print-ready PDF, native .mypub source, original high-resolution media files, and a detailed Prepress_Report.txt.
• Design Checker (Review → Design Checker): Always run preflight before exporting to catch Text in Overflow, Empty Text Boxes, Objects Partially Off-Page, Low-Resolution Pictures (<300 DPI), and Disproportionate Scaling."#.into(),
        },
        ManualSection {
            id: "keyboard-shortcuts".into(),
            chapter: "6. Quick Reference".into(),
            title: "Keyboard Shortcuts Cheatsheet".into(),
            keywords: vec!["shortcuts", "keyboard", "hotkeys", "ctrl", "f9", "alt", "nudge", "zoom"].into_iter().map(Into::into).collect(),
            body: r#"File & History:
• Ctrl + N — New publication (Backstage)
• Ctrl + O — Open local .mypub file
• Ctrl + S — Save .mypub file
• Ctrl + P — Open Print & Imposition preview
• Ctrl + Z / Ctrl + Y — Undo / Redo
• Alt + Q — Focus 'Tell me what you want to do' command search

Objects & Layout:
• Ctrl + C / Ctrl + X / Ctrl + V — Copy / Cut / Paste selected objects
• Ctrl + D — Duplicate selected object(s)
• Delete / Backspace — Delete selected object(s)
• Ctrl + A — Select all objects on active page
• Ctrl + G / Ctrl + Shift + G — Group / Ungroup selected objects
• Arrow Keys — Nudge object by 0.05 in (Shift + Arrow for fine 1 pt nudge)
• Escape — Exit text editing, cancel linking mode, or clear selection

View & Navigation:
• F9 — Toggle Zoom between 100% and Whole Page
• Ctrl + Shift + L — Fit Whole Page to window
• Ctrl + Plus / Ctrl + Minus — Zoom In / Zoom Out
• Ctrl + Mouse Wheel — Smooth zoom at cursor
• F1 — Open Help & Reference Manual"#.into(),
        },
    ]
}

/// Instant pure-Rust full-text search over the Reference Manual.
pub fn search_manual(query: &str) -> Vec<ManualSection> {
    let q = query.trim().to_lowercase();
    let all = full_reference_manual();
    if q.is_empty() {
        return all;
    }
    let terms: Vec<&str> = q.split_whitespace().collect();
    all.into_iter()
        .filter(|sec| {
            let hay = format!(
                "{} {} {} {}",
                sec.chapter.to_lowercase(),
                sec.title.to_lowercase(),
                sec.keywords.join(" ").to_lowercase(),
                sec.body.to_lowercase()
            );
            terms.iter().all(|t| hay.contains(t))
        })
        .collect()
}

/// Exports the complete Reference Manual + Tutorial curriculum as a standalone, printable HTML book.
pub fn export_manual_html() -> String {
    let mut html = String::from(
        r#"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><title>MyPublisher — Complete User Manual & Tutorial</title>
<style>
body { font-family: 'Segoe UI', Calibri, Arial, sans-serif; color: #201f1e; max-width: 860px; margin: 40px auto; padding: 0 24px; line-height: 1.6; }
h1 { color: #077568; border-bottom: 3px solid #077568; padding-bottom: 8px; }
h2 { color: #077568; margin-top: 32px; }
h3 { color: #2b579a; margin-top: 20px; }
pre, .body { white-space: pre-wrap; font-family: inherit; }
.module { border: 1px solid #d2d0ce; border-left: 4px solid #077568; padding: 12px 16px; margin: 14px 0; border-radius: 4px; background: #faf9f8; }
@media print { body { margin: 0; max-width: none; } }
</style></head><body>
<h1>MyPublisher — Complete User Manual &amp; Guided Tutorial</h1>
<p><em>Pure-Rust Offline Desktop Publishing Progressive Web App (Office 2019–2021 / Microsoft 365 Edition)</em></p>
"#,
    );

    for sec in full_reference_manual() {
        html.push_str(&format!(
            "<h2>{} — {}</h2><div class=\"body\">{}</div>\n",
            sec.chapter,
            sec.title,
            sec.body.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
        ));
    }

    html.push_str("<h1>Guided Hands-On Tutorial Curriculum (12 Modules)</h1>\n");
    for m in crate::all_tutorial_modules() {
        html.push_str(&format!(
            "<div class=\"module\"><h3>Module {}: {} ({} • {} min)</h3><p>{}</p><ol>",
            m.number, m.title, m.level, m.duration_min, m.summary
        ));
        for st in m.steps {
            html.push_str(&format!(
                "<li><strong>{}</strong>: {} <em>(Tip: {})</em></li>",
                st.title, st.instruction, st.hint
            ));
        }
        html.push_str("</ol></div>\n");
    }

    html.push_str("</body></html>");
    html
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_search_and_html_export_work() {
        let hits = search_manual("cmyk booklet");
        assert!(!hits.is_empty());
        let html = export_manual_html();
        assert!(html.contains("Module 12"));
        assert!(html.contains("Keyboard Shortcuts"));
    }
}
