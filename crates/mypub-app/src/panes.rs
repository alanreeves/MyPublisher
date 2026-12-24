use leptos::prelude::*;
use mypub_check::IssueSeverity;
use mypub_io::{execute_catalog_merge, execute_mail_merge, import_merge_csv, import_merge_json};
use mypub_model::{parse_measurement, ActionTag, MailMergeRecord, ObjectKind, WordArtWarp};
use mypub_tutorial::{all_tutorial_modules, is_step_complete, search_manual};
use std::collections::BTreeMap;
use wasm_bindgen::JsCast;
use crate::state::{AppState, TaskPane};

#[component]
pub fn RightTaskPane() -> impl IntoView {
    let app = expect_context::<AppState>();

    view! {
        <Show when=move || app.task_pane.get() != TaskPane::None>
            <aside class="task-pane">
                <div class="pane-header">
                    <span>{move || match app.task_pane.get() {
                        TaskPane::FormatObject => "Format Object",
                        TaskPane::DesignChecker => "Design Checker (Preflight)",
                        TaskPane::Spelling => "Offline Spell Checker",
                        TaskPane::GraphicsManager => "Graphics Manager",
                        TaskPane::MailMerge => "Mail & Catalog Merge",
                        TaskPane::FindReplace => "Find & Replace",
                        TaskPane::BusinessInfo => "Business Information",
                        TaskPane::Tutorial => "🎓 Interactive Tutorial",
                        TaskPane::Manual => "📖 Reference Manual",
                        TaskPane::None => "",
                    }}</span>
                    <button class="rb-small" on:click=move |_| app.task_pane.set(TaskPane::None)>"✕"</button>
                </div>
                <div class="task-pane-body">
                    {move || match app.task_pane.get() {
                        TaskPane::Tutorial => view! { <TutorialPane /> }.into_any(),
                        TaskPane::Manual => view! { <ManualPane /> }.into_any(),
                        TaskPane::FormatObject => view! { <FormatObjectPane /> }.into_any(),
                        TaskPane::DesignChecker => view! { <DesignCheckerPane /> }.into_any(),
                        TaskPane::Spelling => view! { <SpellingPane /> }.into_any(),
                        TaskPane::GraphicsManager => view! { <GraphicsManagerPane /> }.into_any(),
                        TaskPane::MailMerge => view! { <MailMergePane /> }.into_any(),
                        TaskPane::FindReplace => view! { <FindReplacePane /> }.into_any(),
                        TaskPane::BusinessInfo => view! { <BusinessInfoPane /> }.into_any(),
                        TaskPane::None => view! { <div /> }.into_any(),
                    }}
                </div>
            </aside>
        </Show>
    }
}

