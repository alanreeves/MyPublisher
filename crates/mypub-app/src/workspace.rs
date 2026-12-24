use leptos::prelude::*;
use mypub_layout::{hit_test_handle, hit_test_marquee, hit_test_point, resize_rect, snap_rect, HandleKind};
use mypub_model::{ActionTag, Emu, ObjectId, ObjectKind, Point, Rect};
use mypub_render::{page_origin_px, page_thumbnail_svg_data_uri, render_viewport_canvas, RenderOverlay};
use mypub_text::{collect_page_obstacles, layout_story};
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};
use crate::state::{AppState, RibbonTab, TaskPane};

#[derive(Clone, Debug)]
enum DragMode {
    None,
    Move { start_pt: Point, orig_bounds: Vec<(ObjectId, Rect)> },
    Resize { id: ObjectId, handle: HandleKind, start_pt: Point, orig: Rect },
    Rotate { id: ObjectId, center: Point, start_angle: f64, orig_deg: f64 },
    Marquee { start_pt: Point },
    Pan { start_x: f64, start_y: f64, orig_px: f64, orig_py: f64 },
}

#[component]
pub fn PageNavPane() -> impl IntoView {
    let app = expect_context::<AppState>();

    view! {
        <Show when=move || app.doc.with(|d| d.view.show_page_nav)>
            <aside class="page-nav">
                <div class="pane-header">
                    <span>"Page Navigation"</span>
                    <button class="rb-small" title="Insert Page" on:click=move |_| app.insert_page(false)>"+"</button>
                </div>
                <div class="page-nav-list">
                    {move || {
                        let _rev = app.render_rev.get();
                        let d = app.doc.get();
                        let active = app.active_page.get();
                        (0..d.pages.len()).map(|idx| {
                            let thumb = page_thumbnail_svg_data_uri(&d, idx);
                            let name = d.pages[idx].name.clone();
                            view! {
                                <div class="page-thumb-card" class:active=move || active == idx
                                    on:click=move |_| {
                                        app.active_page.set(idx);
                                        app.selected_ids.set(Vec::new());
                                        app.editing_text_id.set(None);
                                        app.bump_render();
                                    }>
                                    <img class="page-thumb-img" src=thumb alt=name.clone() />
                                    <div class="page-thumb-label">{name}</div>
                                </div>
                            }
                        }).collect_view()
                    }}
                </div>
                <div class="page-nav-footer">
                    <button class="btn-secondary" style="flex:1; font-size:10.5px;" on:click=move |_| app.insert_page(true)>"Duplicate"</button>
                    <button class="btn-secondary" style="flex:1; font-size:10.5px;" on:click=move |_| app.delete_active_page()>"Delete"</button>
                </div>
            </aside>
        </Show>
    }
}

