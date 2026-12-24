use mypub_model::Publication;
use serde::{Deserialize, Serialize};
use std::io::{Cursor, Read, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchiveManifest {
    pub format: String,
    pub version: u32,
    pub title: String,
    pub page_count: usize,
    pub generator: String,
}

/// Serializes a `Publication` into a portable `.mypub` ZIP archive (manifest + document JSON + media + thumbnail).
pub fn save_mypub(doc: &Publication) -> Result<Vec<u8>, String> {
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut zip = ZipWriter::new(&mut cursor);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

        let manifest = ArchiveManifest {
            format: "mypub".into(),
            version: doc.schema_version,
            title: doc.title.clone(),
            page_count: doc.pages.len(),
            generator: "MyPublisher Pure-Rust PWA 0.1".into(),
        };
        zip.start_file("manifest.json", opts).map_err(|e| e.to_string())?;
        let manifest_json = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
        zip.write_all(&manifest_json).map_err(|e| e.to_string())?;

        // Strip raw asset bytes out of document.json and store them cleanly under media/<id>
        let mut stripped = doc.clone();
        for asset in stripped.assets.values_mut() {
            asset.bytes.clear();
        }
        zip.start_file("document.json", opts).map_err(|e| e.to_string())?;
        let doc_json = serde_json::to_vec_pretty(&stripped).map_err(|e| e.to_string())?;
        zip.write_all(&doc_json).map_err(|e| e.to_string())?;

        for (&id, asset) in &doc.assets {
            let path = format!("media/{id}.bin");
            zip.start_file(path, opts).map_err(|e| e.to_string())?;
            zip.write_all(&asset.bytes).map_err(|e| e.to_string())?;
        }

        // Embed a crisp PNG thumbnail of Page 1
        if let Ok(thumb_png) = mypub_render::export_page_png(doc, 0, 36.0) {
            let _ = zip.start_file("thumbnail.png", opts);
            let _ = zip.write_all(&thumb_png);
        }

        zip.finish().map_err(|e| e.to_string())?;
    }
    Ok(cursor.into_inner())
}

/// Loads a `Publication` from a `.mypub` ZIP archive (or raw JSON fallback).
pub fn load_mypub(bytes: &[u8]) -> Result<Publication, String> {
    if bytes.starts_with(b"{") {
        return serde_json::from_slice(bytes).map_err(|e| format!("JSON parse error: {e}"));
    }
    let cursor = Cursor::new(bytes);
    let mut archive = ZipArchive::new(cursor).map_err(|e| format!("Invalid .mypub archive: {e}"))?;

    let mut doc_bytes = Vec::new();
    {
        let mut f = archive
            .by_name("document.json")
            .map_err(|_| "Missing document.json inside .mypub archive".to_string())?;
        f.read_to_end(&mut doc_bytes).map_err(|e| e.to_string())?;
    }
    let mut doc: Publication =
        serde_json::from_slice(&doc_bytes).map_err(|e| format!("Corrupt document.json: {e}"))?;

    // Restore media assets
    let ids: Vec<u64> = doc.assets.keys().copied().collect();
    for id in ids {
        let path = format!("media/{id}.bin");
        if let Ok(mut mf) = archive.by_name(&path) {
            let mut buf = Vec::new();
            if mf.read_to_end(&mut buf).is_ok() {
                if let Some(asset) = doc.assets.get_mut(&id) {
                    asset.bytes = buf;
                }
            }
        }
    }

    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mypub_model::{PageSetup, Rect};

    #[test]
    fn mypub_archive_round_trips_document_and_media() {
        let mut doc = Publication::new_blank("RoundTrip", PageSetup::letter());
        doc.add_text_box(0, Rect::from_inches(1.0, 1.0, 3.0, 1.5), "Archive fidelity test");
        let aid = doc.add_asset("logo.png", "image/png", vec![1, 2, 3, 4, 5], 10, 10);
        let bytes = save_mypub(&doc).expect("save_mypub");
        let loaded = load_mypub(&bytes).expect("load_mypub");
        assert_eq!(loaded.title, "RoundTrip");
        assert_eq!(loaded.pages[0].objects.len(), 1);
        assert_eq!(loaded.get_asset(aid).unwrap().bytes, vec![1, 2, 3, 4, 5]);
    }
}