#[component]
fn TutorialPane() -> impl IntoView {
    let app = expect_context::<AppState>();
    let modules = all_tutorial_modules();

    view! {
        <div class="prop-card">
            <h4>"Select Guided Module (12 Lessons)"</h4>
            <select class="rb-select"
                on:change=move |ev| {
                    let mid = event_target_value(&ev);
                    app.start_tutorial(&mid);
                }>
                {modules.iter().map(|m| {
                    let id = m.id.clone();
                    let done = app.completed_tutorials.get().contains(&id);
                    let lbl = format!("{}{}. {} ({})", if done { "✅ " } else { "" }, m.number, m.title, m.level);
                    view! {
                        <option value=id.clone() selected=move || app.active_tutorial_id.get().as_deref() == Some(id.as_str())>{lbl}</option>
                    }
                }).collect_view()}
            </select>
            <div style="display:flex; justify-content:space-between; font-size:11px; color:#605e5c;">
                <span>{move || format!("Completed: {} / 12 modules", app.completed_tutorials.get().len())}</span>
                <button class="rb-small" on:click=move |_| app.task_pane.set(TaskPane::Manual)>"📖 Manual"</button>
            </div>
        </div>

        {move || {
            let active_id = app.active_tutorial_id.get().unwrap_or_else(|| "mod-01-workspace".into());
            let all = all_tutorial_modules();
            let Some(m) = all.into_iter().find(|m| m.id == active_id) else {
                return view! { <p>"Choose a module above."</p> }.into_any();
            };
            let _rev = app.render_rev.get();
            let doc = app.doc.get();
            let actions = app.stack.with(|s| s.action_log().to_vec());
            let mod_id = m.id.clone();
            let next_id = all_tutorial_modules().get(m.number).map(|nm| nm.id.clone());

            view! {
                <div style="display:flex; flex-direction:column; gap:8px;">
                    <div>
                        <strong style="color:#077568; font-size:13px;">{format!("Module {}: {}", m.number, m.title)}</strong>
                        <p style="margin:4px 0; font-size:11.5px; color:#605e5c;">{m.summary}</p>
                        <button class="btn-secondary" style="font-size:11px;" on:click=move |_| app.start_tutorial(&mod_id)>"↻ Reset Starter Sample"</button>
                    </div>

                    {m.steps.into_iter().enumerate().map(|(i, step)| {
                        let done = is_step_complete(&step.verifier, &doc, &actions);
                        view! {
                            <div class="tutorial-step-card" class:done=done>
                                <div style="display:flex; justify-content:space-between; font-weight:600;">
                                    <span>{format!("Step {}: {}", i + 1, step.title)}</span>
                                    <span>{if done { "✅" } else { "○" }}</span>
                                </div>
                                <p style="margin:4px 0; font-size:11.5px;">{step.instruction}</p>
                                <div style="font-size:10.5px; color:#077568;">{format!("💡 {}", step.hint)}</div>
                            </div>
                        }
                    }).collect_view()}

                    {next_id.map(|nid| view! {
                        <button class="btn-primary" on:click=move |_| app.start_tutorial(&nid)>"Next Module →"</button>
                    })}
                </div>
            }.into_any()
        }}
    }
}

#[component]
fn ManualPane() -> impl IntoView {
    let app = expect_context::<AppState>();
    view! {
        <div style="display:flex; gap:6px;">
            <input class="rb-input" style="flex:1;" placeholder="Search manual (e.g. CMYK, drop cap, booklet)…"
                prop:value=move || app.manual_query.get()
                on:input=move |ev| app.manual_query.set(event_target_value(&ev)) />
            <button class="btn-secondary" title="Export Printable HTML Manual" on:click=move |_| app.export_manual_file()>"⬇ HTML"</button>
        </div>

        {move || {
            let hits = search_manual(&app.manual_query.get());
            if hits.is_empty() {
                return view! { <p style="color:#605e5c;">"No matching sections found."</p> }.into_any();
            }
            hits.into_iter().map(|sec| view! {
                <details class="prop-card" open=move || !app.manual_query.get().is_empty()>
                    <summary style="cursor:pointer; font-weight:600; color:#077568;">
                        {format!("{} — {}", sec.chapter, sec.title)}
                    </summary>
                    <div class="manual-body selectable" style="margin-top:6px;">{sec.body}</div>
                </details>
            }).collect_view().into_any()
        }}
    }
}

