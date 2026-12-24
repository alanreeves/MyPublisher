use leptos::prelude::*;
use mypub_io::{execute_catalog_merge, execute_mail_merge};
use mypub_layout::{AlignOp, ZOrderOp};
use mypub_model::{
    ActionTag, Color, Emu, FillStyle, ListSpec, Margins, ObjectKind, Orientation, RecolorMode,
    SchemeColorSlot, ShapeKind, TextAlign, TextFitMode, VerticalAlign, WordArtWarp, WrapMode,
};
use mypub_templates::{
    built_in_color_schemes, built_in_font_schemes, built_in_page_sizes, BuildingBlockKind,
};
use wasm_bindgen::JsCast;
use crate::state::{AppState, BackstageSection, RibbonTab, TaskPane};

#[component]
pub fn TitleBar() -> impl IntoView {
    let app = expect_context::<AppState>();

    let tell_me_commands = move || {
        let q = app.tell_me_query.get().trim().to_lowercase();
        if q.is_empty() {
            return Vec::<(&'static str, &'static str, &'static str)>::new();
        }
        let all = vec![
            ("Draw Text Box", "Home → Objects", "textbox"),
            ("Insert Shape (Rounded Rectangle)", "Insert → Shapes", "shape"),
            ("Insert Picture Placeholder", "Insert → Illustrations", "picture"),
            ("Insert Table (4×4)", "Insert → Tables", "table"),
            ("Insert WordArt", "Insert → Text", "wordart"),
            ("Insert Calendar (Dec 2026)", "Insert → Building Blocks", "calendar"),
            ("Run Design Checker", "Review → Design Checker", "design_check"),
            ("Run Offline Spell Check", "Review → Proofing", "spell"),
            ("Export Print-Ready PDF (CMYK)", "File → Export", "pdf"),
            ("Pack and Go Commercial ZIP", "File → Export", "pack"),
            ("Edit Master Pages", "View → Master Page", "master"),
            ("Mail Merge & Recipient List", "Mailings → Start", "mail"),
            ("Business Information Set", "Insert → Text", "biz"),
            ("Open Interactive Tutorial", "Help → Learn", "tutorial"),
            ("Open Searchable Reference Manual", "Help → Learn", "manual"),
        ];
        all.into_iter()
            .filter(|(name, loc, _)| name.to_lowercase().contains(&q) || loc.to_lowercase().contains(&q))
            .collect()
    };

    view! {
        <div class="title-bar">
            <div class="qat">
                <button class="qat-btn" title="Save (.mypub) [Ctrl+S]" on:click=move |_| app.export_mypub_file()>"💾"</button>
                <button class="qat-btn" title="Undo [Ctrl+Z]"
                    prop:disabled=move || !app.stack.with(|s| s.can_undo())
                    on:click=move |_| app.undo()>"↩"</button>
                <button class="qat-btn" title="Redo [Ctrl+Y]"
                    prop:disabled=move || !app.stack.with(|s| s.can_redo())
                    on:click=move |_| app.redo()>"↪"</button>
                <button class="qat-btn" title="Print & Imposition Preview [Ctrl+P]"
                    on:click=move |_| { app.backstage_section.set(BackstageSection::Print); app.backstage_open.set(true); }>"🖨️"</button>
                <span class="doc-title" style="margin-left:8px;">
                    {move || {
                        let dirty = if app.stack.with(|s| s.is_dirty()) { " •" } else { "" };
                        format!("{}{dirty} — MyPublisher", app.doc.with(|d| d.title.clone()))
                    }}
                </span>
            </div>

            <div class="tell-me-wrap">
                <input id="tell-me-input" class="tell-me-input"
                    placeholder="🔍 Tell me what you want to do (Alt+Q)"
                    prop:value=move || app.tell_me_query.get()
                    on:input=move |ev| app.tell_me_query.set(event_target_value(&ev)) />
                <Show when=move || !tell_me_commands().is_empty()>
                    <div class="tell-me-dropdown">
                        {move || tell_me_commands().into_iter().map(|(label, group, cmd)| {
                            view! {
                                <div class="tell-me-item" on:click=move |_| {
                                    app.tell_me_query.set(String::new());
                                    match cmd {
                                        "textbox" => app.insert_text_box(),
                                        "shape" => app.insert_shape(ShapeKind::RoundedRect),
                                        "picture" => app.insert_picture_placeholder(),
                                        "table" => app.insert_table(4, 4),
                                        "wordart" => app.insert_wordart("MYPUBLISHER", WordArtWarp::ArchUp),
                                        "calendar" => app.insert_calendar_action(2026, 12, false),
                                        "design_check" => app.run_design_check(),
                                        "spell" => app.run_spell_check(),
                                        "pdf" => app.export_pdf_file(),
                                        "pack" => app.export_pack_and_go_file(),
                                        "master" => {
                                            app.doc.update(|d| d.view.master_page_view = !d.view.master_page_view);
                                            app.active_tab.set(RibbonTab::CtxMasterPage);
                                            app.bump_render();
                                        }
                                        "mail" => { app.active_tab.set(RibbonTab::Mailings); app.task_pane.set(TaskPane::MailMerge); }
                                        "biz" => app.task_pane.set(TaskPane::BusinessInfo),
                                        "tutorial" => app.task_pane.set(TaskPane::Tutorial),
                                        "manual" => app.task_pane.set(TaskPane::Manual),
                                        _ => {}
                                    }
                                }>
                                    <strong>{label}</strong>
                                    <span style="color:#605e5c; font-size:11px;">{group}</span>
                                </div>
                            }
                        }).collect_view()}
                    </div>
                </Show>
            </div>

            <div class="title-right">
                <button class="title-pill" on:click=move |_| app.task_pane.set(TaskPane::Tutorial)>"🎓 Guided Tutorial"</button>
                <button class="title-pill" on:click=move |_| app.task_pane.set(TaskPane::Manual)>"📖 Manual (F1)"</button>
            </div>
        </div>
    }
}

#[component]
pub fn RibbonTabsBar() -> impl IntoView {
    let app = expect_context::<AppState>();
    let spot = move |id: &'static str| app.active_spotlight_id().as_deref() == Some(id);

    view! {
        <div class="ribbon-tabs">
            <button id="btn-file-tab" class="ribbon-file-btn" class:spotlight-pulse=move || spot("btn-file-tab")
                on:click=move |_| { app.backstage_section.set(BackstageSection::New); app.backstage_open.set(true); }>"File"</button>
            <button class="ribbon-tab" class:active=move || app.active_tab.get() == RibbonTab::Home
                on:click=move |_| app.active_tab.set(RibbonTab::Home)>"Home"</button>
            <button class="ribbon-tab" class:active=move || app.active_tab.get() == RibbonTab::Insert
                on:click=move |_| app.active_tab.set(RibbonTab::Insert)>"Insert"</button>
            <button id="tab-page-design" class="ribbon-tab" class:active=move || app.active_tab.get() == RibbonTab::PageDesign
                class:spotlight-pulse=move || spot("tab-page-design")
                on:click=move |_| app.active_tab.set(RibbonTab::PageDesign)>"Page Design"</button>
            <button id="tab-mailings" class="ribbon-tab" class:active=move || app.active_tab.get() == RibbonTab::Mailings
                class:spotlight-pulse=move || spot("tab-mailings")
                on:click=move |_| app.active_tab.set(RibbonTab::Mailings)>"Mailings"</button>
            <button class="ribbon-tab" class:active=move || app.active_tab.get() == RibbonTab::Review
                on:click=move |_| app.active_tab.set(RibbonTab::Review)>"Review"</button>
            <button class="ribbon-tab" class:active=move || app.active_tab.get() == RibbonTab::View
                on:click=move |_| app.active_tab.set(RibbonTab::View)>"View"</button>
            <button class="ribbon-tab" class:active=move || app.active_tab.get() == RibbonTab::Help
                on:click=move |_| app.active_tab.set(RibbonTab::Help)>"Help / Learn"</button>

            // Dynamic Contextual Tabs matching Microsoft Publisher
            <Show when=move || app.primary_selected_object().map(|o| o.is_text_box()).unwrap_or(false)>
                <button class="ribbon-tab ctx-text" class:active=move || app.active_tab.get() == RibbonTab::CtxTextBox
                    on:click=move |_| app.active_tab.set(RibbonTab::CtxTextBox)>"Text Box Tools: Format"</button>
            </Show>
            <Show when=move || app.primary_selected_object().map(|o| o.is_shape() || o.is_wordart()).unwrap_or(false)>
                <button id="tab-ctx-drawing" class="ribbon-tab ctx-draw" class:active=move || app.active_tab.get() == RibbonTab::CtxDrawing
                    class:spotlight-pulse=move || spot("tab-ctx-drawing")
                    on:click=move |_| app.active_tab.set(RibbonTab::CtxDrawing)>"Drawing Tools: Format"</button>
            </Show>
            <Show when=move || app.primary_selected_object().map(|o| o.is_picture()).unwrap_or(false)>
                <button id="tab-ctx-picture" class="ribbon-tab ctx-pic" class:active=move || app.active_tab.get() == RibbonTab::CtxPicture
                    class:spotlight-pulse=move || spot("tab-ctx-picture")
                    on:click=move |_| app.active_tab.set(RibbonTab::CtxPicture)>"Picture Tools: Format"</button>
            </Show>
            <Show when=move || app.primary_selected_object().map(|o| o.is_table()).unwrap_or(false)>
                <button id="tab-ctx-table" class="ribbon-tab ctx-table" class:active=move || app.active_tab.get() == RibbonTab::CtxTable
                    class:spotlight-pulse=move || spot("tab-ctx-table")
                    on:click=move |_| app.active_tab.set(RibbonTab::CtxTable)>"Table Tools: Layout & Design"</button>
            </Show>
            <Show when=move || app.doc.with(|d| d.view.master_page_view)>
                <button class="ribbon-tab ctx-master" class:active=move || app.active_tab.get() == RibbonTab::CtxMasterPage
                    on:click=move |_| app.active_tab.set(RibbonTab::CtxMasterPage)>"Master Page"</button>
            </Show>
        </div>
    }
}

#[component]
pub fn RibbonBody() -> impl IntoView {
    let app = expect_context::<AppState>();
    view! {
        <div class="ribbon-body">
            {move || match app.active_tab.get() {
                RibbonTab::Home => view! { <HomeRibbon /> }.into_any(),
                RibbonTab::Insert => view! { <InsertRibbon /> }.into_any(),
                RibbonTab::PageDesign => view! { <PageDesignRibbon /> }.into_any(),
                RibbonTab::Mailings => view! { <MailingsRibbon /> }.into_any(),
                RibbonTab::Review => view! { <ReviewRibbon /> }.into_any(),
                RibbonTab::View => view! { <ViewRibbon /> }.into_any(),
                RibbonTab::Help => view! { <HelpRibbon /> }.into_any(),
                RibbonTab::CtxTextBox => view! { <CtxTextBoxRibbon /> }.into_any(),
                RibbonTab::CtxDrawing => view! { <CtxDrawingRibbon /> }.into_any(),
                RibbonTab::CtxPicture => view! { <CtxPictureRibbon /> }.into_any(),
                RibbonTab::CtxTable => view! { <CtxTableRibbon /> }.into_any(),
                RibbonTab::CtxMasterPage => view! { <CtxMasterPageRibbon /> }.into_any(),
            }}
        </div>
    }
}

#[component]
fn HomeRibbon() -> impl IntoView {
    let app = expect_context::<AppState>();
    let spot = move |id: &'static str| app.active_spotlight_id().as_deref() == Some(id);
    let scheme = move || app.doc.with(|d| d.color_scheme.clone());

    view! {
        // Clipboard
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <button class="rb-large" on:click=move |_| app.paste_clipboard()><span class="ico">"📋"</span><span>"Paste"</span></button>
                <div class="rb-col">
                    <button class="rb-small" on:click=move |_| { app.copy_selected(); app.delete_selected(); }>"✂ Cut"</button>
                    <button class="rb-small" on:click=move |_| app.copy_selected()>"📄 Copy"</button>
                    <button class="rb-small" class:active=move || app.format_painter_source.get().is_some()
                        on:click=move |_| {
                            if let Some(obj) = app.primary_selected_object() {
                                app.format_painter_source.set(Some(obj));
                                app.notify("Format Painter armed — click another object");
                            }
                        }>"🖌 Format Painter"</button>
                </div>
            </div>
            <div class="ribbon-group-label">"Clipboard"</div>
        </div>

        // Font
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <div class="rb-col">
                    <div class="rb-row">
                        <select class="rb-select" style="width:118px;"
                            on:change=move |ev| {
                                let fam = event_target_value(&ev);
                                app.mutate_selected_story("Change Font", ActionTag::EditText, |st| {
                                    for p in &mut st.paragraphs { for r in &mut p.runs { r.font_family = Some(fam.clone()); } }
                                });
                            }>
                            <option value="Calibri, Segoe UI, Arial, sans-serif">"Calibri"</option>
                            <option value="Segoe UI, Arial, sans-serif">"Segoe UI"</option>
                            <option value="Georgia, serif">"Georgia"</option>
                            <option value="Cambria, Georgia, serif">"Cambria"</option>
                            <option value="Times New Roman, serif">"Times New Roman"</option>
                            <option value="Arial, sans-serif">"Arial"</option>
                            <option value="Impact, Arial Black, sans-serif">"Impact"</option>
                            <option value="Consolas, monospace">"Consolas"</option>
                        </select>
                        <select class="rb-select" style="width:52px;"
                            on:change=move |ev| {
                                if let Ok(sz) = event_target_value(&ev).parse::<f32>() {
                                    app.mutate_selected_story("Change Font Size", ActionTag::EditText, |st| {
                                        for p in &mut st.paragraphs { for r in &mut p.runs { r.font_size_pt = Some(sz); } }
                                    });
                                }
                            }>
                            {[8, 9, 10, 11, 12, 14, 16, 18, 20, 24, 28, 36, 48, 72].into_iter().map(|s| view! {
                                <option value=s.to_string() selected=s==11>{s}</option>
                            }).collect_view()}
                        </select>
                    </div>
                    <div class="rb-row">
                        <button class="rb-small" title="Bold" on:click=move |_| app.mutate_selected_story("Toggle Bold", ActionTag::EditText, |st| {
                            let cur = st.paragraphs.first().and_then(|p| p.runs.first()).and_then(|r| r.bold).unwrap_or(false);
                            for p in &mut st.paragraphs { for r in &mut p.runs { r.bold = Some(!cur); } }
                        })><strong>"B"</strong></button>
                        <button class="rb-small" title="Italic" on:click=move |_| app.mutate_selected_story("Toggle Italic", ActionTag::EditText, |st| {
                            let cur = st.paragraphs.first().and_then(|p| p.runs.first()).and_then(|r| r.italic).unwrap_or(false);
                            for p in &mut st.paragraphs { for r in &mut p.runs { r.italic = Some(!cur); } }
                        })><em>"I"</em></button>
                        <button class="rb-small" title="Underline" on:click=move |_| app.mutate_selected_story("Toggle Underline", ActionTag::EditText, |st| {
                            let cur = st.paragraphs.first().and_then(|p| p.runs.first()).and_then(|r| r.underline).unwrap_or(false);
                            for p in &mut st.paragraphs { for r in &mut p.runs { r.underline = Some(!cur); } }
                        })><u>"U"</u></button>
                        <button class="rb-small" title="All Caps" on:click=move |_| app.mutate_selected_story("Toggle All Caps", ActionTag::EditText, |st| {
                            let cur = st.paragraphs.first().and_then(|p| p.runs.first()).and_then(|r| r.all_caps).unwrap_or(false);
                            for p in &mut st.paragraphs { for r in &mut p.runs { r.all_caps = Some(!cur); } }
                        })>"AA"</button>
                        <div class="swatch-row" style="margin-left:4px;">
                            {[SchemeColorSlot::TextDark, SchemeColorSlot::Main, SchemeColorSlot::Accent1, SchemeColorSlot::Accent2].into_iter().map(|slot| {
                                view! {
                                    <span class="swatch" title=format!("Font Color: {}", slot.label())
                                        style=move || format!("background:{};", Color::scheme(slot).to_css(&scheme()))
                                        on:click=move |_| app.mutate_selected_story("Font Color", ActionTag::EditText, |st| {
                                            for p in &mut st.paragraphs { for r in &mut p.runs { r.color = Some(Color::scheme(slot)); } }
                                        }) />
                                }
                            }).collect_view()}
                        </div>
                    </div>
                </div>
            </div>
            <div class="ribbon-group-label">"Font"</div>
        </div>

        // Paragraph
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <div class="rb-col">
                    <div class="rb-row">
                        <button class="rb-small" title="Bullets" on:click=move |_| app.mutate_selected_story("Toggle Bullets", ActionTag::EditText, |st| {
                            for p in &mut st.paragraphs {
                                p.list = if matches!(p.list, ListSpec::Bullet { .. }) { ListSpec::None } else { ListSpec::Bullet { glyph: '•' } };
                            }
                        })>"• List"</button>
                        <button class="rb-small" title="Numbering" on:click=move |_| app.mutate_selected_story("Toggle Numbering", ActionTag::EditText, |st| {
                            for p in &mut st.paragraphs {
                                p.list = if matches!(p.list, ListSpec::Numbered { .. }) { ListSpec::None } else { ListSpec::Numbered { start: 1 } };
                            }
                        })>"1. Num"</button>
                        <button class="rb-small" title="Show/Hide Non-Printing Marks (¶)"
                            class:active=move || app.doc.with(|d| d.view.show_non_printing)
                            on:click=move |_| { app.doc.update(|d| d.view.show_non_printing = !d.view.show_non_printing); app.bump_render(); }>"¶"</button>
                    </div>
                    <div class="rb-row">
                        <button class="rb-small" title="Align Left" on:click=move |_| app.mutate_selected_story("Align Left", ActionTag::EditText, |st| { for p in &mut st.paragraphs { p.align = Some(TextAlign::Left); } })>"⫷ L"</button>
                        <button class="rb-small" title="Center" on:click=move |_| app.mutate_selected_story("Align Center", ActionTag::EditText, |st| { for p in &mut st.paragraphs { p.align = Some(TextAlign::Center); } })>"⫶ C"</button>
                        <button class="rb-small" title="Align Right" on:click=move |_| app.mutate_selected_story("Align Right", ActionTag::EditText, |st| { for p in &mut st.paragraphs { p.align = Some(TextAlign::Right); } })>"⫸ R"</button>
                        <button class="rb-small" title="Justify" on:click=move |_| app.mutate_selected_story("Justify", ActionTag::EditText, |st| { for p in &mut st.paragraphs { p.align = Some(TextAlign::Justify); } })>"☰ J"</button>
                    </div>
                </div>
            </div>
            <div class="ribbon-group-label">"Paragraph"</div>
        </div>

        // Styles Gallery
        <div id="gallery-styles" class="ribbon-group" class:spotlight-pulse=move || spot("gallery-styles")>
            <div class="ribbon-group-controls">
                <div class="rb-col">
                    <div class="rb-row">
                        <button class="rb-small" on:click=move |_| app.apply_text_style("Normal")>"Normal"</button>
                        <button class="rb-small" on:click=move |_| app.apply_text_style("Title")><strong>"Title"</strong></button>
                        <button class="rb-small" on:click=move |_| app.apply_text_style("Heading 1")><strong>"Heading 1"</strong></button>
                    </div>
                    <div class="rb-row">
                        <button class="rb-small" on:click=move |_| app.apply_text_style("Heading 2")>"Heading 2"</button>
                        <button class="rb-small" on:click=move |_| app.apply_text_style("Pull Quote")><em>"Pull Quote"</em></button>
                        <button class="rb-small" on:click=move |_| app.apply_text_style("Caption")>"Caption"</button>
                    </div>
                </div>
            </div>
            <div class="ribbon-group-label">"Styles"</div>
        </div>

        // Objects
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <button id="btn-draw-textbox" class="rb-large" class:spotlight-pulse=move || spot("btn-draw-textbox")
                    on:click=move |_| app.insert_text_box()><span class="ico">"🔤"</span><span>"Draw Text Box"</span></button>
                <button class="rb-large" on:click=move |_| app.insert_picture_placeholder()><span class="ico">"🖼️"</span><span>"Picture"</span></button>
                <button class="rb-large" on:click=move |_| app.insert_table(4, 3)><span class="ico">"▦"</span><span>"Table"</span></button>
                <button id="btn-insert-shape" class="rb-large" class:spotlight-pulse=move || spot("btn-insert-shape")
                    on:click=move |_| app.insert_shape(ShapeKind::RoundedRect)><span class="ico">"🔷"</span><span>"Shapes"</span></button>
            </div>
            <div class="ribbon-group-label">"Objects"</div>
        </div>

        // Arrange
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <div class="rb-col">
                    <div class="rb-row">
                        <select id="btn-wrap-text" class="rb-select" class:spotlight-pulse=move || spot("btn-wrap-text")
                            on:change=move |ev| {
                                let m = match event_target_value(&ev).as_str() {
                                    "none" => WrapMode::None,
                                    "tight" => WrapMode::Tight,
                                    "through" => WrapMode::Through,
                                    "topbot" => WrapMode::TopAndBottom,
                                    _ => WrapMode::Square,
                                };
                                app.set_wrap_mode(m);
                            }>
                            <option value="square">"Wrap: Square"</option>
                            <option value="tight">"Wrap: Tight"</option>
                            <option value="through">"Wrap: Through"</option>
                            <option value="topbot">"Wrap: Top & Bottom"</option>
                            <option value="none">"Wrap: None"</option>
                        </select>
                        <button class="rb-small" on:click=move |_| app.reorder_selected(ZOrderOp::BringToFront)>"⬆ Front"</button>
                        <button class="rb-small" on:click=move |_| app.reorder_selected(ZOrderOp::SendToBack)>"⬇ Back"</button>
                    </div>
                    <div class="rb-row">
                        <button id="btn-align-menu" class="rb-small" class:spotlight-pulse=move || spot("btn-align-menu")
                            on:click=move |_| app.align_selected(AlignOp::CenterH)>"⫶ Center H"</button>
                        <button class="rb-small" on:click=move |_| app.align_selected(AlignOp::Left)>"⫷ Left"</button>
                        <button class="rb-small" on:click=move |_| app.group_selected()>"⊞ Group"</button>
                        <button class="rb-small" on:click=move |_| app.ungroup_selected()>"⊟ Ungroup"</button>
                        <button class="rb-small" on:click=move |_| app.rotate_selected(15.0)>"↻ 15°"</button>
                    </div>
                </div>
            </div>
            <div class="ribbon-group-label">"Arrange"</div>
        </div>

        // Editing
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <div class="rb-col">
                    <button class="rb-small" on:click=move |_| app.task_pane.set(TaskPane::FindReplace)>"🔍 Find & Replace"</button>
                    <button class="rb-small" on:click=move |_| app.select_all_on_page()>"☑ Select All"</button>
                    <button class="rb-small" on:click=move |_| app.task_pane.set(TaskPane::FormatObject)>"⚙ Format Pane"</button>
                </div>
            </div>
            <div class="ribbon-group-label">"Editing"</div>
        </div>
    }
}

#[component]
fn InsertRibbon() -> impl IntoView {
    let app = expect_context::<AppState>();
    let spot = move |id: &'static str| app.active_spotlight_id().as_deref() == Some(id);
    let cal_year = RwSignal::new(2026i32);
    let cal_month = RwSignal::new(12u32);

    let on_upload_picture = move |ev: web_sys::Event| {
        let Some(input) = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()) else { return; };
        let Some(files) = input.files() else { return; };
        let Some(file) = files.get(0) else { return; };
        let fname = file.name();
        let mime = if file.type_().is_empty() { "image/png".into() } else { file.type_() };
        let app_c = app;
        wasm_bindgen_futures::spawn_local(async move {
            if let Ok(ab) = wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await {
                let arr = js_sys::Uint8Array::new(&ab);
                let mut bytes = vec![0u8; arr.length() as usize];
                arr.copy_to(&mut bytes);
                app_c.insert_picture_bytes(fname, mime, bytes);
            }
        });
    };

    view! {
        // Pages
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <button id="btn-insert-page" class="rb-large" class:spotlight-pulse=move || spot("btn-insert-page")
                    on:click=move |_| app.insert_page(false)><span class="ico">"📄+"</span><span>"Insert Page"</span></button>
                <div class="rb-col">
                    <button class="rb-small" on:click=move |_| app.insert_page(true)>"📑 Duplicate Page"</button>
                    <button class="rb-small" on:click=move |_| {
                        let p_idx = app.active_page.get_untracked();
                        app.commit("Insert Catalog Merge Area", ActionTag::InsertPage, None, |doc| {
                            if let Some(p) = doc.pages.get_mut(p_idx) {
                                p.catalog_area = Some(mypub_model::Rect::from_inches(0.5, 1.3, 3.6, 2.7));
                            }
                        });
                        app.notify("Enabled Catalog Merge Area (2×3) on active page");
                    }>"🛍️ Catalog Area"</button>
                </div>
            </div>
            <div class="ribbon-group-label">"Pages"</div>
        </div>

        // Tables
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <button id="btn-insert-table" class="rb-large" class:spotlight-pulse=move || spot("btn-insert-table")
                    on:click=move |_| app.insert_table(4, 4)><span class="ico">"▦"</span><span>"Table 4×4"</span></button>
                <div class="rb-col">
                    <button class="rb-small" on:click=move |_| app.insert_table(3, 2)>"3×2 Table"</button>
                    <button class="rb-small" on:click=move |_| app.insert_table(6, 5)>"6×5 Schedule"</button>
                </div>
            </div>
            <div class="ribbon-group-label">"Tables"</div>
        </div>

        // Illustrations
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <label id="btn-insert-picture" class="rb-large" class:spotlight-pulse=move || spot("btn-insert-picture") style="cursor:pointer;">
                    <span class="ico">"🖼️"</span><span>"Pictures"</span>
                    <input type="file" accept="image/*" style="display:none;" on:change=on_upload_picture />
                </label>
                <button class="rb-large" on:click=move |_| app.insert_picture_placeholder()><span class="ico">"⬜"</span><span>"Placeholder"</span></button>
                <div class="rb-col">
                    <div class="rb-row">
                        <button class="rb-small" on:click=move |_| app.insert_shape(ShapeKind::Rectangle)>"▭ Rect"</button>
                        <button class="rb-small" on:click=move |_| app.insert_shape(ShapeKind::Oval)>"⬭ Oval"</button>
                        <button class="rb-small" on:click=move |_| app.insert_shape(ShapeKind::Star5)>"★ Star"</button>
                        <button class="rb-small" on:click=move |_| app.insert_shape(ShapeKind::RightArrow)>"➡ Arrow"</button>
                    </div>
                    <div class="rb-row">
                        <button class="rb-small" on:click=move |_| app.insert_shape(ShapeKind::CalloutRounded)>"💬 Callout"</button>
                        <button class="rb-small" on:click=move |_| app.insert_shape(ShapeKind::RibbonUp)>"🎀 Ribbon"</button>
                        <button class="rb-small" on:click=move |_| app.insert_shape(ShapeKind::Heart)>"♥ Heart"</button>
                        <button class="rb-small" on:click=move |_| app.insert_shape(ShapeKind::LineArrow)>"↗ Line"</button>
                    </div>
                </div>
            </div>
            <div class="ribbon-group-label">"Illustrations"</div>
        </div>

        // Building Blocks
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <div id="btn-building-blocks" class="rb-col" class:spotlight-pulse=move || spot("btn-building-blocks")>
                    <select class="rb-select" style="width:155px;"
                        on:change=move |ev| {
                            let idx = event_target_value(&ev).parse::<usize>().ok();
                            if let Some(i) = idx {
                                if let Some(&k) = BuildingBlockKind::ALL.get(i) {
                                    app.insert_building_block_action(k);
                                }
                            }
                        }>
                        <option value="">"+ Insert Building Block…"</option>
                        {BuildingBlockKind::ALL.iter().enumerate().map(|(i, k)| view! {
                            <option value=i.to_string()>{k.label()}</option>
                        }).collect_view()}
                    </select>
                    <div class="rb-row">
                        <select class="rb-select" style="width:68px;"
                            on:change=move |ev| { if let Ok(m) = event_target_value(&ev).parse::<u32>() { cal_month.set(m); } }>
                            {(1u32..=12).map(|m| view! {
                                <option value=m.to_string() selected=m==12>{mypub_templates::month_name(m)}</option>
                            }).collect_view()}
                        </select>
                        <input class="rb-input" type="number" style="width:52px;" prop:value=move || cal_year.get().to_string()
                            on:change=move |ev| { if let Ok(y) = event_target_value(&ev).parse::<i32>() { cal_year.set(y); } } />
                        <button id="btn-insert-calendar" class="rb-small" class:spotlight-pulse=move || spot("btn-insert-calendar")
                            on:click=move |_| app.insert_calendar_action(cal_year.get_untracked(), cal_month.get_untracked(), false)>"📅 Add"</button>
                    </div>
                </div>
            </div>
            <div class="ribbon-group-label">"Building Blocks & Calendars"</div>
        </div>

        // Text & WordArt
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <button class="rb-large" on:click=move |_| app.insert_text_box()><span class="ico">"🔤"</span><span>"Text Box"</span></button>
                <button id="btn-insert-wordart" class="rb-large" class:spotlight-pulse=move || spot("btn-insert-wordart")
                    on:click=move |_| app.insert_wordart("FEATURE HEADLINE", WordArtWarp::ArchUp)><span class="ico">"🎨"</span><span>"WordArt"</span></button>
                <button id="btn-business-info" class="rb-large" class:spotlight-pulse=move || spot("btn-business-info")
                    on:click=move |_| app.task_pane.set(TaskPane::BusinessInfo)><span class="ico">"🏢"</span><span>"Business Info"</span></button>
            </div>
            <div class="ribbon-group-label">"Text"</div>
        </div>

        // Header & Footer
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <button class="rb-large" on:click=move |_| {
                    app.commit("Toggle Header & Footer", ActionTag::EditMasterPage, None, |doc| {
                        if let Some(m) = doc.masters.first_mut() {
                            m.show_header_footer = !m.show_header_footer;
                            if m.header_text.is_empty() { m.header_text = doc.title.clone(); }
                            if m.footer_text.is_empty() { m.footer_text = "Page # of {total}".into(); }
                        }
                    });
                    app.notify("Toggled Master Page Header & Footer");
                }><span class="ico">"#️⃣"</span><span>"Header / Footer"</span></button>
            </div>
            <div class="ribbon-group-label">"Header & Footer"</div>
        </div>
    }
}