#[component]
pub fn CanvasViewport() -> impl IntoView {
    let app = expect_context::<AppState>();
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();
    let drag_mode = RwSignal::new(DragMode::None);
    let spot = move |id: &'static str| app.active_spotlight_id().as_deref() == Some(id);

    // Reactive paint effect: redraws the HiDPI Canvas whenever document, selection, pan/zoom, or guides change
    Effect::new(move |_| {
        let _rev = app.render_rev.get();
        let doc = app.doc.get();
        let overlay = RenderOverlay {
            active_page_index: app.active_page.get(),
            selected_ids: app.selected_ids.get(),
            editing_text_id: app.editing_text_id.get(),
            linking_from_id: app.linking_from_id.get(),
            marquee_rect: app.marquee_rect.get(),
            smart_guides: app.smart_guides.get(),
            pan_x_px: app.pan_x.get(),
            pan_y_px: app.pan_y.get(),
            screen_dpi: 96.0,
        };
        if let Some(canvas_el) = canvas_ref.get() {
            let canvas: &HtmlCanvasElement = &canvas_el;
            let rect = canvas.get_bounding_client_rect();
            let css_w = rect.width().max(320.0);
            let css_h = rect.height().max(240.0);
            let dpr = web_sys::window().map(|w| w.device_pixel_ratio()).unwrap_or(1.0);
            if let Ok(Some(ctx_obj)) = canvas.get_context("2d") {
                if let Ok(ctx) = ctx_obj.dyn_into::<CanvasRenderingContext2d>() {
                    render_viewport_canvas(canvas, &ctx, &doc, &overlay, css_w, css_h, dpr);
                }
            }
        }
    });

    let client_to_page_pt = move |ev: &web_sys::MouseEvent| -> Option<(Point, f64)> {
        let canvas_el = canvas_ref.get()?;
        let rect = canvas_el.get_bounding_client_rect();
        let mx = ev.client_x() as f64 - rect.left();
        let my = ev.client_y() as f64 - rect.top();
        let doc = app.doc.get_untracked();
        let overlay = RenderOverlay {
            active_page_index: app.active_page.get_untracked(),
            pan_x_px: app.pan_x.get_untracked(),
            pan_y_px: app.pan_y.get_untracked(),
            screen_dpi: 96.0,
            ..Default::default()
        };
        let (ox, oy, px_per_emu) = page_origin_px(rect.width(), rect.height(), &doc, &overlay);
        let ex = Emu(((mx - ox) / px_per_emu).round() as i64);
        let ey = Emu(((my - oy) / px_per_emu).round() as i64);
        Some((Point::new(ex, ey), px_per_emu))
    };

    let on_mousedown = move |ev: web_sys::MouseEvent| {
        if ev.button() == 1 {
            // Middle-mouse pan
            drag_mode.set(DragMode::Pan {
                start_x: ev.client_x() as f64,
                start_y: ev.client_y() as f64,
                orig_px: app.pan_x.get_untracked(),
                orig_py: app.pan_y.get_untracked(),
            });
            return;
        }
        let Some((pt, px_per_emu)) = client_to_page_pt(&ev) else { return; };
        let p_idx = app.active_page.get_untracked();
        let doc = app.doc.get_untracked();
        let Some(page) = doc.pages.get(p_idx) else { return; };

        // 1. Handle Create Link (Story Flow) pitcher click
        if let Some(src_id) = app.linking_from_id.get_untracked() {
            if let Some(target_id) = hit_test_point(page, pt) {
                let mut linked = false;
                app.commit("Link Text Boxes", ActionTag::LinkTextBoxes, None, |d| {
                    linked = d.link_text_boxes(src_id, target_id);
                });
                app.linking_from_id.set(None);
                app.notify(if linked { "Linked Text Boxes — story now flows between frames!" } else { "Select a different Text Box to link" });
                return;
            }
            app.linking_from_id.set(None);
        }

        // 2. Check Resize / Rotate handles on single selected object
        let sel = app.selected_ids.get_untracked();
        if sel.len() == 1 {
            if let Some((_, obj)) = doc.find_object(sel[0]) {
                let tol = Emu((8.0 / px_per_emu).round() as i64);
                let rot_off = Emu((22.0 / px_per_emu).round() as i64);
                if let Some(handle) = hit_test_handle(obj.bounds, pt, tol, rot_off) {
                    if handle == HandleKind::Rotate {
                        let c = obj.bounds.center();
                        let angle = ((pt.y - c.y).0 as f64).atan2((pt.x - c.x).0 as f64);
                        drag_mode.set(DragMode::Rotate {
                            id: obj.id,
                            center: c,
                            start_angle: angle,
                            orig_deg: obj.rotation_deg,
                        });
                    } else {
                        drag_mode.set(DragMode::Resize {
                            id: obj.id,
                            handle,
                            start_pt: pt,
                            orig: obj.bounds,
                        });
                    }
                    return;
                }
            }
        }

        // 3. Object hit test
        if let Some(hit_id) = hit_test_point(page, pt) {
            let new_sel = if ev.shift_key() {
                let mut v = sel.clone();
                if !v.contains(&hit_id) { v.push(hit_id); }
                v
            } else if sel.contains(&hit_id) {
                sel
            } else {
                vec![hit_id]
            };
            app.select_objects(new_sel.clone());
            // Auto-switch to contextual tab? Keep user's tab unless double-clicked, or reveal contextual tab
            let orig_bounds: Vec<(ObjectId, Rect)> = new_sel
                .iter()
                .filter_map(|id| doc.find_object(*id).map(|(_, o)| (*id, o.bounds)))
                .collect();
            drag_mode.set(DragMode::Move { start_pt: pt, orig_bounds });
        } else {
            app.select_objects(Vec::new());
            app.editing_text_id.set(None);
            drag_mode.set(DragMode::Marquee { start_pt: pt });
        }
    };

    let on_mousemove = move |ev: web_sys::MouseEvent| {
        let Some((pt, _)) = client_to_page_pt(&ev) else { return; };
        app.cursor_emu.set((pt.x, pt.y));

        match drag_mode.get_untracked() {
            DragMode::None => {}
            DragMode::Pan { start_x, start_y, orig_px, orig_py } => {
                app.pan_x.set(orig_px + (ev.client_x() as f64 - start_x));
                app.pan_y.set(orig_py + (ev.client_y() as f64 - start_y));
                app.bump_render();
            }
            DragMode::Move { start_pt, orig_bounds } => {
                let dx = pt.x - start_pt.x;
                let dy = pt.y - start_pt.y;
                if dx.abs().0 < 2000 && dy.abs().0 < 2000 { return; }
                let p_idx = app.active_page.get_untracked();
                let ids: Vec<ObjectId> = orig_bounds.iter().map(|(id, _)| *id).collect();
                let snap = app.doc.with_untracked(|d| {
                    let first_r = orig_bounds.first().map(|(_, r)| Rect::new(r.x + dx, r.y + dy, r.width, r.height)).unwrap_or_default();
                    snap_rect(d, &d.pages[p_idx], first_r, &ids, Emu::from_inches(0.08))
                });
                app.smart_guides.set(snap.guides);
                app.commit("Move Object", ActionTag::TransformObject, Some("drag-move"), |d| {
                    for (id, orig) in &orig_bounds {
                        if let Some((_, o)) = d.find_object_mut(*id) {
                            o.bounds.x = orig.x + dx + snap.dx;
                            o.bounds.y = orig.y + dy + snap.dy;
                        }
                    }
                });
            }
            DragMode::Resize { id, handle, start_pt, orig } => {
                let dx = pt.x - start_pt.x;
                let dy = pt.y - start_pt.y;
                let resized = resize_rect(orig, handle, dx, dy, ev.shift_key());
                app.commit("Resize Object", ActionTag::TransformObject, Some("drag-resize"), |d| {
                    if let Some((_, o)) = d.find_object_mut(id) {
                        o.bounds = resized;
                    }
                });
            }
            DragMode::Rotate { id, center, start_angle, orig_deg } => {
                let cur_angle = ((pt.y - center.y).0 as f64).atan2((pt.x - center.x).0 as f64);
                let mut deg = orig_deg + (cur_angle - start_angle).to_degrees();
                if ev.shift_key() {
                    deg = (deg / 15.0).round() * 15.0;
                }
                app.commit("Rotate Object", ActionTag::TransformObject, Some("drag-rot"), |d| {
                    if let Some((_, o)) = d.find_object_mut(id) {
                        o.rotation_deg = deg;
                    }
                });
            }
            DragMode::Marquee { start_pt } => {
                let r = Rect::new(start_pt.x, start_pt.y, pt.x - start_pt.x, pt.y - start_pt.y);
                app.marquee_rect.set(Some(r));
                app.bump_render();
            }
        }
    };

    let on_mouseup = move |_ev: web_sys::MouseEvent| {
        if let DragMode::Marquee { .. } = drag_mode.get_untracked() {
            if let Some(mr) = app.marquee_rect.get_untracked() {
                let p_idx = app.active_page.get_untracked();
                let found = app.doc.with_untracked(|d| {
                    d.pages.get(p_idx).map(|p| hit_test_marquee(p, mr)).unwrap_or_default()
                });
                app.select_objects(found);
            }
            app.marquee_rect.set(None);
        }
        app.smart_guides.set(Vec::new());
        drag_mode.set(DragMode::None);
        app.bump_render();
    };

    let on_dblclick = move |ev: web_sys::MouseEvent| {
        let Some((pt, _)) = client_to_page_pt(&ev) else { return; };
        let p_idx = app.active_page.get_untracked();
        let hit = app.doc.with_untracked(|d| d.pages.get(p_idx).and_then(|p| hit_test_point(p, pt)));
        if let Some(id) = hit {
            let obj = app.doc.with_untracked(|d| d.find_object(id).map(|(_, o)| o.clone()));
            if let Some(obj) = obj {
                app.select_objects(vec![id]);
                match obj.kind {
                    ObjectKind::TextBox(_) => {
                        app.editing_text_id.set(Some(id));
                        app.active_tab.set(RibbonTab::CtxTextBox);
                    }
                    ObjectKind::Table(_) => {
                        app.active_tab.set(RibbonTab::CtxTable);
                        app.task_pane.set(TaskPane::FormatObject);
                    }
                    ObjectKind::Picture(_) => {
                        app.active_tab.set(RibbonTab::CtxPicture);
                        app.task_pane.set(TaskPane::FormatObject);
                    }
                    _ => {
                        app.active_tab.set(RibbonTab::CtxDrawing);
                        app.task_pane.set(TaskPane::FormatObject);
                    }
                }
            }
        }
    };

    let on_wheel = move |ev: web_sys::WheelEvent| {
        if ev.ctrl_key() {
            ev.prevent_default();
            let factor = if ev.delta_y() < 0.0 { 1.1 } else { 0.9 };
            app.doc.update(|d| d.view.zoom = (d.view.zoom * factor).clamp(0.15, 4.0));
            app.bump_render();
        }
    };

    // Inline text editor binding
    let editing_text_val = move || {
        let Some(oid) = app.editing_text_id.get() else { return String::new(); };
        app.doc.with(|d| {
            d.find_object(oid).and_then(|(_, o)| match &o.kind {
                ObjectKind::TextBox(tb) => d.get_story(tb.story_id).map(|s| s.plain_text()),
                _ => None,
            }).unwrap_or_default()
        })
    };

    view! {
        <div class="viewport-col">
            <Show when=move || app.doc.with(|d| d.view.show_rulers)>
                <div class="ruler-top-row">
                    <div class="ruler-corner" title="Current Unit">{move || app.doc.with(|d| d.view.unit.suffix())}</div>
                    <div class="ruler-h" title="Click horizontal ruler to add a vertical Ruler Guide"
                        on:click=move |_| {
                            let cx = app.cursor_emu.get_untracked().0;
                            app.commit("Add Vertical Ruler Guide", ActionTag::ChangePageSetup, None, |d| {
                                d.guides.v_ruler_guides.push(cx);
                            });
                            app.notify("Added green vertical Ruler Guide");
                        }>
                        {move || {
                            let unit = app.doc.with(|d| d.view.unit);
                            let (cx, _) = app.cursor_emu.get();
                            format!("  Horizontal Ruler ({}) — Cursor X: {}   (Click ruler to drop a vertical guide)", unit.label(), unit.format(cx))
                        }}
                    </div>
                </div>
            </Show>

            <div class="viewport-main-row">
                <Show when=move || app.doc.with(|d| d.view.show_rulers)>
                    <div class="ruler-v" title="Click vertical ruler to add a horizontal Ruler Guide"
                        on:click=move |_| {
                            let cy = app.cursor_emu.get_untracked().1;
                            app.commit("Add Horizontal Ruler Guide", ActionTag::ChangePageSetup, None, |d| {
                                d.guides.h_ruler_guides.push(cy);
                            });
                            app.notify("Added green horizontal Ruler Guide");
                        } />
                </Show>

                <div id="canvas-viewport" class="canvas-host" class:spotlight-pulse=move || spot("canvas-viewport")>
                    <canvas
                        node_ref=canvas_ref
                        class="pub-canvas"
                        on:mousedown=on_mousedown
                        on:mousemove=on_mousemove
                        on:mouseup=on_mouseup
                        on:dblclick=on_dblclick
                        on:wheel=on_wheel
                    />

                    // Live Inline Rich Text Story Editor when editing a Text Box
                    <Show when=move || app.editing_text_id.get().is_some()>
                        <div class="inline-text-editor">
                            <div style="display:flex; justify-content:space-between; align-items:center; margin-bottom:5px;">
                                <strong style="color:#077568;">"✏️ Editing Text Box Story (Press Esc or Done when finished)"</strong>
                                <button class="btn-primary" style="padding:3px 10px;" on:click=move |_| app.editing_text_id.set(None)>"Done"</button>
                            </div>
                            <textarea
                                prop:value=editing_text_val
                                on:input=move |ev| {
                                    let val = event_target_value(&ev);
                                    if let Some(oid) = app.editing_text_id.get_untracked() {
                                        app.commit("Edit Text", ActionTag::EditText, Some("inline-typing"), |d| {
                                            let sid = d.find_object(oid).and_then(|(_, o)| match &o.kind {
                                                ObjectKind::TextBox(tb) => Some(tb.story_id),
                                                _ => None,
                                            });
                                            if let Some(sid) = sid {
                                                if let Some(st) = d.get_story_mut(sid) {
                                                    st.set_plain_text(&val);
                                                }
                                            }
                                        });
                                    }
                                }
                            />
                        </div>
                    </Show>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn StatusBar() -> impl IntoView {
    let app = expect_context::<AppState>();

    let has_any_overflow = move || {
        let _r = app.render_rev.get();
        app.doc.with(|d| {
            let obs: Vec<(usize, Vec<mypub_text::TextWrapObstacle>)> = d.pages.iter().enumerate()
                .map(|(pi, p)| (pi, collect_page_obstacles(p)))
                .collect();
            d.stories.values().any(|st| layout_story(d, st.id, &obs).has_overflow)
        })
    };

    view! {
        <footer class="status-bar">
            <div class="status-group">
                <span>{move || format!("Page {} of {}", app.active_page.get() + 1, app.doc.with(|d| d.pages.len()))}</span>
                <span>{move || {
                    let u = app.doc.with(|d| d.view.unit);
                    let (x, y) = app.cursor_emu.get();
                    format!("Cursor: {}, {}", u.format(x), u.format(y))
                }}</span>
                <span>{move || {
                    let u = app.doc.with(|d| d.view.unit);
                    if let Some(o) = app.primary_selected_object() {
                        format!("Selected: {} ({} × {})", o.name, u.format(o.bounds.width), u.format(o.bounds.height))
                    } else {
                        "No selection".into()
                    }
                }}</span>
                <Show when=has_any_overflow>
                    <span class="status-badge-warn" on:click=move |_| app.run_design_check()>"⚠ Text in Overflow"</span>
                </Show>
            </div>

            <div class="status-group">
                <button class="status-btn" class:active=move || !app.doc.with(|d| d.view.two_page_spread)
                    on:click=move |_| { app.doc.update(|d| d.view.two_page_spread = false); app.bump_render(); }>"▯ Single"</button>
                <button class="status-btn" class:active=move || app.doc.with(|d| d.view.two_page_spread)
                    on:click=move |_| { app.doc.update(|d| d.view.two_page_spread = true); app.bump_render(); }>"📖 Spread"</button>
                <button class="status-btn" on:click=move |_| { app.doc.update(|d| d.view.zoom = (d.view.zoom - 0.1).max(0.15)); app.bump_render(); }>"−"</button>
                <input type="range" min="15" max="300" style="width:90px;"
                    prop:value=move || (app.doc.with(|d| d.view.zoom) * 100.0).round() as i32
                    on:input=move |ev| {
                        if let Ok(pct) = event_target_value(&ev).parse::<f64>() {
                            app.doc.update(|d| d.view.zoom = (pct / 100.0).clamp(0.15, 4.0));
                            app.bump_render();
                        }
                    } />
                <button class="status-btn" on:click=move |_| { app.doc.update(|d| d.view.zoom = (d.view.zoom + 0.1).min(4.0)); app.bump_render(); }>"+"</button>
                <span>{move || format!("{}%", (app.doc.with(|d| d.view.zoom) * 100.0).round() as i32)}</span>
                <button class="status-btn" title="Fit Whole Page (Ctrl+Shift+L)" on:click=move |_| app.fit_whole_page()>"⤢ Fit"</button>
            </div>
        </footer>
    }
}
