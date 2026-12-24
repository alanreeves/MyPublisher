use leptos::prelude::*;
use mypub_io::compute_imposition_sheets;
use mypub_model::{ActionTag, ColorMode, LayoutType, Unit};
use mypub_templates::{
    built_in_color_schemes, built_in_font_schemes, built_in_page_sizes, built_in_templates,
};
use mypub_tutorial::all_tutorial_modules;
use wasm_bindgen::JsCast;
use crate::state::{AppState, BackstageSection, TaskPane};

#[component]
pub fn BackstageView() -> impl IntoView {
    let app = expect_context::<AppState>();
    let selected_cs_idx = RwSignal::new(0usize);
    let selected_fs_idx = RwSignal::new(0usize);
    let template_filter = RwSignal::new(String::new());

    let color_schemes = built_in_color_schemes();
    let font_schemes = built_in_font_schemes();

    let on_open_mypub = move |ev: web_sys::Event| {
        let Some(input) = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()) else { return; };
        let Some(files) = input.files() else { return; };
        let Some(file) = files.get(0) else { return; };
        let app_c = app;
        wasm_bindgen_futures::spawn_local(async move {
            if let Ok(ab) = wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await {
                let u8arr = js_sys::Uint8Array::new(&ab);
                let mut bytes = vec![0u8; u8arr.length() as usize];
                u8arr.copy_to(&mut bytes);
                match mypub_io::load_mypub(&bytes) {
                    Ok(loaded) => {
                        crate::storage::save_autosave(&loaded);
                        crate::storage::save_recent(&loaded);
                        app_c.recents.set(crate::storage::load_recents());
                        app_c.doc.set(loaded);
                        app_c.stack.update(|s| s.clear());
                        app_c.active_page.set(0);
                        app_c.selected_ids.set(Vec::new());
                        app_c.backstage_open.set(false);
                        app_c.bump_render();
                        app_c.notify("Opened .mypub publication");
                    }
                    Err(e) => app_c.notify(format!("Failed to open file: {e}")),
                }
            }
        });
    };

    view! {
        <div class="backstage-overlay">
            <div class="backstage-rail">
                <button class="backstage-back" title="Return to Publication" on:click=move |_| app.backstage_open.set(false)>"←"</button>
                <button class="backstage-nav-item" class:active=move || app.backstage_section.get() == BackstageSection::Info
                    on:click=move |_| app.backstage_section.set(BackstageSection::Info)>"Info"</button>
                <button class="backstage-nav-item" class:active=move || app.backstage_section.get() == BackstageSection::New
                    on:click=move |_| app.backstage_section.set(BackstageSection::New)>"New"</button>
                <button class="backstage-nav-item" class:active=move || app.backstage_section.get() == BackstageSection::Open
                    on:click=move |_| app.backstage_section.set(BackstageSection::Open)>"Open"</button>
                <button class="backstage-nav-item" on:click=move |_| { app.export_mypub_file(); app.backstage_open.set(false); }>"Save (.mypub)"</button>
                <button class="backstage-nav-item" class:active=move || app.backstage_section.get() == BackstageSection::Print
                    on:click=move |_| app.backstage_section.set(BackstageSection::Print)>"Print & Imposition"</button>
                <button class="backstage-nav-item" class:active=move || app.backstage_section.get() == BackstageSection::Export
                    on:click=move |_| app.backstage_section.set(BackstageSection::Export)>"Export"</button>
                <button class="backstage-nav-item" class:active=move || app.backstage_section.get() == BackstageSection::Tutorial
                    on:click=move |_| app.backstage_section.set(BackstageSection::Tutorial)>"Tutorial & Manual"</button>
                <button class="backstage-nav-item" class:active=move || app.backstage_section.get() == BackstageSection::Options
                    on:click=move |_| app.backstage_section.set(BackstageSection::Options)>"Options"</button>
            </div>

            <div class="backstage-content">
                {move || match app.backstage_section.get() {
                    BackstageSection::Info => {
                        let d = app.doc.get();
                        view! {
                            <div>
                                <h2>"Publication Info & Commercial Print"</h2>
                                <div class="prop-card" style="max-width:660px; margin-bottom:14px;">
                                    <h4>"Publication Properties"</h4>
                                    <div class="prop-grid">
                                        <div class="prop-field">
                                            <label>"Title"</label>
                                            <input class="rb-input" prop:value=d.title.clone()
                                                on:change=move |ev| {
                                                    let v = event_target_value(&ev);
                                                    app.commit("Rename Publication", ActionTag::ChangePageSetup, None, |doc| doc.title = v);
                                                } />
                                        </div>
                                        <div class="prop-field">
                                            <label>"Author"</label>
                                            <input class="rb-input" prop:value=d.author.clone()
                                                on:change=move |ev| {
                                                    let v = event_target_value(&ev);
                                                    app.commit("Set Author", ActionTag::ChangePageSetup, None, |doc| doc.author = v);
                                                } />
                                        </div>
                                    </div>
                                    <p style="margin:6px 0 0 0; color:#605e5c;">
                                        {format!("Pages: {}  •  Trim Size: {:.2} × {:.2} in  •  Bleed: {:.3} in  •  Words: {}  •  Media Assets: {}",
                                            d.pages.len(), d.page_setup.width.to_inches(), d.page_setup.height.to_inches(),
                                            d.page_setup.bleed.to_inches(), d.total_word_count(), d.assets.len())}
                                    </p>
                                </div>

                                <div style="display:flex; gap:10px; flex-wrap:wrap;">
                                    <button class="btn-primary" on:click=move |_| { app.backstage_open.set(false); app.run_design_check(); }>"Run Design Checker"</button>
                                    <button class="btn-primary" on:click=move |_| app.export_pack_and_go_file()>"Pack and Go (Commercial Printer ZIP)"</button>
                                    <button class="btn-secondary" on:click=move |_| { app.backstage_open.set(false); app.task_pane.set(TaskPane::BusinessInfo); }>"Edit Business Information"</button>
                                </div>
                            </div>
                        }.into_any()
                    }
                    BackstageSection::New => {
                        let cs_list = color_schemes.clone();
                        let fs_list = font_schemes.clone();
                        view! {
                            <div>
                                <h2>"New Publication — Templates & Blank Page Sizes"</h2>
                                <div style="display:flex; gap:12px; flex-wrap:wrap; align-items:center; margin-bottom:14px; background:#fff; padding:10px; border:1px solid #d2d0ce; border-radius:4px;">
                                    <input class="rb-input" style="width:220px;" placeholder="Search templates..."
                                        prop:value=move || template_filter.get()
                                        on:input=move |ev| template_filter.set(event_target_value(&ev)) />
                                    <label>"Color Scheme: "</label>
                                    <select class="rb-select"
                                        on:change=move |ev| {
                                            if let Ok(i) = event_target_value(&ev).parse::<usize>() { selected_cs_idx.set(i); }
                                        }>
                                        {cs_list.iter().enumerate().map(|(i, c)| view! { <option value=i.to_string()>{c.name.clone()}</option> }).collect_view()}
                                    </select>
                                    <label>"Font Scheme: "</label>
                                    <select class="rb-select"
                                        on:change=move |ev| {
                                            if let Ok(i) = event_target_value(&ev).parse::<usize>() { selected_fs_idx.set(i); }
                                        }>
                                        {fs_list.iter().enumerate().map(|(i, f)| view! { <option value=i.to_string()>{f.name.clone()}</option> }).collect_view()}
                                    </select>
                                </div>

                                <h3 style="margin:10px 0 4px 0; color:#077568;">"Built-in Publication Templates"</h3>
                                <div class="template-grid">
                                    {move || {
                                        let q = template_filter.get().to_lowercase();
                                        let cs_all = built_in_color_schemes();
                                        let fs_all = built_in_font_schemes();
                                        built_in_templates().into_iter().filter(|t| q.is_empty() || t.name.to_lowercase().contains(&q) || t.category.to_lowercase().contains(&q)).map(|t| {
                                            let tid = t.id;
                                            let cs_sel = cs_all[selected_cs_idx.get().min(cs_all.len()-1)].clone();
                                            let fs_sel = fs_all[selected_fs_idx.get().min(fs_all.len()-1)].clone();
                                            view! {
                                                <div class="template-card" on:click=move |_| {
                                                    let biz = app.doc.with_untracked(|d| d.business_info.clone());
                                                    app.load_template(tid, cs_sel.clone(), fs_sel.clone(), biz);
                                                }>
                                                    <div class="template-icon">{t.accent_icon}</div>
                                                    <strong>{t.name}</strong>
                                                    <span style="font-size:10.5px; color:#077568;">{t.category}</span>
                                                    <span style="font-size:11px; color:#605e5c;">{t.description}</span>
                                                </div>
                                            }
                                        }).collect_view()
                                    }}
                                </div>

                                <h3 style="margin:22px 0 4px 0; color:#077568;">"Blank Page Sizes"</h3>
                                <div class="template-grid">
                                    {built_in_page_sizes().into_iter().map(|ps| {
                                        let setup = ps.setup.clone();
                                        view! {
                                            <div class="template-card" on:click=move |_| {
                                                let cs = built_in_color_schemes()[selected_cs_idx.get_untracked()].clone();
                                                let fs = built_in_font_schemes()[selected_fs_idx.get_untracked()].clone();
                                                let biz = app.doc.with_untracked(|d| d.business_info.clone());
                                                let mut d = mypub_model::Publication::new_blank(ps.name, setup.clone());
                                                d.color_scheme = cs;
                                                d.font_scheme = fs;
                                                d.business_info = biz;
                                                d.print_settings.imposition = setup.layout_type;
                                                crate::storage::save_autosave(&d);
                                                app.doc.set(d);
                                                app.stack.update(|s| s.clear());
                                                app.active_page.set(0);
                                                app.selected_ids.set(Vec::new());
                                                app.backstage_open.set(false);
                                                app.bump_render();
                                            }>
                                                <strong>{ps.name}</strong>
                                                <span style="font-size:11px; color:#077568;">{ps.dimensions_label}</span>
                                                <span style="font-size:10.5px; color:#605e5c;">{ps.category}</span>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        }.into_any()
                    }
                    BackstageSection::Open => {
                        let recents = app.recents.get();
                        view! {
                            <div>
                                <h2>"Open Publication"</h2>
                                <div class="prop-card" style="max-width:540px; margin-bottom:18px;">
                                    <h4>"Open Local .mypub File from Disk"</h4>
                                    <input type="file" accept=".mypub,.mypubt,.json,.zip" on:change=on_open_mypub />
                                </div>
                                <h3 style="color:#077568;">"Recent Publications (Offline Browser Storage)"</h3>
                                <div class="template-grid">
                                    {recents.into_iter().map(|entry| {
                                        let json = entry.doc_json.clone();
                                        view! {
                                            <div class="template-card" on:click=move |_| {
                                                if let Ok(loaded) = serde_json::from_str::<mypub_model::Publication>(&json) {
                                                    app.doc.set(loaded);
                                                    app.stack.update(|s| s.clear());
                                                    app.active_page.set(0);
                                                    app.selected_ids.set(Vec::new());
                                                    app.backstage_open.set(false);
                                                    app.bump_render();
                                                    app.notify("Restored recent publication");
                                                }
                                            }>
                                                <div class="template-icon">"📁"</div>
                                                <strong>{entry.title}</strong>
                                                <span style="font-size:11px; color:#605e5c;">{format!("{} page(s)", entry.page_count)}</span>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        }.into_any()
                    }
                    BackstageSection::Print => {
                        let d = app.doc.get();
                        let sheets = compute_imposition_sheets(&d);
                        let p_svg = mypub_render::page_thumbnail_svg_data_uri(&d, app.active_page.get());
                        view! {
                            <div>
                                <h2>"Print & Imposition Preview"</h2>
                                <div style="display:flex; gap:20px; flex-wrap:wrap;">
                                    <div style="flex:0 0 340px; display:flex; flex-direction:column; gap:10px;">
                                        <div class="prop-card">
                                            <h4>"Layout & Imposition"</h4>
                                            <select class="rb-select"
                                                on:change=move |ev| {
                                                    let v = event_target_value(&ev);
                                                    let imp = match v.as_str() {
                                                        "booklet-side" => LayoutType::BookletSideFold,
                                                        "booklet-top" => LayoutType::BookletTopFold,
                                                        "quarter" => LayoutType::QuarterFoldCard,
                                                        "tent" => LayoutType::TentCard,
                                                        "multi" => LayoutType::MultipleCopiesPerSheet,
                                                        "tiled" => LayoutType::TiledPoster,
                                                        _ => LayoutType::OnePagePerSheet,
                                                    };
                                                    app.commit("Change Print Imposition", ActionTag::ChangePageSetup, None, |doc| doc.print_settings.imposition = imp);
                                                }>
                                                <option value="one" selected=d.print_settings.imposition == LayoutType::OnePagePerSheet>"One Page Per Sheet"</option>
                                                <option value="booklet-side" selected=d.print_settings.imposition == LayoutType::BookletSideFold>"Booklet (Side-Fold Saddle-Stitch)"</option>
                                                <option value="booklet-top" selected=d.print_settings.imposition == LayoutType::BookletTopFold>"Booklet (Top-Fold)"</option>
                                                <option value="quarter" selected=d.print_settings.imposition == LayoutType::QuarterFoldCard>"Quarter-Fold Greeting Card"</option>
                                                <option value="tent" selected=d.print_settings.imposition == LayoutType::TentCard>"Top-Fold Tent Card"</option>
                                                <option value="multi" selected=d.print_settings.imposition == LayoutType::MultipleCopiesPerSheet>"Multiple Copies Per Sheet (N-up)"</option>
                                                <option value="tiled" selected=d.print_settings.imposition == LayoutType::TiledPoster>"Tiled Poster / Banner"</option>
                                            </select>

                                            <label style="margin-top:6px;">"Color Mode:"</label>
                                            <select class="rb-select"
                                                on:change=move |ev| {
                                                    let cm = match event_target_value(&ev).as_str() {
                                                        "cmyk" => ColorMode::Cmyk,
                                                        "spot" => ColorMode::SpotAndCmyk,
                                                        _ => ColorMode::Rgb,
                                                    };
                                                    app.commit("Change Color Mode", ActionTag::ChangePageSetup, None, |doc| doc.print_settings.color_mode = cm);
                                                }>
                                                <option value="rgb" selected=d.print_settings.color_mode == ColorMode::Rgb>"RGB (Desktop / Digital)"</option>
                                                <option value="cmyk" selected=d.print_settings.color_mode == ColorMode::Cmyk>"CMYK (Commercial Press)"</option>
                                                <option value="spot" selected=d.print_settings.color_mode == ColorMode::SpotAndCmyk>"CMYK + Spot Colors"</option>
                                            </select>
                                        </div>

                                        <div class="prop-card">
                                            <h4>"Prepress Marks & Bleed"</h4>
                                            <label><input type="checkbox" prop:checked=d.print_settings.include_bleed
                                                on:change=move |ev| { let c = event_target_checked(&ev); app.commit("Toggle Bleed", ActionTag::ChangePageSetup, None, |doc| doc.print_settings.include_bleed = c); } />" Include Bleed (0.125 in)"</label>
                                            <label><input type="checkbox" prop:checked=d.print_settings.crop_marks
                                                on:change=move |ev| { let c = event_target_checked(&ev); app.commit("Toggle Crop Marks", ActionTag::ChangePageSetup, None, |doc| doc.print_settings.crop_marks = c); } />" Crop Marks"</label>
                                            <label><input type="checkbox" prop:checked=d.print_settings.registration_marks
                                                on:change=move |ev| { let c = event_target_checked(&ev); app.commit("Toggle Registration Marks", ActionTag::ChangePageSetup, None, |doc| doc.print_settings.registration_marks = c); } />" Registration Targets"</label>
                                            <label><input type="checkbox" prop:checked=d.print_settings.color_bars
                                                on:change=move |ev| { let c = event_target_checked(&ev); app.commit("Toggle Color Bars", ActionTag::ChangePageSetup, None, |doc| doc.print_settings.color_bars = c); } />" CMYK Color Bars"</label>
                                            <label><input type="checkbox" prop:checked=d.print_settings.page_info
                                                on:change=move |ev| { let c = event_target_checked(&ev); app.commit("Toggle Page Info", ActionTag::ChangePageSetup, None, |doc| doc.print_settings.page_info = c); } />" Page Information Strip"</label>
                                        </div>

                                        <button id="btn-export-pdf" class="btn-primary" on:click=move |_| app.export_pdf_file()>"🖨️ Generate Print-Ready PDF"</button>
                                        <button class="btn-secondary" on:click=move |_| {
                                            if let Some(w) = web_sys::window() { let _ = w.print(); }
                                        }>"Browser Direct Print"</button>
                                    </div>

                                    <div style="flex:1; min-width:300px;">
                                        <div class="prop-card">
                                            <h4>{format!("Imposed Output Sheets ({} sheet sides)", sheets.len())}</h4>
                                            <ul style="margin:4px 0 10px 18px; padding:0;">
                                                {sheets.into_iter().map(|sh| view! {
                                                    <li>{format!("{} — {:.2} × {:.2} in ({} placed slot(s))", sh.label, sh.sheet_w_pt / 72.0, sh.sheet_h_pt / 72.0, sh.placements.len())}</li>
                                                }).collect_view()}
                                            </ul>
                                            <img src=p_svg style="max-width:360px; border:1px solid #a19f9d; background:#fff; box-shadow:0 3px 10px rgba(0,0,0,0.12);" />
                                        </div>
                                    </div>
                                </div>
                            </div>
                        }.into_any()
                    }
                    BackstageSection::Export => {
                        let d = app.doc.get();
                        view! {
                            <div>
                                <h2>"Export Publication"</h2>
                                <div class="template-grid" style="grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));">
                                    <div class="template-card">
                                        <div class="template-icon">"📕"</div>
                                        <strong>"Create Print-Ready PDF"</strong>
                                        <span style="color:#605e5c;">"Pure-Rust PDF 1.7 with RGB or true DeviceCMYK, BleedBox, TrimBox, Crop Marks, and Booklet/N-up Imposition."</span>
                                        <div style="display:flex; gap:6px; margin-top:6px;">
                                            <button id="btn-export-pdf" class="btn-primary" on:click=move |_| app.export_pdf_file()>"Export PDF"</button>
                                            <button class="btn-secondary" on:click=move |_| {
                                                app.commit("Enable CMYK Commercial Press", ActionTag::ChangePageSetup, None, |doc| {
                                                    doc.print_settings.color_mode = ColorMode::Cmyk;
                                                    doc.print_settings.include_bleed = true;
                                                    doc.print_settings.crop_marks = true;
                                                    doc.print_settings.color_bars = true;
                                                    doc.print_settings.page_info = true;
                                                });
                                                app.export_pdf_file();
                                            }>"CMYK Press PDF"</button>
                                        </div>
                                    </div>

                                    <div class="template-card">
                                        <div class="template-icon">"📦"</div>
                                        <strong>"Pack and Go (Commercial Printer)"</strong>
                                        <span style="color:#605e5c;">"Bundles Print-Ready PDF + .mypub source + original media + Prepress_Report.txt in a single ZIP."</span>
                                        <button class="btn-primary" style="margin-top:6px;" on:click=move |_| app.export_pack_and_go_file()>"Export Pack and Go ZIP"</button>
                                    </div>

                                    <div class="template-card">
                                        <div class="template-icon">"🖼️"</div>
                                        <strong>"Export Images (PNG / JPEG)"</strong>
                                        <span style="color:#605e5c;">"Pure-Rust rasterizer via tiny-skia for web (96 DPI) or print (300 DPI)."</span>
                                        <div style="display:flex; gap:6px; flex-wrap:wrap; margin-top:6px;">
                                            <button class="btn-secondary" on:click=move |_| app.export_png_file(150.0)>"PNG 150 DPI"</button>
                                            <button class="btn-primary" on:click=move |_| app.export_png_file(300.0)>"PNG 300 DPI"</button>
                                            <button class="btn-secondary" on:click=move |_| app.export_jpeg_file(300.0)>"JPEG 300 DPI"</button>
                                        </div>
                                    </div>

                                    <div class="template-card">
                                        <div class="template-icon">"📐"</div>
                                        <strong>"Export Vector SVG"</strong>
                                        <span style="color:#605e5c;">"Resolution-independent SVG of the active page."</span>
                                        <button class="btn-secondary" style="margin-top:6px;" on:click=move |_| app.export_svg_file()>"Export SVG"</button>
                                    </div>

                                    <div class="template-card">
                                        <div class="template-icon">"💾"</div>
                                        <strong>"Native .mypub Archive"</strong>
                                        <span style="color:#605e5c;">"Portable ZIP archive preserving stories, styles, schemes, Master Pages, and embedded media."</span>
                                        <button class="btn-secondary" style="margin-top:6px;" on:click=move |_| app.export_mypub_file()>"Save .mypub"</button>
                                    </div>
                                </div>
                                <p style="margin-top:16px; color:#605e5c;">
                                    {format!("Active Export Mode: {:?}  •  Imposition: {}  •  Bleed: {}  •  Crop Marks: {}",
                                        d.print_settings.color_mode, d.print_settings.imposition.label(),
                                        if d.print_settings.include_bleed { "On" } else { "Off" },
                                        if d.print_settings.crop_marks { "On" } else { "Off" })}
                                </p>
                            </div>
                        }.into_any()
                    }
                    BackstageSection::Tutorial => {
                        let done = app.completed_tutorials.get();
                        view! {
                            <div>
                                <h2>"Interactive Guided Tutorial & Reference Manual"</h2>
                                <div style="display:flex; gap:10px; margin-bottom:14px;">
                                    <button class="btn-primary" on:click=move |_| { app.backstage_open.set(false); app.task_pane.set(TaskPane::Manual); }>"Open Searchable Reference Manual"</button>
                                    <button class="btn-secondary" on:click=move |_| app.export_manual_file()>"Download Printable HTML User Manual"</button>
                                </div>
                                <div class="template-grid" style="grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));">
                                    {all_tutorial_modules().into_iter().map(|m| {
                                        let mid = m.id.clone();
                                        let is_done = done.contains(&m.id);
                                        view! {
                                            <div class="template-card" on:click=move |_| app.start_tutorial(&mid)>
                                                <div style="display:flex; justify-content:space-between;">
                                                    <span style="color:#077568; font-weight:600;">{format!("Module {}", m.number)}</span>
                                                    <span>{if is_done { "✅ Completed".to_string() } else { m.level }}</span>
                                                </div>
                                                <strong>{m.title}</strong>
                                                <span style="font-size:11px; color:#605e5c;">{m.summary}</span>
                                                <span style="font-size:10.5px; color:#077568;">{format!("{} steps • ~{} min — Click to start", m.steps.len(), m.duration_min)}</span>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        }.into_any()
                    }
                    BackstageSection::Options => {
                        let unit = app.doc.get().view.unit;
                        view! {
                            <div>
                                <h2>"MyPublisher Options"</h2>
                                <div class="prop-card" style="max-width:480px;">
                                    <h4>"Measurement Units & Workspace"</h4>
                                    <label>"Display Units:"</label>
                                    <select class="rb-select"
                                        on:change=move |ev| {
                                            let u = match event_target_value(&ev).as_str() {
                                                "cm" => Unit::Centimeters,
                                                "mm" => Unit::Millimeters,
                                                "pt" => Unit::Points,
                                                "pi" => Unit::Picas,
                                                _ => Unit::Inches,
                                            };
                                            app.doc.update(|d| d.view.unit = u);
                                            app.bump_render();
                                        }>
                                        <option value="in" selected=unit == Unit::Inches>"Inches (in)"</option>
                                        <option value="cm" selected=unit == Unit::Centimeters>"Centimeters (cm)"</option>
                                        <option value="mm" selected=unit == Unit::Millimeters>"Millimeters (mm)"</option>
                                        <option value="pt" selected=unit == Unit::Points>"Points (pt)"</option>
                                        <option value="pi" selected=unit == Unit::Picas>"Picas (pi)"</option>
                                    </select>
                                    <p style="font-size:11px; color:#605e5c; margin-top:8px;">
                                        "MyPublisher stores all coordinates internally in exact integer English Metric Units (914,400 EMU = 1 inch) and autosaves offline to your browser."
                                    </p>
                                </div>
                            </div>
                        }.into_any()
                    }
                }}
            </div>
        </div>
    }
}