#[component]
fn FormatObjectPane() -> impl IntoView {
    let app = expect_context::<AppState>();

    view! {
        {move || {
            let Some(obj) = app.primary_selected_object() else {
                return view! { <p style="color:#605e5c;">"Select any Text Box, Shape, Picture, Table, or WordArt on the canvas to inspect and edit its exact properties."</p> }.into_any();
            };
            let oid = obj.id;
            let unit = app.doc.with(|d| d.view.unit);

            view! {
                <div style="display:flex; flex-direction:column; gap:10px;">
                    <div class="prop-card">
                        <h4>{format!("Size & Position ({})", obj.name)}</h4>
                        <div class="prop-grid">
                            <div class="prop-field">
                                <label>"X"</label>
                                <input class="rb-input" prop:value=unit.format(obj.bounds.x)
                                    on:change=move |ev| {
                                        if let Some(v) = parse_measurement(&event_target_value(&ev), unit) {
                                            app.commit("Set X", ActionTag::TransformObject, None, |d| { if let Some((_, o)) = d.find_object_mut(oid) { o.bounds.x = v; } });
                                        }
                                    } />
                            </div>
                            <div class="prop-field">
                                <label>"Y"</label>
                                <input class="rb-input" prop:value=unit.format(obj.bounds.y)
                                    on:change=move |ev| {
                                        if let Some(v) = parse_measurement(&event_target_value(&ev), unit) {
                                            app.commit("Set Y", ActionTag::TransformObject, None, |d| { if let Some((_, o)) = d.find_object_mut(oid) { o.bounds.y = v; } });
                                        }
                                    } />
                            </div>
                            <div class="prop-field">
                                <label>"Width"</label>
                                <input class="rb-input" prop:value=unit.format(obj.bounds.width)
                                    on:change=move |ev| {
                                        if let Some(v) = parse_measurement(&event_target_value(&ev), unit) {
                                            app.commit("Set Width", ActionTag::TransformObject, None, |d| { if let Some((_, o)) = d.find_object_mut(oid) { o.bounds.width = v; } });
                                        }
                                    } />
                            </div>
                            <div class="prop-field">
                                <label>"Height"</label>
                                <input class="rb-input" prop:value=unit.format(obj.bounds.height)
                                    on:change=move |ev| {
                                        if let Some(v) = parse_measurement(&event_target_value(&ev), unit) {
                                            app.commit("Set Height", ActionTag::TransformObject, None, |d| { if let Some((_, o)) = d.find_object_mut(oid) { o.bounds.height = v; } });
                                        }
                                    } />
                            </div>
                            <div class="prop-field">
                                <label>"Rotation (deg)"</label>
                                <input class="rb-input" type="number" prop:value=format!("{:.1}", obj.rotation_deg)
                                    on:change=move |ev| {
                                        if let Ok(deg) = event_target_value(&ev).parse::<f64>() {
                                            app.commit("Set Rotation", ActionTag::TransformObject, None, |d| { if let Some((_, o)) = d.find_object_mut(oid) { o.rotation_deg = deg; } });
                                        }
                                    } />
                            </div>
                            <div class="prop-field">
                                <label>"Opacity (%)"</label>
                                <input class="rb-input" type="number" min="10" max="100" prop:value=format!("{}", (obj.opacity * 100.0).round() as i32)
                                    on:change=move |ev| {
                                        if let Ok(pct) = event_target_value(&ev).parse::<f32>() {
                                            app.commit("Set Opacity", ActionTag::StyleShape, None, |d| { if let Some((_, o)) = d.find_object_mut(oid) { o.opacity = (pct / 100.0).clamp(0.1, 1.0); } });
                                        }
                                    } />
                            </div>
                        </div>
                    </div>

                    {match obj.kind {
                        ObjectKind::WordArt(wa) => view! {
                            <div class="prop-card">
                                <h4>"WordArt Text & Warp"</h4>
                                <input class="rb-input" prop:value=wa.text.clone()
                                    on:change=move |ev| {
                                        let t = event_target_value(&ev);
                                        app.commit("Edit WordArt", ActionTag::InsertWordArt, None, |d| {
                                            if let Some((_, o)) = d.find_object_mut(oid) {
                                                if let ObjectKind::WordArt(ref mut w) = o.kind { w.text = t; }
                                            }
                                        });
                                    } />
                                <select class="rb-select"
                                    on:change=move |ev| {
                                        let warp = match event_target_value(&ev).as_str() {
                                            "plain" => WordArtWarp::Plain,
                                            "archdown" => WordArtWarp::ArchDown,
                                            "wave" => WordArtWarp::Wave,
                                            "chevron" => WordArtWarp::ChevronUp,
                                            "slant" => WordArtWarp::SlantUp,
                                            _ => WordArtWarp::ArchUp,
                                        };
                                        app.commit("Change WordArt Warp", ActionTag::StyleShape, None, |d| {
                                            if let Some((_, o)) = d.find_object_mut(oid) {
                                                if let ObjectKind::WordArt(ref mut w) = o.kind { w.warp = warp; }
                                            }
                                        });
                                    }>
                                    <option value="archup">"Arch Up"</option>
                                    <option value="archdown">"Arch Down"</option>
                                    <option value="wave">"Wave"</option>
                                    <option value="chevron">"Chevron"</option>
                                    <option value="slant">"Slant Up"</option>
                                    <option value="plain">"Plain"</option>
                                </select>
                            </div>
                        }.into_any(),
                        ObjectKind::Table(tbl) => view! {
                            <div class="prop-card">
                                <h4>"Edit Table Cells"</h4>
                                <div style="max-height:240px; overflow:auto;">
                                    <table class="merge-table">
                                        {(0..tbl.rows).map(|r| view! {
                                            <tr>
                                                {(0..tbl.cols).map(|c| {
                                                    let val = tbl.cells[r][c].text.clone();
                                                    view! {
                                                        <td>
                                                            <input class="rb-input" style="width:68px;" prop:value=val
                                                                on:change=move |ev| {
                                                                    let txt = event_target_value(&ev);
                                                                    app.commit("Edit Table Cell", ActionTag::EditTable, None, |d| {
                                                                        if let Some((_, o)) = d.find_object_mut(oid) {
                                                                            if let ObjectKind::Table(ref mut t) = o.kind {
                                                                                t.cells[r][c].text = txt;
                                                                            }
                                                                        }
                                                                    });
                                                                } />
                                                        </td>
                                                    }
                                                }).collect_view()}
                                            </tr>
                                        }).collect_view()}
                                    </table>
                                </div>
                            </div>
                        }.into_any(),
                        ObjectKind::Shape(sd) => view! {
                            <div class="prop-card">
                                <h4>"Shape Label & Adjustment"</h4>
                                <input class="rb-input" placeholder="Optional inside text label…"
                                    prop:value=sd.label.clone().unwrap_or_default()
                                    on:change=move |ev| {
                                        let v = event_target_value(&ev);
                                        app.commit("Edit Shape Label", ActionTag::StyleShape, None, |d| {
                                            if let Some((_, o)) = d.find_object_mut(oid) {
                                                if let ObjectKind::Shape(ref mut s) = o.kind {
                                                    s.label = if v.is_empty() { None } else { Some(v) };
                                                }
                                            }
                                        });
                                    } />
                                <label>"Corner / Star Adjustment:"</label>
                                <input type="range" min="5" max="48"
                                    prop:value=format!("{}", (sd.adjustments.first().copied().unwrap_or(0.2) * 100.0) as i32)
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            app.commit("Adjust Shape", ActionTag::StyleShape, Some("adj"), |d| {
                                                if let Some((_, o)) = d.find_object_mut(oid) {
                                                    if let ObjectKind::Shape(ref mut s) = o.kind {
                                                        if s.adjustments.is_empty() { s.adjustments.push(v / 100.0); }
                                                        else { s.adjustments[0] = v / 100.0; }
                                                    }
                                                }
                                            });
                                        }
                                    } />
                            </div>
                        }.into_any(),
                        _ => view! { <div /> }.into_any(),
                    }}
                </div>
            }.into_any()
        }}
    }
}