#[component]
fn PageDesignRibbon() -> impl IntoView {
    let app = expect_context::<AppState>();
    let spot = move |id: &'static str| app.active_spotlight_id().as_deref() == Some(id);
    let color_schemes = built_in_color_schemes();
    let font_schemes = built_in_font_schemes();

    view! {
        // Page Setup
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <div class="rb-col">
                    <div class="rb-row">
                        <select class="rb-select" style="width:140px;"
                            on:change=move |ev| {
                                let id = event_target_value(&ev);
                                if let Some(preset) = built_in_page_sizes().into_iter().find(|p| p.id == id) {
                                    app.commit("Change Page Size", ActionTag::ChangePageSetup, None, |doc| {
                                        doc.page_setup = preset.setup.clone();
                                    });
                                }
                            }>
                            <option value="">"Page Size Presets…"</option>
                            {built_in_page_sizes().into_iter().map(|p| view! {
                                <option value=p.id>{format!("{} ({})", p.name, p.dimensions_label)}</option>
                            }).collect_view()}
                        </select>
                    </div>
                    <div class="rb-row">
                        <button class="rb-small" on:click=move |_| app.commit("Portrait Orientation", ActionTag::ChangePageSetup, None, |d| d.page_setup.set_orientation(Orientation::Portrait))>"▯ Portrait"</button>
                        <button class="rb-small" on:click=move |_| app.commit("Landscape Orientation", ActionTag::ChangePageSetup, None, |d| d.page_setup.set_orientation(Orientation::Landscape))>"▭ Landscape"</button>
                        <select class="rb-select" style="width:92px;"
                            on:change=move |ev| {
                                let m = match event_target_value(&ev).as_str() {
                                    "narrow" => Margins::uniform(Emu::from_inches(0.25)),
                                    "wide" => Margins::uniform(Emu::from_inches(1.0)),
                                    _ => Margins::uniform(Emu::from_inches(0.5)),
                                };
                                app.commit("Change Margins", ActionTag::ChangePageSetup, None, |d| d.page_setup.margins = m);
                            }>
                            <option value="normal">"Margins: 0.5\""</option>
                            <option value="narrow">"Margins: 0.25\""</option>
                            <option value="wide">"Margins: 1.0\""</option>
                        </select>
                    </div>
                </div>
            </div>
            <div class="ribbon-group-label">"Page Setup"</div>
        </div>

        // Layout Guides
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <div class="rb-col">
                    <div class="rb-row">
                        <span style="font-size:11px;">"Grid Cols:"</span>
                        {[1u8, 2, 3, 4].into_iter().map(|c| view! {
                            <button class="rb-small" class:active=move || app.doc.with(|d| d.guides.columns == c)
                                on:click=move |_| app.commit("Set Grid Guides", ActionTag::ChangePageSetup, None, |d| d.guides.columns = c)>{c}</button>
                        }).collect_view()}
                    </div>
                    <div class="rb-row">
                        <button class="rb-small" class:active=move || app.doc.with(|d| d.view.snap_to_guides)
                            on:click=move |_| app.doc.update(|d| d.view.snap_to_guides = !d.view.snap_to_guides)>"🧲 Snap Guides"</button>
                        <button class="rb-small" class:active=move || app.doc.with(|d| d.view.snap_to_objects)
                            on:click=move |_| app.doc.update(|d| d.view.snap_to_objects = !d.view.snap_to_objects)>"🧲 Snap Objects"</button>
                    </div>
                </div>
            </div>
            <div class="ribbon-group-label">"Layout Guides"</div>
        </div>

        // Color & Font Schemes
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <div class="rb-col">
                    <div class="rb-row" style="gap:4px;">
                        {color_schemes.iter().take(6).cloned().map(|cs| {
                            let name = cs.name.clone();
                            let c1 = format!("rgb({},{},{})", cs.main.0, cs.main.1, cs.main.2);
                            let c2 = format!("rgb({},{},{})", cs.accent1.0, cs.accent1.1, cs.accent1.2);
                            let c3 = format!("rgb({},{},{})", cs.accent2.0, cs.accent2.1, cs.accent2.2);
                            let cs_c = cs.clone();
                            view! {
                                <button class="scheme-chip"
                                    class:active=move || app.doc.with(|d| d.color_scheme.name == name)
                                    on:click=move |_| {
                                        let chosen = cs_c.clone();
                                        app.commit(&format!("Apply Color Scheme: {}", chosen.name), ActionTag::ApplyColorScheme, None, |d| d.color_scheme = chosen);
                                    }>
                                    <div class="scheme-bars">
                                        <span style=format!("background:{c1};") />
                                        <span style=format!("background:{c2};") />
                                        <span style=format!("background:{c3};") />
                                    </div>
                                    <span>{cs.name}</span>
                                </button>
                            }
                        }).collect_view()}
                        <select class="rb-select" style="width:110px;"
                            on:change=move |ev| {
                                let name = event_target_value(&ev);
                                if let Some(cs) = built_in_color_schemes().into_iter().find(|s| s.name == name) {
                                    app.commit(&format!("Apply Color Scheme: {}", cs.name), ActionTag::ApplyColorScheme, None, |d| d.color_scheme = cs);
                                }
                            }>
                            <option value="">"All 25 Schemes…"</option>
                            {built_in_color_schemes().into_iter().map(|s| { let n = s.name.clone(); view! { <option value=n>{s.name}</option> } }).collect_view()}
                        </select>
                    </div>
                    <div class="rb-row" style="margin-top:2px;">
                        <span style="font-size:11px;">"Font Scheme:"</span>
                        <select id="select-font-scheme" class="rb-select" class:spotlight-pulse=move || spot("select-font-scheme")
                            on:change=move |ev| {
                                let name = event_target_value(&ev);
                                if let Some(fs) = built_in_font_schemes().into_iter().find(|f| f.name == name) {
                                    app.commit(&format!("Apply Font Scheme: {}", fs.name), ActionTag::ApplyFontScheme, None, |d| d.font_scheme = fs);
                                }
                            }>
                            {font_schemes.into_iter().map(|f| {
                                let n = f.name.clone();
                                view! { <option value=n.clone() selected=move || app.doc.with(|d| d.font_scheme.name == n)>{f.name}</option> }
                            }).collect_view()}
                        </select>
                    </div>
                </div>
            </div>
            <div class="ribbon-group-label">"Schemes (Live Rebrand)"</div>
        </div>

        // Page Background & Master Pages
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <div class="rb-col">
                    <div class="rb-row">
                        <button class="rb-small" on:click=move |_| {
                            let p = app.active_page.get_untracked();
                            app.commit("White Page Background", ActionTag::ChangePageSetup, None, |d| {
                                d.pages[p].background = Some(mypub_model::PageBackground { fill: FillStyle::Solid(Color::rgb(255,255,255)) });
                            });
                        }>"⬜ White"</button>
                        <button class="rb-small" on:click=move |_| {
                            let p = app.active_page.get_untracked();
                            app.commit("Tinted Page Background", ActionTag::ChangePageSetup, None, |d| {
                                d.pages[p].background = Some(mypub_model::PageBackground { fill: FillStyle::Solid(Color::scheme_tinted(SchemeColorSlot::Main, 0.92)) });
                            });
                        }>"🎨 Tint"</button>
                        <button class="rb-small" on:click=move |_| {
                            let p = app.active_page.get_untracked();
                            app.commit("Gradient Page Background", ActionTag::ChangePageSetup, None, |d| {
                                d.pages[p].background = Some(mypub_model::PageBackground {
                                    fill: FillStyle::LinearGradient {
                                        angle_deg: 135.0,
                                        stops: vec![
                                            mypub_model::GradientStop { offset: 0.0, color: Color::rgb(255, 255, 255) },
                                            mypub_model::GradientStop { offset: 1.0, color: Color::scheme_tinted(SchemeColorSlot::Main, 0.80) },
                                        ],
                                    }
                                });
                            });
                        }>"🌈 Gradient"</button>
                    </div>
                    <button id="btn-master-view" class="rb-small" class:spotlight-pulse=move || spot("btn-master-view")
                        on:click=move |_| {
                            app.doc.update(|d| d.view.master_page_view = !d.view.master_page_view);
                            if app.doc.with_untracked(|d| d.view.master_page_view) {
                                app.active_tab.set(RibbonTab::CtxMasterPage);
                            }
                            app.bump_render();
                        }>"🗂 Edit Master Pages"</button>
                </div>
            </div>
            <div class="ribbon-group-label">"Page Background & Masters"</div>
        </div>
    }
}

