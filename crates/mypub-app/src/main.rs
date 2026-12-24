mod state;
mod storage;
mod backstage;
mod ribbon;
mod workspace;
mod panes;

use leptos::prelude::*;
use state::AppState;

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let app = AppState::new();
    provide_context(app);

    // Register global keyboard shortcuts matching Microsoft Publisher
    {
        use wasm_bindgen::closure::Closure;
        use wasm_bindgen::JsCast;
        if let Some(win) = web_sys::window() {
            let cb = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |ev: web_sys::KeyboardEvent| {
                // Skip when typing inside form inputs / textareas
                if let Some(target) = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) {
                    let tag = target.tag_name();
                    if tag == "INPUT" || tag == "TEXTAREA" || tag == "SELECT" {
                        if ev.key() == "Escape" {
                            app.editing_text_id.set(None);
                            let _ = target.blur();
                        }
                        return;
                    }
                }
                let ctrl = ev.ctrl_key() || ev.meta_key();
                let key = ev.key();
                if ctrl && key.eq_ignore_ascii_case("z") {
                    ev.prevent_default();
                    app.undo();
                } else if ctrl && key.eq_ignore_ascii_case("y") {
                    ev.prevent_default();
                    app.redo();
                } else if ctrl && key.eq_ignore_ascii_case("s") {
                    ev.prevent_default();
                    app.export_mypub_file();
                } else if ctrl && key.eq_ignore_ascii_case("p") {
                    ev.prevent_default();
                    app.backstage_section.set(state::BackstageSection::Print);
                    app.backstage_open.set(true);
                } else if ctrl && key.eq_ignore_ascii_case("n") {
                    ev.prevent_default();
                    app.backstage_section.set(state::BackstageSection::New);
                    app.backstage_open.set(true);
                } else if ctrl && key.eq_ignore_ascii_case("d") {
                    ev.prevent_default();
                    app.duplicate_selected();
                } else if ctrl && key.eq_ignore_ascii_case("g") {
                    ev.prevent_default();
                    if ev.shift_key() {
                        app.ungroup_selected();
                    } else {
                        app.group_selected();
                    }
                } else if ctrl && key.eq_ignore_ascii_case("f") {
                    ev.prevent_default();
                    app.task_pane.set(state::TaskPane::FindReplace);
                } else if ctrl && key.eq_ignore_ascii_case("a") {
                    ev.prevent_default();
                    app.select_all_on_page();
                } else if ctrl && ev.shift_key() && key.eq_ignore_ascii_case("l") {
                    ev.prevent_default();
                    app.fit_whole_page();
                } else if key == "F9" {
                    ev.prevent_default();
                    app.toggle_f9_zoom();
                } else if key == "F1" {
                    ev.prevent_default();
                    app.task_pane.set(state::TaskPane::Manual);
                } else if ev.alt_key() && key.eq_ignore_ascii_case("q") {
                    ev.prevent_default();
                    if let Some(el) = web_sys::window()
                        .and_then(|w| w.document())
                        .and_then(|d| d.get_element_by_id("tell-me-input"))
                        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
                    {
                        let _ = el.focus();
                    }
                } else if key == "Delete" || key == "Backspace" {
                    if !app.selected_ids.get_untracked().is_empty() {
                        ev.prevent_default();
                        app.delete_selected();
                    }
                } else if key == "Escape" {
                    app.linking_from_id.set(None);
                    app.editing_text_id.set(None);
                    app.backstage_open.set(false);
                } else if matches!(key.as_str(), "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown") {
                    if !app.selected_ids.get_untracked().is_empty() {
                        ev.prevent_default();
                        let step = if ev.shift_key() {
                            mypub_model::Emu::from_pt(1.0)
                        } else {
                            mypub_model::Emu::from_inches(0.05)
                        };
                        let (dx, dy) = match key.as_str() {
                            "ArrowLeft" => (-step, mypub_model::Emu::ZERO),
                            "ArrowRight" => (step, mypub_model::Emu::ZERO),
                            "ArrowUp" => (mypub_model::Emu::ZERO, -step),
                            "ArrowDown" => (mypub_model::Emu::ZERO, step),
                            _ => (mypub_model::Emu::ZERO, mypub_model::Emu::ZERO),
                        };
                        app.nudge_selected(dx, dy);
                    }
                }
            });
            let _ = win.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
            cb.forget();
        }
    }

    view! {
        <div class="app-shell">
            <ribbon::TitleBar />
            <ribbon::RibbonTabsBar />
            <ribbon::RibbonBody />
            <div class="workspace">
                <workspace::PageNavPane />
                <workspace::CanvasViewport />
                <panes::RightTaskPane />
            </div>
            <workspace::StatusBar />
            <Show when=move || app.backstage_open.get()>
                <backstage::BackstageView />
            </Show>
            <Show when=move || app.toast.get().is_some()>
                <div class="toast-banner">{move || app.toast.get().unwrap_or_default()}</div>
            </Show>
        </div>
    }
}