#[component]
fn DesignCheckerPane() -> impl IntoView {
    let app = expect_context::<AppState>();
    view! {
        <button class="btn-primary" on:click=move |_| app.run_design_check()>"↻ Re-Run Design Checker"</button>
        {move || {
            let issues = app.design_issues.get();
            if issues.is_empty() {
                return view! {
                    <div class="tutorial-step-card done">
                        <strong>"✅ Publication Passed Preflight!"</strong>
                        <p style="margin:4px 0 0 0;">"No overflowing text boxes, empty frames, off-page objects, or low-DPI pictures were detected."</p>
                    </div>
                }.into_any();
            }
            issues.into_iter().map(|iss| {
                let cls = match iss.severity {
                    IssueSeverity::Error => "issue-card err",
                    IssueSeverity::Warning => "issue-card warn",
                    IssueSeverity::Info => "issue-card info",
                };
                let p_idx = iss.page_index;
                let oid = iss.object_id;
                let fix = iss.quick_fix.clone();
                view! {
                    <div class=cls>
                        <strong>{iss.title}</strong>
                        <span style="font-size:11px; color:#605e5c;">{iss.detail}</span>
                        <div style="display:flex; gap:6px; margin-top:4px;">
                            <button class="btn-secondary" on:click=move |_| {
                                app.active_page.set(p_idx);
                                if let Some(id) = oid { app.select_objects(vec![id]); }
                            }>"Go to Item"</button>
                            {fix.map(|f| view! {
                                <button class="btn-primary" on:click=move |_| app.apply_design_fix(f.clone())>"⚡ Quick Fix"</button>
                            })}
                        </div>
                    </div>
                }
            }).collect_view().into_any()
        }}
    }
}