#[component]
fn MailingsRibbon() -> impl IntoView {
    let app = expect_context::<AppState>();
    let spot = move |id: &'static str| app.active_spotlight_id().as_deref() == Some(id);

    let insert_field = move |token: &'static str| {
        let sel = app.selected_ids.get_untracked();
        if let Some(&oid) = sel.first() {
            app.commit(&format!("Insert {token}"), ActionTag::InsertMergeField, None, |doc| {
                let sid = doc.find_object(oid).and_then(|(_, o)| match &o.kind {
                    ObjectKind::TextBox(tb) => Some(tb.story_id),
                    _ => None,
                });
                if let Some(sid) = sid {
                    if let Some(st) = doc.get_story_mut(sid) {
                        let cur = st.plain_text();
                        st.set_plain_text(&format!("{cur} {token}"));
                    }
                }
            });
        } else {
            let p_idx = app.active_page.get_untracked();
            app.commit(&format!("Insert {token}"), ActionTag::InsertMergeField, None, |doc| {
                doc.add_text_box(p_idx, mypub_model::Rect::from_inches(1.2, 2.0, 3.0, 0.8), token);
            });
        }
        app.notify(format!("Inserted merge field {token}"));
    };

    view! {
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <button class="rb-large" on:click=move |_| app.task_pane.set(TaskPane::MailMerge)><span class="ico">"👥"</span><span>"Recipients / CSV"</span></button>
            </div>
            <div class="ribbon-group-label">"Start Mail Merge"</div>
        </div>

        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <div class="rb-col">
                    <div class="rb-row">
                        <button class="rb-small" on:click=move |_| insert_field("«FirstName»")>"«FirstName»"</button>
                        <button class="rb-small" on:click=move |_| insert_field("«LastName»")>"«LastName»"</button>
                        <button class="rb-small" on:click=move |_| insert_field("«Company»")>"«Company»"</button>
                        <button class="rb-small" on:click=move |_| insert_field("«Offer»")>"«Offer»"</button>
                    </div>
                    <div class="rb-row">
                        <button class="rb-small" on:click=move |_| insert_field("«AddressBlock»")>"🏠 Address Block"</button>
                        <button class="rb-small" on:click=move |_| insert_field("«GreetingLine»")>"👋 Greeting Line"</button>
                    </div>
                </div>
            </div>
            <div class="ribbon-group-label">"Write & Insert Fields"</div>
        </div>

        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <button id="btn-merge-preview" class="rb-large"
                    class:active=move || app.doc.with(|d| d.mail_merge.preview_enabled)
                    class:spotlight-pulse=move || spot("btn-merge-preview")
                    on:click=move |_| {
                        app.doc.update(|d| d.mail_merge.preview_enabled = !d.mail_merge.preview_enabled);
                        app.record_event(ActionTag::ToggleMailMergePreview);
                        app.bump_render();
                    }><span class="ico">"👁️"</span><span>"Preview Results"</span></button>
                <div class="rb-col">
                    <div class="rb-row">
                        <button class="rb-small" on:click=move |_| {
                            app.doc.update(|d| {
                                let n = d.mail_merge.included_count().max(1);
                                d.mail_merge.preview_index = (d.mail_merge.preview_index + n - 1) % n;
                                d.mail_merge.preview_enabled = true;
                            });
                            app.bump_render();
                        }>"◀ Prev"</button>
                        <button class="rb-small" on:click=move |_| {
                            app.doc.update(|d| {
                                let n = d.mail_merge.included_count().max(1);
                                d.mail_merge.preview_index = (d.mail_merge.preview_index + 1) % n;
                                d.mail_merge.preview_enabled = true;
                            });
                            app.bump_render();
                        }>"Next ▶"</button>
                    </div>
                    <span style="font-size:10.5px; color:#605e5c; text-align:center;">
                        {move || app.doc.with(|d| format!("Record {} of {}", d.mail_merge.preview_index + 1, d.mail_merge.included_count().max(1)))}
                    </span>
                </div>
            </div>
            <div class="ribbon-group-label">"Preview Results"</div>
        </div>

        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <button id="btn-merge-finish" class="rb-large" class:spotlight-pulse=move || spot("btn-merge-finish")
                    on:click=move |_| {
                        let merged = app.doc.with_untracked(|d| {
                            if d.pages.first().and_then(|p| p.catalog_area).is_some() {
                                execute_catalog_merge(d)
                            } else {
                                execute_mail_merge(d)
                            }
                        });
                        let pages = merged.pages.len();
                        app.doc.set(merged);
                        app.active_page.set(0);
                        app.selected_ids.set(Vec::new());
                        app.record_event(ActionTag::ExecuteMailMerge);
                        app.bump_render();
                        app.notify(format!("Merge complete! Generated {pages} personalized page(s)."));
                    }><span class="ico">"✨"</span><span>"Finish & Merge"</span></button>
            </div>
            <div class="ribbon-group-label">"Finish"</div>
        </div>
    }
}

