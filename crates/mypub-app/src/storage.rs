use mypub_model::Publication;
use serde::{Deserialize, Serialize};
use wasm_bindgen::JsCast;
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};

const AUTOSAVE_KEY: &str = "mypublisher_autosave_v1";
const RECENTS_KEY: &str = "mypublisher_recents_v1";
const TUTORIAL_KEY: &str = "mypublisher_tutorial_progress_v1";
const DICT_KEY: &str = "mypublisher_custom_dict_v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentEntry {
    pub title: String,
    pub page_count: usize,
    pub doc_json: String,
}

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

pub fn save_autosave(doc: &Publication) {
    if let Some(st) = local_storage() {
        if let Ok(json) = serde_json::to_string(doc) {
            let _ = st.set_item(AUTOSAVE_KEY, &json);
        }
    }
}

pub fn load_autosave() -> Option<Publication> {
    let st = local_storage()?;
    let json = st.get_item(AUTOSAVE_KEY).ok().flatten()?;
    serde_json::from_str(&json).ok()
}

pub fn save_recent(doc: &Publication) {
    let Some(st) = local_storage() else { return; };
    let Ok(doc_json) = serde_json::to_string(doc) else { return; };
    let mut list = load_recents();
    list.retain(|e| e.title != doc.title);
    list.insert(0, RecentEntry {
        title: doc.title.clone(),
        page_count: doc.pages.len(),
        doc_json,
    });
    list.truncate(6);
    if let Ok(s) = serde_json::to_string(&list) {
        let _ = st.set_item(RECENTS_KEY, &s);
    }
}

pub fn load_recents() -> Vec<RecentEntry> {
    local_storage()
        .and_then(|st| st.get_item(RECENTS_KEY).ok().flatten())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_tutorial_progress(completed: &[String]) {
    if let Some(st) = local_storage() {
        if let Ok(s) = serde_json::to_string(completed) {
            let _ = st.set_item(TUTORIAL_KEY, &s);
        }
    }
}

pub fn load_tutorial_progress() -> Vec<String> {
    local_storage()
        .and_then(|st| st.get_item(TUTORIAL_KEY).ok().flatten())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_custom_dict(words: &[String]) {
    if let Some(st) = local_storage() {
        if let Ok(s) = serde_json::to_string(words) {
            let _ = st.set_item(DICT_KEY, &s);
        }
    }
}

pub fn load_custom_dict() -> Vec<String> {
    local_storage()
        .and_then(|st| st.get_item(DICT_KEY).ok().flatten())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Triggers a local file download in the browser (works offline across all browsers).
pub fn trigger_download(filename: &str, mime: &str, bytes: &[u8]) {
    let Some(win) = web_sys::window() else { return; };
    let Some(doc) = win.document() else { return; };

    let uint8 = js_sys::Uint8Array::from(bytes);
    let parts = js_sys::Array::new();
    parts.push(&uint8.buffer());

    let props = BlobPropertyBag::new();
    props.set_type(mime);
    let Ok(blob) = Blob::new_with_u8_array_sequence_and_options(&parts, &props) else { return; };
    let Ok(url) = Url::create_object_url_with_blob(&blob) else { return; };

    if let Ok(el) = doc.create_element("a") {
        if let Ok(a) = el.dyn_into::<HtmlAnchorElement>() {
            a.set_href(&url);
            a.set_download(filename);
            a.click();
        }
    }
    let _ = Url::revoke_object_url(&url);
}