#[component]
fn SpellingPane() -> impl IntoView {
    let app = expect_context::<AppState>();
    view! {
        <button class="btn-primary" on:click=move |_| app.run_spell_check()>"↻ Re-Check Spelling"</button>
        {move || {
            let errs = app.spelling_errors.get();
            if errs.is_empty() {
                return view! { <div class="tutorial-step-card done"><strong>"✅ No spelling issues found!"</strong></div> }.into_any();
            }
            errs.into_iter().take(30).map(|err| {
                let bad_word = err.word.clone();
                let sid = err.story_id;
                let add_w = err.word.clone();
                view! {
                    <div class="issue-card warn">
                        <strong>{format!("Not in dictionary: \"{}\"", err.word)}</strong>
                        <div style="display:flex; gap:4px; flex-wrap:wrap; margin-top:4px;">
                            {err.suggestions.into_iter().map(|sug| {
                                let bw = bad_word.clone();
                                let rep = sug.clone();
                                view! {
                                    <button class="btn-secondary" on:click=move |_| {
                                        let b = bw.clone();
                                        let r = rep.clone();
                                        app.commit(&format!("Replace {b} -> {r}"), ActionTag::EditText, None, |d| {
                                            if let Some(st) = d.get_story_mut(sid) {
                                                let cur = st.plain_text();
                                                st.set_plain_text(&cur.replacen(&b, &r, 1));
                                            }
                                        });
                                        app.run_spell_check();
                                    }>{sug}</button>
                                }
                            }).collect_view()}
                            <button class="rb-small" on:click=move |_| {
                                let w = add_w.clone();
                                app.custom_dict.update(|dict| {
                                    if !dict.contains(&w) { dict.push(w); }
                                    crate::storage::save_custom_dict(dict);
                                });
                                app.run_spell_check();
                            }>"+ Add to Dictionary"</button>
                        </div>
                    </div>
                }
            }).collect_view().into_any()
        }}
    }
}

#[component]
fn GraphicsManagerPane() -> impl IntoView {
    let app = expect_context::<AppState>();
    view! {
        {move || {
            let doc = app.doc.get();
            let mut items = Vec::new();
            for (p_idx, p) in doc.pages.iter().enumerate() {
                for o in &p.objects {
                    if let ObjectKind::Picture(pic) = &o.kind {
                        items.push((p_idx, o.id, o.name.clone(), o.bounds, pic.asset_id));
                    }
                }
            }
            if items.is_empty() {
                return view! { <p style="color:#605e5c;">"No pictures in this publication yet. Use Insert → Pictures."</p> }.into_any();
            }
            items.into_iter().map(|(pi, oid, name, bounds, aid)| {
                let info = if let Some(a) = aid.and_then(|id| doc.get_asset(id)) {
                    let dpi = (a.width as f64 / bounds.width.to_inches().max(0.1)).min(a.height as f64 / bounds.height.to_inches().max(0.1));
                    format!("{}×{} px • Effective {:.0} DPI", a.width, a.height, dpi)
                } else {
                    "Empty Picture Placeholder".into()
                };
                view! {
                    <div class="prop-card">
                        <strong>{format!("{} (Page {})", name, pi + 1)}</strong>
                        <span style="font-size:11px; color:#605e5c;">{info}</span>
                        <button class="btn-secondary" on:click=move |_| {
                            app.active_page.set(pi);
                            app.select_objects(vec![oid]);
                        }>"Select Picture"</button>
                    </div>
                }
            }).collect_view().into_any()
        }}
    }
}