#[component]
fn ReviewRibbon() -> impl IntoView {
    let app = expect_context::<AppState>();
    let spot = move |id: &'static str| app.active_spotlight_id().as_deref() == Some(id);

    view! {
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <button id="btn-spell-check" class="rb-large" class:spotlight-pulse=move || spot("btn-spell-check")
                    on:click=move |_| app.run_spell_check()><span class="ico">"✓abc"</span><span>"Spelling"</span></button>
                <button class="rb-large" on:click=move |_| {
                    let (w, p) = app.doc.with_untracked(|d| (d.total_word_count(), d.pages.len()));
                    app.notify(format!("Publication Statistics: {w} words across {p} page(s)"));
                }><span class="ico">"📊"</span><span>"Word Count"</span></button>
            </div>
            <div class="ribbon-group-label">"Proofing"</div>
        </div>

        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <button id="btn-design-checker" class="rb-large" class:spotlight-pulse=move || spot("btn-design-checker")
                    on:click=move |_| app.run_design_check()><span class="ico">"🩺"</span><span>"Design Checker"</span></button>
            </div>
            <div class="ribbon-group-label">"Preflight"</div>
        </div>
    }
}

#[component]
fn ViewRibbon() -> impl IntoView {
    let app = expect_context::<AppState>();
    view! {
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <button class="rb-large" class:active=move || !app.doc.with(|d| d.view.master_page_view)
                    on:click=move |_| { app.doc.update(|d| d.view.master_page_view = false); app.bump_render(); }><span class="ico">"📄"</span><span>"Normal"</span></button>
                <button class="rb-large" class:active=move || app.doc.with(|d| d.view.master_page_view)
                    on:click=move |_| { app.doc.update(|d| d.view.master_page_view = true); app.active_tab.set(RibbonTab::CtxMasterPage); app.bump_render(); }><span class="ico">"🗂"</span><span>"Master Page"</span></button>
            </div>
            <div class="ribbon-group-label">"Views"</div>
        </div>

        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <button class="rb-large" class:active=move || !app.doc.with(|d| d.view.two_page_spread)
                    on:click=move |_| { app.doc.update(|d| d.view.two_page_spread = false); app.bump_render(); }><span class="ico">"▯"</span><span>"Single Page"</span></button>
                <button class="rb-large" class:active=move || app.doc.with(|d| d.view.two_page_spread)
                    on:click=move |_| { app.doc.update(|d| d.view.two_page_spread = true); app.bump_render(); }><span class="ico">"📖"</span><span>"Two-Page Spread"</span></button>
            </div>
            <div class="ribbon-group-label">"Layout"</div>
        </div>

        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <div class="rb-col">
                    <div class="rb-row">
                        <label class="rb-small"><input type="checkbox" prop:checked=move || app.doc.with(|d| d.view.show_boundaries)
                            on:change=move |ev| { let c = event_target_checked(&ev); app.doc.update(|d| d.view.show_boundaries = c); app.bump_render(); } />" Boundaries"</label>
                        <label class="rb-small"><input type="checkbox" prop:checked=move || app.doc.with(|d| d.view.show_guides)
                            on:change=move |ev| { let c = event_target_checked(&ev); app.doc.update(|d| d.view.show_guides = c); app.bump_render(); } />" Guides"</label>
                        <label class="rb-small"><input type="checkbox" prop:checked=move || app.doc.with(|d| d.view.show_rulers)
                            on:change=move |ev| { let c = event_target_checked(&ev); app.doc.update(|d| d.view.show_rulers = c); app.bump_render(); } />" Rulers"</label>
                    </div>
                    <div class="rb-row">
                        <label class="rb-small"><input type="checkbox" prop:checked=move || app.doc.with(|d| d.view.show_baselines)
                            on:change=move |ev| { let c = event_target_checked(&ev); app.doc.update(|d| d.view.show_baselines = c); app.bump_render(); } />" Baselines"</label>
                        <label class="rb-small"><input type="checkbox" prop:checked=move || app.doc.with(|d| d.view.show_page_nav)
                            on:change=move |ev| { let c = event_target_checked(&ev); app.doc.update(|d| d.view.show_page_nav = c); } />" Page Nav"</label>
                        <button class="rb-small" on:click=move |_| app.task_pane.set(TaskPane::GraphicsManager)>"🖼 Graphics Mgr"</button>
                    </div>
                </div>
            </div>
            <div class="ribbon-group-label">"Show"</div>
        </div>

        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <button class="rb-large" on:click=move |_| { app.doc.update(|d| d.view.zoom = 1.0); app.bump_render(); }><span class="ico">"100%"</span><span>"Actual Size"</span></button>
                <button class="rb-large" on:click=move |_| app.fit_whole_page()><span class="ico">"⤢"</span><span>"Whole Page"</span></button>
            </div>
            <div class="ribbon-group-label">"Zoom"</div>
        </div>
    }
}

