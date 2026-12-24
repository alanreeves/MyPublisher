use mypub_model::{ActionTag, BusinessInfoSet, ColorScheme, FontScheme, Publication, Rect};
use mypub_templates::create_from_template;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StepVerifier {
    ActionOccurred(ActionTag),
    HasMinObjects(usize),
    HasMinPages(usize),
    HasLinkedStory,
    HasDropCap,
    ColorSchemeNotDefault,
    HasCalendarOrTable,
    PrintModeCmykOrBleed,
    ManualConfirm,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TutorialStep {
    pub title: String,
    pub instruction: String,
    pub hint: String,
    /// Optional DOM element id (e.g. `btn-draw-textbox`) highlighted by the Spotlight overlay.
    pub spotlight_id: Option<String>,
    pub verifier: StepVerifier,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TutorialModule {
    pub id: String,
    pub number: usize,
    pub title: String,
    pub level: String,
    pub duration_min: u32,
    pub summary: String,
    pub starter_template_id: String,
    pub steps: Vec<TutorialStep>,
}

pub fn all_tutorial_modules() -> Vec<TutorialModule> {
    vec![
        TutorialModule {
            id: "mod-01-workspace".into(),
            number: 1,
            title: "Welcome & Workspace Tour".into(),
            level: "Beginner".into(),
            duration_min: 5,
            summary: "Learn the Office 2019–2021 Ribbon, Quick Access Toolbar, Page Navigation pane, Rulers, and Scratch Area.".into(),
            starter_template_id: "blank-letter".into(),
            steps: vec![
                TutorialStep {
                    title: "Draw your first Text Box".into(),
                    instruction: "Click 'Draw Text Box' on the Home tab (or Insert tab) to place a text frame onto Page 1.".into(),
                    hint: "Look for the 'Draw Text Box' button in the Home → Objects group.".into(),
                    spotlight_id: Some("btn-draw-textbox".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::InsertTextBox),
                },
                TutorialStep {
                    title: "Type a headline into your Text Box".into(),
                    instruction: "Double-click the Text Box (or use the inline editor) and edit its text, then click outside or press Escape.".into(),
                    hint: "Selecting a Text Box also reveals the green 'Text Box Tools → Format' contextual tab!".into(),
                    spotlight_id: Some("canvas-viewport".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::EditText),
                },
                TutorialStep {
                    title: "Move or resize using Smart Guides".into(),
                    instruction: "Drag your Text Box near the blue page margin guide and feel it magnetically snap with magenta Smart Guides.".into(),
                    hint: "Drag the body to move, or any of the 8 white square handles to resize.".into(),
                    spotlight_id: Some("canvas-viewport".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::TransformObject),
                },
            ],
        },
        TutorialModule {
            id: "mod-02-flyer".into(),
            number: 2,
            title: "Your First Event Flyer".into(),
            level: "Beginner".into(),
            duration_min: 8,
            summary: "Start from a built-in Flyer template, customize Shapes and WordArt, and align objects cleanly.".into(),
            starter_template_id: "flyer-event".into(),
            steps: vec![
                TutorialStep {
                    title: "Insert an accent Shape".into(),
                    instruction: "Click Home → Shapes (or Insert → Shapes) and insert a Star, Banner, or Rounded Rectangle onto the flyer.".into(),
                    hint: "Try inserting a Ribbon or Starburst to highlight a special date or offer.".into(),
                    spotlight_id: Some("btn-insert-shape".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::InsertShape),
                },
                TutorialStep {
                    title: "Style the Shape with Drawing Tools".into(),
                    instruction: "With your shape selected, open the contextual 'Drawing Tools → Format' tab and change its Shape Fill or Outline.".into(),
                    hint: "Pick a Theme Color so it automatically updates if you switch Color Schemes later.".into(),
                    spotlight_id: Some("tab-ctx-drawing".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::StyleShape),
                },
                TutorialStep {
                    title: "Align or Group objects".into(),
                    instruction: "Use Arrange → Align (or Group) on the Home tab to lock your flyer layout together.".into(),
                    hint: "Align Center horizontally centers any object cleanly between the page margins.".into(),
                    spotlight_id: Some("btn-align-menu".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::AlignOrGroup),
                },
            ],
        },
        TutorialModule {
            id: "mod-03-linked-stories".into(),
            number: 3,
            title: "Mastering Text Boxes & Linked Stories".into(),
            level: "Core DTP".into(),
            duration_min: 10,
            summary: "Flow long articles seamlessly across multiple Text Boxes and pages using Publisher's Create Link workflow.".into(),
            starter_template_id: "blank-letter".into(),
            steps: vec![
                TutorialStep {
                    title: "Create a second Text Box".into(),
                    instruction: "Insert an empty Text Box beside the overflowing story box so your article has somewhere to continue.".into(),
                    hint: "Notice the red '...' overflow indicator at the bottom-right corner of the first box!".into(),
                    spotlight_id: Some("btn-draw-textbox".into()),
                    verifier: StepVerifier::HasMinObjects(2),
                },
                TutorialStep {
                    title: "Link the two Text Boxes".into(),
                    instruction: "Select the first (overflowing) Text Box, go to 'Text Box Tools → Format', click 'Create Link', and then click your second Text Box.".into(),
                    hint: "Your cursor switches to link mode and highlights valid target frames in teal.".into(),
                    spotlight_id: Some("btn-create-link".into()),
                    verifier: StepVerifier::HasLinkedStory,
                },
            ],
        },
        TutorialModule {
            id: "mod-04-typography".into(),
            number: 4,
            title: "Typography, Drop Caps & Text Styles".into(),
            level: "Core DTP".into(),
            duration_min: 8,
            summary: "Apply editorial Drop Caps, multi-column text boxes, Text Styles, and Text Wrapping around illustrations.".into(),
            starter_template_id: "newsletter".into(),
            steps: vec![
                TutorialStep {
                    title: "Apply a Text Style".into(),
                    instruction: "Select a Text Box and choose a style (such as Heading 1, Title, or Pull Quote) from the Home → Styles gallery.".into(),
                    hint: "Styles keep typography uniform across long multi-page publications.".into(),
                    spotlight_id: Some("gallery-styles".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::ApplyStyle),
                },
                TutorialStep {
                    title: "Add an editorial Drop Cap".into(),
                    instruction: "With a Text Box selected, open 'Text Box Tools → Format' and click 'Drop Cap' to enlarge the opening letter across 3 lines.".into(),
                    hint: "Drop Caps instantly give newsletters and magazines an editorial polish.".into(),
                    spotlight_id: Some("btn-drop-cap".into()),
                    verifier: StepVerifier::HasDropCap,
                },
                TutorialStep {
                    title: "Change Text Wrapping on an object".into(),
                    instruction: "Select a Shape or Picture and change its Wrap Text setting (Square, Tight, Top & Bottom, or None) from the Home → Arrange group.".into(),
                    hint: "Text automatically reflows around overlapping objects based on their Wrap Mode.".into(),
                    spotlight_id: Some("btn-wrap-text".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::ChangeWrapMode),
                },
            ],
        },
        TutorialModule {
            id: "mod-05-pictures".into(),
            number: 5,
            title: "Pictures & the Scratch Area".into(),
            level: "Core DTP".into(),
            duration_min: 8,
            summary: "Insert photos, use Picture Placeholders, park images on the gray Scratch Area, crop to shape, and inspect DPI.".into(),
            starter_template_id: "flyer-event".into(),
            steps: vec![
                TutorialStep {
                    title: "Insert a Picture or Picture Placeholder".into(),
                    instruction: "Go to the Insert tab and click 'Pictures' (to upload an image) or 'Picture Placeholder' to reserve a photo frame.".into(),
                    hint: "You can also drag images off the page onto the gray Scratch Area to stage them.".into(),
                    spotlight_id: Some("btn-insert-picture".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::InsertPicture),
                },
                TutorialStep {
                    title: "Crop or Style the Picture".into(),
                    instruction: "Select the picture, open 'Picture Tools → Format', and apply a Crop, Crop to Shape (e.g., Oval), or Recolor effect.".into(),
                    hint: "Picture Tools gives you non-destructive cropping and Brightness/Contrast adjustments.".into(),
                    spotlight_id: Some("tab-ctx-picture".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::CropPicture),
                },
            ],
        },
        TutorialModule {
            id: "mod-06-building-blocks".into(),
            number: 6,
            title: "WordArt & Building Blocks".into(),
            level: "Core DTP".into(),
            duration_min: 7,
            summary: "Accelerate layouts with WordArt, Page Parts, Borders & Accents, Advertisements, and the Dynamic Calendar Generator.".into(),
            starter_template_id: "blank-letter".into(),
            steps: vec![
                TutorialStep {
                    title: "Insert Stylized WordArt".into(),
                    instruction: "Open the Insert tab and click 'WordArt' to drop a warped, gradient headline onto the page.".into(),
                    hint: "WordArt shapes automatically inherit your publication's active Color Scheme.".into(),
                    spotlight_id: Some("btn-insert-wordart".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::InsertWordArt),
                },
                TutorialStep {
                    title: "Insert a Building Block".into(),
                    instruction: "Click Insert → Building Blocks (Page Parts, Borders & Accents, or Advertisements) to add a reusable layout component.".into(),
                    hint: "Try inserting a Pull Quote Callout or a Clip-Out Coupon!".into(),
                    spotlight_id: Some("btn-building-blocks".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::InsertBuildingBlock),
                },
                TutorialStep {
                    title: "Generate a Dynamic Calendar".into(),
                    instruction: "Click Insert → Calendars to auto-generate a formatted month calendar grid for any month and year.".into(),
                    hint: "Generated calendars are real editable Tables styled with your Color Scheme.".into(),
                    spotlight_id: Some("btn-insert-calendar".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::InsertCalendar),
                },
            ],
        },
        TutorialModule {
            id: "mod-07-tables".into(),
            number: 7,
            title: "Designing Tables & Price Lists".into(),
            level: "Core DTP".into(),
            duration_min: 7,
            summary: "Create tables for schedules, invoices, and menus, then add rows/columns and merge cells using Table Tools.".into(),
            starter_template_id: "invoice".into(),
            steps: vec![
                TutorialStep {
                    title: "Insert a new Table".into(),
                    instruction: "Click Insert → Table (or Home → Table) to place a banded table onto the page.".into(),
                    hint: "Selecting any table reveals the contextual 'Table Tools' tab.".into(),
                    spotlight_id: Some("btn-insert-table".into()),
                    verifier: StepVerifier::HasCalendarOrTable,
                },
                TutorialStep {
                    title: "Modify rows, columns, or cell text".into(),
                    instruction: "With the table selected, open 'Table Tools' and insert a row, merge header cells, or edit a cell's contents.".into(),
                    hint: "Use Merge Cells to create full-width table title banners.".into(),
                    spotlight_id: Some("tab-ctx-table".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::EditTable),
                },
            ],
        },
        TutorialModule {
            id: "mod-08-master-pages".into(),
            number: 8,
            title: "Multi-Page Layouts & Master Pages".into(),
            level: "Intermediate".into(),
            duration_min: 9,
            summary: "Build consistent newsletters and booklets with Two-Page Spreads, Master Pages, Headers/Footers, and automatic Page Numbers.".into(),
            starter_template_id: "newsletter".into(),
            steps: vec![
                TutorialStep {
                    title: "Add a new Page".into(),
                    instruction: "Click Insert → Insert Page (or right-click in the left Page Navigation pane) to add Page 3.".into(),
                    hint: "Watch how the new page automatically inherits Master A's header and footer!".into(),
                    spotlight_id: Some("btn-insert-page".into()),
                    verifier: StepVerifier::HasMinPages(3),
                },
                TutorialStep {
                    title: "Edit the Master Page".into(),
                    instruction: "Switch to View → Master Page (or Page Design → Master Pages → Edit Master Pages), update the Header/Footer text or page number token `#`, and close Master Page view.".into(),
                    hint: "The `#` symbol automatically renders as the live page number on every page.".into(),
                    spotlight_id: Some("btn-master-view".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::EditMasterPage),
                },
            ],
        },
        TutorialModule {
            id: "mod-09-schemes".into(),
            number: 9,
            title: "Instant Rebranding with Schemes & Business Info".into(),
            level: "Intermediate".into(),
            duration_min: 6,
            summary: "Restyle an entire multi-page publication in one click with Color Schemes, Font Schemes, and Business Information sets.".into(),
            starter_template_id: "brochure-trifold".into(),
            steps: vec![
                TutorialStep {
                    title: "Apply a new Color Scheme".into(),
                    instruction: "Open the 'Page Design' tab and select any new Color Scheme (such as Berry, Midnight, or Emerald) from the Schemes gallery.".into(),
                    hint: "Every scheme-linked banner, heading, shape, and table updates simultaneously!".into(),
                    spotlight_id: Some("tab-page-design".into()),
                    verifier: StepVerifier::ColorSchemeNotDefault,
                },
                TutorialStep {
                    title: "Switch the Font Scheme".into(),
                    instruction: "Choose a different Font Scheme (e.g., Classic Editorial or Executive) in Page Design → Schemes.".into(),
                    hint: "Font Schemes pair complementary Heading and Body fonts across all stories.".into(),
                    spotlight_id: Some("select-font-scheme".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::ApplyFontScheme),
                },
                TutorialStep {
                    title: "Customize Business Information".into(),
                    instruction: "Click Insert → Business Information to update your organization name, phone, email, and tagline.".into(),
                    hint: "Saved Business Information automatically populates new Business Cards, Invoices, and Brochures.".into(),
                    spotlight_id: Some("btn-business-info".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::UpdateBusinessInfo),
                },
            ],
        },
        TutorialModule {
            id: "mod-10-mail-merge".into(),
            number: 10,
            title: "Mail Merge & Catalog Merge".into(),
            level: "Advanced".into(),
            duration_min: 10,
            summary: "Personalize postcards, certificates, and product catalogs from CSV/JSON lists using Merge Fields and Live Preview.".into(),
            starter_template_id: "postcard".into(),
            steps: vec![
                TutorialStep {
                    title: "Insert a Merge Field".into(),
                    instruction: "Open the 'Mailings' tab, select a Text Box, and click 'Insert Merge Field' (or Address Block / Greeting Line).".into(),
                    hint: "Merge fields appear wrapped in chevrons like «FirstName».".into(),
                    spotlight_id: Some("tab-mailings".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::InsertMergeField),
                },
                TutorialStep {
                    title: "Preview Merged Results".into(),
                    instruction: "Click 'Preview Results' on the Mailings tab and step through recipients with the Next/Previous buttons.".into(),
                    hint: "You can also import your own CSV or JSON recipient list via Select Recipients.".into(),
                    spotlight_id: Some("btn-merge-preview".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::ToggleMailMergePreview),
                },
                TutorialStep {
                    title: "Finish & Merge to New Publication".into(),
                    instruction: "Click 'Merge to New Publication' to generate personalized pages for every included recipient!".into(),
                    hint: "For repeating product grids, use a Catalog Merge Area on Page 1.".into(),
                    spotlight_id: Some("btn-merge-finish".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::ExecuteMailMerge),
                },
            ],
        },
        TutorialModule {
            id: "mod-11-preflight".into(),
            number: 11,
            title: "Preflight: Design Checker & Spell Check".into(),
            level: "Advanced".into(),
            duration_min: 6,
            summary: "Catch overflowing text, off-page objects, low-DPI images, and spelling mistakes before sending to print.".into(),
            starter_template_id: "newsletter".into(),
            steps: vec![
                TutorialStep {
                    title: "Run the Design Checker".into(),
                    instruction: "Open the 'Review' tab and click 'Design Checker' to inspect your publication for print issues.".into(),
                    hint: "Click any flagged issue to jump straight to that object, or click Quick Fix.".into(),
                    spotlight_id: Some("btn-design-checker".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::RunDesignChecker),
                },
                TutorialStep {
                    title: "Run Offline Spell Check".into(),
                    instruction: "Click Review → Spelling to audit all stories offline and review suggested corrections.".into(),
                    hint: "You can add specialized brand terms to your custom dictionary.".into(),
                    spotlight_id: Some("btn-spell-check".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::RunSpellCheck),
                },
            ],
        },
        TutorialModule {
            id: "mod-12-prepress".into(),
            number: 12,
            title: "Printing, Booklets & Commercial CMYK PDF".into(),
            level: "Pro Prepress".into(),
            duration_min: 10,
            summary: "Configure CMYK color mode, Bleed, Crop Marks, Booklet Imposition, and Pack and Go commercial printer bundles.".into(),
            starter_template_id: "booklet-8p".into(),
            steps: vec![
                TutorialStep {
                    title: "Enable Bleed, Crop Marks & CMYK".into(),
                    instruction: "Open File → Export (or Print), enable CMYK Commercial Color Mode, Bleed, and Crop Marks.".into(),
                    hint: "Booklet templates automatically impose pages into saddle-stitch pairs [4,1] and [2,3].".into(),
                    spotlight_id: Some("btn-file-tab".into()),
                    verifier: StepVerifier::PrintModeCmykOrBleed,
                },
                TutorialStep {
                    title: "Export a Print-Ready PDF".into(),
                    instruction: "Click 'Create Print-Ready PDF' to download your pure-Rust CMYK PDF complete with TrimBox, BleedBox, and Crop Marks.".into(),
                    hint: "You can also click 'Pack and Go' to bundle PDF + .mypub + media + Prepress Report in one ZIP.".into(),
                    spotlight_id: Some("btn-export-pdf".into()),
                    verifier: StepVerifier::ActionOccurred(ActionTag::ExportPdf),
                },
            ],
        },
    ]
}

/// Generates a tailored starter `Publication` for any interactive tutorial module.
pub fn build_lesson_starter(module_id: &str) -> Publication {
    let cs = ColorScheme::office_teal();
    let fs = FontScheme::default();
    let biz = BusinessInfoSet::default();

    if module_id == "mod-03-linked-stories" {
        let mut doc = create_from_template("blank-letter", cs, fs, biz);
        doc.title = "Tutorial 3 — Linked Stories Practice".into();
        let story_text = "LINKED STORIES EXERCISE\n\nThis text box is deliberately too small to hold the entire article, triggering Microsoft Publisher's signature red '...' Text in Overflow indicator at the bottom-right corner.\n\nIn desktop publishing, you never have to manually cut and paste text between columns or pages. Instead, draw a second Text Box, select this first box, open Text Box Tools → Format, click Create Link, and click the new empty frame!\n\nOnce linked, text flows smoothly from Frame 1 into Frame 2. Whenever you edit a sentence or resize either box, the entire story reflows automatically across every linked frame in the chain.".to_string();
        doc.add_text_box(0, Rect::from_inches(0.6, 0.7, 3.2, 2.2), story_text);
        return doc;
    }

    let mods = all_tutorial_modules();
    let template_id = mods
        .iter()
        .find(|m| m.id == module_id)
        .map(|m| m.starter_template_id.as_str())
        .unwrap_or("blank-letter");
    let mut doc = create_from_template(template_id, cs, fs, biz);
    if let Some(m) = mods.iter().find(|m| m.id == module_id) {
        doc.title = format!("Tutorial {} — {}", m.number, m.title);
    }
    doc
}

/// Evaluates whether a tutorial step is satisfied by the current publication + command action log.
pub fn is_step_complete(verifier: &StepVerifier, doc: &Publication, actions: &[ActionTag]) -> bool {
    match verifier {
        StepVerifier::ActionOccurred(tag) => actions.contains(tag),
        StepVerifier::HasMinObjects(n) => doc.pages.iter().map(|p| p.objects.len()).sum::<usize>() >= *n,
        StepVerifier::HasMinPages(n) => doc.pages.len() >= *n,
        StepVerifier::HasLinkedStory => doc.stories.values().any(|s| s.linked_frames.len() >= 2),
        StepVerifier::HasDropCap => doc.stories.values().any(|s| s.paragraphs.iter().any(|p| p.drop_cap.is_some())),
        StepVerifier::ColorSchemeNotDefault => doc.color_scheme.name != "Office",
        StepVerifier::HasCalendarOrTable => doc.pages.iter().any(|p| p.objects.iter().any(|o| o.is_table())),
        StepVerifier::PrintModeCmykOrBleed => {
            doc.print_settings.include_bleed
                || doc.print_settings.crop_marks
                || doc.print_settings.color_mode != mypub_model::ColorMode::Rgb
        }
        StepVerifier::ManualConfirm => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_twelve_modules_build_valid_starters() {
        let mods = all_tutorial_modules();
        assert_eq!(mods.len(), 12);
        for m in &mods {
            let doc = build_lesson_starter(&m.id);
            assert!(!doc.pages.is_empty());
            assert!(!m.steps.is_empty());
        }
    }
}