#[component]
fn MailMergePane() -> impl IntoView {
    let app = expect_context::<AppState>();

    let on_upload_data = move |ev: web_sys::Event| {
        let Some(input) = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()) else { return; };
        let Some(files) = input.files() else { return; };
        let Some(file) = files.get(0) else { return; };
        let fname = file.name();
        let app_c = app;
        wasm_bindgen_futures::spawn_local(async move {
            if let Ok(js_txt) = wasm_bindgen_futures::JsFuture::from(file.text()).await {
                let txt = js_txt.as_string().unwrap_or_default();
                let parsed = if fname.to_lowercase().ends_with(".json") {
                    import_merge_json(&fname, &txt)
                } else if fname.to_lowercase().ends_with(".tsv") {
                    import_merge_csv(&fname, &txt, b'\t')
                } else {
                    import_merge_csv(&fname, &txt, b',')
                };
                match parsed {
                    Ok(data) => {
                        let count = data.records.len();
                        app_c.commit("Import Recipient List", ActionTag::ImportMailMergeData, None, |d| d.mail_merge = data);
                        app_c.notify(format!("Imported {count} recipient(s) from {fname}"));
                    }
                    Err(e) => app_c.notify(format!("Import error: {e}")),
                }
            }
        });
    };

    view! {
        <div class="prop-card">
            <h4>"Import CSV / TSV / JSON Recipients"</h4>
            <input type="file" accept=".csv,.tsv,.json,.txt" on:change=on_upload_data />
            <button class="btn-secondary" on:click=move |_| {
                app.commit("Add Recipient Row", ActionTag::ImportMailMergeData, None, |d| {
                    let mut fields = BTreeMap::new();
                    for col in &d.mail_merge.columns {
                        fields.insert(col.clone(), format!("New {col}"));
                    }
                    d.mail_merge.records.push(MailMergeRecord { included: true, fields });
                });
            }>"+ Add New Recipient Row"</button>
        </div>

        <div class="prop-card">
            <h4>{move || format!("Recipients ({})", app.doc.with(|d| d.mail_merge.records.len()))}</h4>
            <div style="max-height:240px; overflow:auto;">
                {move || {
                    let mm = app.doc.with(|d| d.mail_merge.clone());
                    let cols: Vec<String> = mm.columns.iter().take(3).cloned().collect();
                    view! {
                        <table class="merge-table">
                            <thead>
                                <tr>
                                    <th>"✓"</th>
                                    {cols.iter().map(|c| view! { <th>{c.clone()}</th> }).collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                {mm.records.into_iter().enumerate().map(|(r_idx, rec)| {
                                    let cols_r = cols.clone();
                                    view! {
                                        <tr>
                                            <td>
                                                <input type="checkbox" prop:checked=rec.included
                                                    on:change=move |ev| {
                                                        let chk = event_target_checked(&ev);
                                                        app.doc.update(|d| {
                                                            if let Some(r) = d.mail_merge.records.get_mut(r_idx) { r.included = chk; }
                                                        });
                                                    } />
                                            </td>
                                            {cols_r.into_iter().map(|c| {
                                                let v = rec.fields.get(&c).cloned().unwrap_or_default();
                                                let ck = c.clone();
                                                view! {
                                                    <td>
                                                        <input class="rb-input" style="width:74px;" prop:value=v
                                                            on:change=move |ev| {
                                                                let nv = event_target_value(&ev);
                                                                let key = ck.clone();
                                                                app.doc.update(|d| {
                                                                    if let Some(r) = d.mail_merge.records.get_mut(r_idx) {
                                                                        r.fields.insert(key, nv);
                                                                    }
                                                                });
                                                                app.bump_render();
                                                            } />
                                                    </td>
                                                }
                                            }).collect_view()}
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody>
                        </table>
                    }
                }}
            </div>
            <div style="display:flex; gap:6px; margin-top:6px;">
                <button class="btn-primary" style="flex:1;" on:click=move |_| {
                    let merged = app.doc.with_untracked(execute_mail_merge);
                    app.doc.set(merged);
                    app.active_page.set(0);
                    app.record_event(ActionTag::ExecuteMailMerge);
                    app.bump_render();
                    app.notify("Created Mail Merged publication");
                }>"Mail Merge"</button>
                <button class="btn-secondary" style="flex:1;" on:click=move |_| {
                    let merged = app.doc.with_untracked(execute_catalog_merge);
                    app.doc.set(merged);
                    app.active_page.set(0);
                    app.record_event(ActionTag::ExecuteMailMerge);
                    app.bump_render();
                    app.notify("Created Catalog Merged publication");
                }>"Catalog Merge"</button>
            </div>
        </div>
    }
}

#[component]
fn FindReplacePane() -> impl IntoView {
    let app = expect_context::<AppState>();
    let find_str = RwSignal::new(String::new());
    let replace_str = RwSignal::new(String::new());

    view! {
        <div class="prop-card">
            <h4>"Find & Replace Across All Stories"</h4>
            <div class="prop-field">
                <label>"Find what:"</label>
                <input class="rb-input" prop:value=move || find_str.get() on:input=move |ev| find_str.set(event_target_value(&ev)) />
            </div>
            <div class="prop-field">
                <label>"Replace with:"</label>
                <input class="rb-input" prop:value=move || replace_str.get() on:input=move |ev| replace_str.set(event_target_value(&ev)) />
            </div>
            <button class="btn-primary" on:click=move |_| {
                let f = find_str.get_untracked();
                let r = replace_str.get_untracked();
                if f.is_empty() { return; }
                let mut count = 0usize;
                app.commit("Find & Replace All", ActionTag::EditText, None, |doc| {
                    for st in doc.stories.values_mut() {
                        let txt = st.plain_text();
                        if txt.contains(&f) {
                            count += txt.matches(&f).count();
                            st.set_plain_text(&txt.replace(&f, &r));
                        }
                    }
                });
                app.notify(format!("Replaced {count} occurrence(s)"));
            }>"Replace All"</button>
        </div>
    }
}

#[component]
fn BusinessInfoPane() -> impl IntoView {
    let app = expect_context::<AppState>();
    let biz = move || app.doc.with(|d| d.business_info.clone());

    fn update_field(app: AppState, f: impl FnOnce(&mut mypub_model::BusinessInfoSet)) {
        app.commit("Update Business Information", ActionTag::UpdateBusinessInfo, None, |d| {
            f(&mut d.business_info);
        });
    }

    view! {
        <div class="prop-card">
            <h4>"Business Information Set"</h4>
            <div class="prop-field"><label>"Organization"</label>
                <input class="rb-input" prop:value=move || biz().organization
                    on:change=move |ev| { let v = event_target_value(&ev); update_field(app, move |b| b.organization = v); } />
            </div>
            <div class="prop-field"><label>"Individual Name"</label>
                <input class="rb-input" prop:value=move || biz().individual_name
                    on:change=move |ev| { let v = event_target_value(&ev); update_field(app, move |b| b.individual_name = v); } />
            </div>
            <div class="prop-field"><label>"Job Title"</label>
                <input class="rb-input" prop:value=move || biz().job_title
                    on:change=move |ev| { let v = event_target_value(&ev); update_field(app, move |b| b.job_title = v); } />
            </div>
            <div class="prop-field"><label>"Address"</label>
                <input class="rb-input" prop:value=move || biz().address
                    on:change=move |ev| { let v = event_target_value(&ev); update_field(app, move |b| b.address = v); } />
            </div>
            <div class="prop-field"><label>"Phone"</label>
                <input class="rb-input" prop:value=move || biz().phone
                    on:change=move |ev| { let v = event_target_value(&ev); update_field(app, move |b| b.phone = v); } />
            </div>
            <div class="prop-field"><label>"Email"</label>
                <input class="rb-input" prop:value=move || biz().email
                    on:change=move |ev| { let v = event_target_value(&ev); update_field(app, move |b| b.email = v); } />
            </div>
            <div class="prop-field"><label>"Website"</label>
                <input class="rb-input" prop:value=move || biz().website
                    on:change=move |ev| { let v = event_target_value(&ev); update_field(app, move |b| b.website = v); } />
            </div>
            <div class="prop-field"><label>"Tagline"</label>
                <input class="rb-input" prop:value=move || biz().tagline
                    on:change=move |ev| { let v = event_target_value(&ev); update_field(app, move |b| b.tagline = v); } />
            </div>
            <button class="btn-primary" style="margin-top:6px;" on:click=move |_| {
                let p_idx = app.active_page.get_untracked();
                let b = app.doc.with_untracked(|d| d.business_info.clone());
                app.commit("Insert Business Info Block", ActionTag::UpdateBusinessInfo, None, |d| {
                    let txt = format!("{}\n{} — {}\n{}\n{} | {}\n{}", b.organization, b.individual_name, b.job_title, b.address, b.phone, b.email, b.website);
                    d.add_text_box(p_idx, mypub_model::Rect::from_inches(0.75, 8.6, 4.5, 1.5), txt);
                });
                app.notify("Inserted Business Information block onto page");
            }>"+ Insert Info Block on Page"</button>
        </div>
    }
}