#[component]
fn HelpRibbon() -> impl IntoView {
    let app = expect_context::<AppState>();
    view! {
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <button class="rb-large" on:click=move |_| app.task_pane.set(TaskPane::Tutorial)><span class="ico">"🎓"</span><span>"Interactive Tutorial"</span></button>
                <button class="rb-large" on:click=move |_| app.task_pane.set(TaskPane::Manual)><span class="ico">"📖"</span><span>"Reference Manual"</span></button>
                <button class="rb-large" on:click=move |_| app.export_manual_file()><span class="ico">"⬇️"</span><span>"Export Manual"</span></button>
                <button class="rb-large" on:click=move |_| { app.backstage_section.set(BackstageSection::Tutorial); app.backstage_open.set(true); }><span class="ico">"📚"</span><span>"All 12 Modules"</span></button>
            </div>
            <div class="ribbon-group-label">"Learning Center"</div>
        </div>
    }
}

// ===== CONTEXTUAL RIBBON TABS =====

#[component]
fn CtxTextBoxRibbon() -> impl IntoView {
    let app = expect_context::<AppState>();
    let spot = move |id: &'static str| app.active_spotlight_id().as_deref() == Some(id);

    view! {
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <div class="rb-col">
                    <select class="rb-select"
                        on:change=move |ev| {
                            let mode = match event_target_value(&ev).as_str() {
                                "best" => TextFitMode::BestFit,
                                "shrink" => TextFitMode::ShrinkOnOverflow,
                                "grow" => TextFitMode::GrowToFit,
                                _ => TextFitMode::DoNotAutofit,
                            };
                            if let Some(obj) = app.primary_selected_object() {
                                app.commit("Change Text Fit", ActionTag::EditText, None, |d| {
                                    if let Some((_, o)) = d.find_object_mut(obj.id) {
                                        if let ObjectKind::TextBox(ref mut tb) = o.kind { tb.fit_mode = mode; }
                                    }
                                });
                            }
                        }>
                        <option value="none">"Text Fit: Do Not Autofit"</option>
                        <option value="shrink">"Text Fit: Shrink on Overflow"</option>
                        <option value="best">"Text Fit: Best Fit"</option>
                        <option value="grow">"Text Fit: Grow Box to Fit"</option>
                    </select>
                    <div class="rb-row">
                        <span style="font-size:11px;">"Cols:"</span>
                        {[1u8, 2, 3].into_iter().map(|c| view! {
                            <button class="rb-small" on:click=move |_| {
                                if let Some(obj) = app.primary_selected_object() {
                                    app.commit("Text Box Columns", ActionTag::EditText, None, |d| {
                                        if let Some((_, o)) = d.find_object_mut(obj.id) {
                                            if let ObjectKind::TextBox(ref mut tb) = o.kind { tb.columns = c; }
                                        }
                                    });
                                }
                            }>{c}</button>
                        }).collect_view()}
                    </div>
                </div>
            </div>
            <div class="ribbon-group-label">"Text"</div>
        </div>

        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <button id="btn-drop-cap" class="rb-large" class:spotlight-pulse=move || spot("btn-drop-cap")
                    on:click=move |_| app.toggle_drop_cap()><span class="ico">"🅰"</span><span>"Drop Cap"</span></button>
                <div class="rb-col">
                    <button class="rb-small" on:click=move |_| {
                        if let Some(obj) = app.primary_selected_object() {
                            app.editing_text_id.set(Some(obj.id));
                        }
                    }>"✏️ Edit Text"</button>
                    <div class="rb-row">
                        <button class="rb-small" on:click=move |_| {
                            if let Some(obj) = app.primary_selected_object() {
                                app.commit("Vertical Top", ActionTag::EditText, None, |d| {
                                    if let Some((_, o)) = d.find_object_mut(obj.id) {
                                        if let ObjectKind::TextBox(ref mut tb) = o.kind { tb.vertical_align = VerticalAlign::Top; }
                                    }
                                });
                            }
                        }>"Top"</button>
                        <button class="rb-small" on:click=move |_| {
                            if let Some(obj) = app.primary_selected_object() {
                                app.commit("Vertical Middle", ActionTag::EditText, None, |d| {
                                    if let Some((_, o)) = d.find_object_mut(obj.id) {
                                        if let ObjectKind::TextBox(ref mut tb) = o.kind { tb.vertical_align = VerticalAlign::Middle; }
                                    }
                                });
                            }
                        }>"Mid"</button>
                        <button class="rb-small" on:click=move |_| {
                            if let Some(obj) = app.primary_selected_object() {
                                app.commit("Vertical Bottom", ActionTag::EditText, None, |d| {
                                    if let Some((_, o)) = d.find_object_mut(obj.id) {
                                        if let ObjectKind::TextBox(ref mut tb) = o.kind { tb.vertical_align = VerticalAlign::Bottom; }
                                    }
                                });
                            }
                        }>"Bot"</button>
                    </div>
                </div>
            </div>
            <div class="ribbon-group-label">"Effects & Alignment"</div>
        </div>

        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <button id="btn-create-link" class="rb-large"
                    class:active=move || app.linking_from_id.get().is_some()
                    class:spotlight-pulse=move || spot("btn-create-link")
                    on:click=move |_| {
                        if let Some(obj) = app.primary_selected_object() {
                            app.linking_from_id.set(Some(obj.id));
                            app.notify("Link Mode: Click another Text Box to flow text into it!");
                            app.bump_render();
                        }
                    }><span class="ico">"🔗"</span><span>"Create Link"</span></button>
                <button class="rb-large" on:click=move |_| {
                    if let Some(obj) = app.primary_selected_object() {
                        app.commit("Break Forward Link", ActionTag::BreakTextLink, None, |d| {
                            d.break_forward_link(obj.id);
                        });
                        app.notify("Broke forward story link");
                    }
                }><span class="ico">"⛓️‍💥"</span><span>"Break Link"</span></button>
            </div>
            <div class="ribbon-group-label">"Linking (Story Flow)"</div>
        </div>
    }
}

#[component]
fn CtxDrawingRibbon() -> impl IntoView {
    let app = expect_context::<AppState>();
    let scheme = move || app.doc.with(|d| d.color_scheme.clone());
    view! {
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <div class="rb-col">
                    <div class="rb-row">
                        <span style="font-size:11px; margin-right:4px;">"Fill:"</span>
                        {[SchemeColorSlot::Main, SchemeColorSlot::Accent1, SchemeColorSlot::Accent2, SchemeColorSlot::Accent3, SchemeColorSlot::Accent4, SchemeColorSlot::Accent5].into_iter().map(|slot| {
                            view! {
                                <span class="swatch" title=slot.label()
                                    style=move || format!("background:{};", Color::scheme(slot).to_css(&scheme()))
                                    on:click=move |_| app.set_selected_fill(Color::scheme(slot)) />
                            }
                        }).collect_view()}
                        <button class="rb-small" on:click=move |_| app.set_selected_fill(Color::None)>"No Fill"</button>
                    </div>
                    <div class="rb-row">
                        <span style="font-size:11px; margin-right:4px;">"Outline:"</span>
                        <button class="rb-small" on:click=move |_| app.set_selected_stroke(Color::scheme_tinted(SchemeColorSlot::Main, -0.35), Some(1.5))>"Theme"</button>
                        <button class="rb-small" on:click=move |_| app.set_selected_stroke(Color::rgb(32, 31, 30), Some(2.0))>"Black 2pt"</button>
                        <button class="rb-small" on:click=move |_| app.set_selected_stroke(Color::None, Some(0.0))>"No Outline"</button>
                        <button class="rb-small" on:click=move |_| app.flip_selected(true)>"⇆ Flip H"</button>
                        <button class="rb-small" on:click=move |_| app.flip_selected(false)>"⇅ Flip V"</button>
                    </div>
                </div>
            </div>
            <div class="ribbon-group-label">"Shape Styles & Effects"</div>
        </div>
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <button class="rb-large" on:click=move |_| app.task_pane.set(TaskPane::FormatObject)><span class="ico">"📐"</span><span>"Size & Effects"</span></button>
            </div>
            <div class="ribbon-group-label">"Properties"</div>
        </div>
    }
}

#[component]
fn CtxPictureRibbon() -> impl IntoView {
    let app = expect_context::<AppState>();
    let apply_pic = move |label: &'static str, f: fn(&mut mypub_model::PictureData)| {
        if let Some(obj) = app.primary_selected_object() {
            app.commit(label, ActionTag::CropPicture, None, |d| {
                if let Some((_, o)) = d.find_object_mut(obj.id) {
                    if let ObjectKind::Picture(ref mut p) = o.kind { f(p); }
                }
            });
        }
    };
    view! {
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <div class="rb-col">
                    <div class="rb-row">
                        <button class="rb-small" on:click=move |_| apply_pic("Brighter", |p| p.brightness = (p.brightness + 0.15).min(0.8))>"☀ Brighter"</button>
                        <button class="rb-small" on:click=move |_| apply_pic("Contrast+", |p| p.contrast = (p.contrast + 0.15).min(0.8))>"◐ Contrast"</button>
                        <button class="rb-small" on:click=move |_| apply_pic("Reset Picture", |p| { p.brightness = 0.0; p.contrast = 0.0; p.recolor = RecolorMode::None; p.crop = Default::default(); p.crop_shape = None; })>"↺ Reset"</button>
                    </div>
                    <div class="rb-row">
                        <button class="rb-small" on:click=move |_| apply_pic("Grayscale", |p| p.recolor = RecolorMode::Grayscale)>"Grayscale"</button>
                        <button class="rb-small" on:click=move |_| apply_pic("Sepia", |p| p.recolor = RecolorMode::Sepia)>"Sepia"</button>
                        <button class="rb-small" on:click=move |_| apply_pic("Washout", |p| p.recolor = RecolorMode::Washout)>"Washout"</button>
                    </div>
                </div>
            </div>
            <div class="ribbon-group-label">"Adjust & Recolor"</div>
        </div>

        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <div class="rb-col">
                    <div class="rb-row">
                        <button class="rb-small" on:click=move |_| apply_pic("Crop to Oval", |p| p.crop_shape = Some(ShapeKind::Oval))>"⬭ Crop Oval"</button>
                        <button class="rb-small" on:click=move |_| apply_pic("Crop Rounded", |p| p.crop_shape = Some(ShapeKind::RoundedRect))>"▢ Rounded"</button>
                        <button class="rb-small" on:click=move |_| apply_pic("Crop Star", |p| p.crop_shape = Some(ShapeKind::Star5))>"★ Star"</button>
                    </div>
                    <div class="rb-row">
                        <button class="rb-small" on:click=move |_| apply_pic("Trim 10% Crop", |p| { p.crop.left += 0.05; p.crop.right += 0.05; p.crop.top += 0.05; p.crop.bottom += 0.05; })>"✂ Trim Crop"</button>
                        <button class="rb-small" on:click=move |_| app.task_pane.set(TaskPane::GraphicsManager)>"🖼 Graphics Mgr"</button>
                    </div>
                </div>
            </div>
            <div class="ribbon-group-label">"Crop & Style"</div>
        </div>
    }
}

#[component]
fn CtxTableRibbon() -> impl IntoView {
    let app = expect_context::<AppState>();
    let mutate_tbl = move |label: &'static str, f: fn(&mut mypub_model::TableData)| {
        if let Some(obj) = app.primary_selected_object() {
            app.commit(label, ActionTag::EditTable, None, |d| {
                if let Some((_, o)) = d.find_object_mut(obj.id) {
                    if let ObjectKind::Table(ref mut t) = o.kind {
                        f(t);
                        o.bounds.width = t.col_widths.iter().copied().fold(Emu::ZERO, |a, b| a + b);
                        o.bounds.height = t.row_heights.iter().copied().fold(Emu::ZERO, |a, b| a + b);
                    }
                }
            });
        }
    };
    view! {
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <div class="rb-col">
                    <div class="rb-row">
                        <button class="rb-small" on:click=move |_| mutate_tbl("Insert Row", |t| t.insert_row(t.rows))>"+ Row"</button>
                        <button class="rb-small" on:click=move |_| mutate_tbl("Delete Row", |t| t.delete_row(t.rows.saturating_sub(1)))>"- Row"</button>
                        <button class="rb-small" on:click=move |_| mutate_tbl("Insert Column", |t| t.insert_col(t.cols))>"+ Col"</button>
                        <button class="rb-small" on:click=move |_| mutate_tbl("Delete Column", |t| t.delete_col(t.cols.saturating_sub(1)))>"- Col"</button>
                    </div>
                    <div class="rb-row">
                        <button class="rb-small" on:click=move |_| mutate_tbl("Merge Header Row", |t| { t.merge_cells(0, 0, 0, t.cols.saturating_sub(1)); })>"⊞ Merge Header"</button>
                        <button class="rb-small" on:click=move |_| mutate_tbl("Split Header Row", |t| { t.split_cell(0, 0); })>"⊟ Split Header"</button>
                        <button class="rb-small" on:click=move |_| app.task_pane.set(TaskPane::FormatObject)>"✏️ Edit Cells"</button>
                    </div>
                </div>
            </div>
            <div class="ribbon-group-label">"Rows, Columns & Merge"</div>
        </div>
    }
}

#[component]
fn CtxMasterPageRibbon() -> impl IntoView {
    let app = expect_context::<AppState>();
    view! {
        <div class="ribbon-group">
            <div class="ribbon-group-controls">
                <div class="rb-col">
                    <div class="rb-row">
                        <span style="font-size:11px;">"Header:"</span>
                        <input class="rb-input" style="width:160px;"
                            prop:value=move || app.doc.with(|d| d.masters.first().map(|m| m.header_text.clone()).unwrap_or_default())
                            on:change=move |ev| {
                                let v = event_target_value(&ev);
                                app.commit("Edit Master Header", ActionTag::EditMasterPage, None, |d| {
                                    if let Some(m) = d.masters.first_mut() { m.header_text = v; m.show_header_footer = true; }
                                });
                            } />
                    </div>
                    <div class="rb-row">
                        <span style="font-size:11px;">"Footer (#=Page):"</span>
                        <input class="rb-input" style="width:140px;"
                            prop:value=move || app.doc.with(|d| d.masters.first().map(|m| m.footer_text.clone()).unwrap_or_default())
                            on:change=move |ev| {
                                let v = event_target_value(&ev);
                                app.commit("Edit Master Footer", ActionTag::EditMasterPage, None, |d| {
                                    if let Some(m) = d.masters.first_mut() { m.footer_text = v; m.show_header_footer = true; }
                                });
                            } />
                    </div>
                </div>
                <button class="rb-large" on:click=move |_| {
                    app.doc.update(|d| d.view.master_page_view = false);
                    app.active_tab.set(RibbonTab::Home);
                    app.bump_render();
                }><span class="ico">"✖"</span><span>"Close Master"</span></button>
            </div>
            <div class="ribbon-group-label">"Master Page Header, Footer & Close"</div>
        </div>
    }
}
