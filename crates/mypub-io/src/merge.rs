use mypub_model::{Emu, MailMergeData, MailMergeRecord, ObjectKind, Publication, Rect};
use std::collections::BTreeMap;

/// Imports a Mail Merge / Catalog Merge recipient list from CSV or TSV text.
pub fn import_merge_csv(source_name: &str, text: &str, delimiter: u8) -> Result<MailMergeData, String> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .flexible(true)
        .from_reader(text.as_bytes());
    let headers: Vec<String> = reader
        .headers()
        .map_err(|e| format!("CSV header error: {e}"))?
        .iter()
        .map(|s| s.trim().to_string())
        .collect();
    if headers.is_empty() {
        return Err("CSV file has no columns".into());
    }
    let mut records = Vec::new();
    for res in reader.records() {
        let row = res.map_err(|e| format!("CSV row error: {e}"))?;
        let mut fields = BTreeMap::new();
        for (i, col) in headers.iter().enumerate() {
            fields.insert(col.clone(), row.get(i).unwrap_or("").trim().to_string());
        }
        records.push(MailMergeRecord { included: true, fields });
    }
    Ok(MailMergeData {
        source_name: source_name.into(),
        columns: headers,
        records,
        preview_enabled: true,
        preview_index: 0,
    })
}

/// Imports a Mail Merge recipient list from a JSON array of objects.
pub fn import_merge_json(source_name: &str, text: &str) -> Result<MailMergeData, String> {
    let rows: Vec<BTreeMap<String, serde_json::Value>> =
        serde_json::from_str(text).map_err(|e| format!("JSON parse error: {e}"))?;
    let mut columns: Vec<String> = Vec::new();
    let mut records = Vec::new();
    for row in rows {
        let mut fields = BTreeMap::new();
        for (k, v) in row {
            if !columns.contains(&k) {
                columns.push(k.clone());
            }
            let s = match v {
                serde_json::Value::String(s) => s,
                other => other.to_string(),
            };
            fields.insert(k, s);
        }
        records.push(MailMergeRecord { included: true, fields });
    }
    Ok(MailMergeData {
        source_name: source_name.into(),
        columns,
        records,
        preview_enabled: true,
        preview_index: 0,
    })
}

/// Executes a full **Mail Merge** into a new standalone `Publication` (one copy of all pages per included recipient).
pub fn execute_mail_merge(doc: &Publication) -> Publication {
    let included: Vec<&MailMergeRecord> = doc.mail_merge.records.iter().filter(|r| r.included).collect();
    if included.is_empty() {
        return doc.clone();
    }
    let mut out = doc.clone();
    out.title = format!("{} (Merged)", doc.title);
    out.pages.clear();
    out.stories.clear();
    out.mail_merge.preview_enabled = false;

    for (rec_idx, record) in included.iter().enumerate() {
        for (p_idx, src_page) in doc.pages.iter().enumerate() {
            let new_pid = out.alloc_page_id();
            let mut page = src_page.clone();
            page.id = new_pid;
            page.name = format!("Rec {} — P{}", rec_idx + 1, p_idx + 1);
            for obj in &mut page.objects {
                obj.id = out.alloc_object_id();
                if let ObjectKind::TextBox(ref mut tb) = obj.kind {
                    if let Some(src_story) = doc.get_story(tb.story_id) {
                        let new_sid = out.alloc_story_id();
                        let mut st = src_story.clone();
                        st.id = new_sid;
                        st.linked_frames = vec![obj.id];
                        for para in &mut st.paragraphs {
                            for run in &mut para.runs {
                                run.text = MailMergeData::resolve_text(&run.text, record);
                            }
                        }
                        out.stories.insert(new_sid.0, st);
                        tb.story_id = new_sid;
                    }
                } else if let ObjectKind::Table(ref mut tbl) = obj.kind {
                    for row in &mut tbl.cells {
                        for cell in row {
                            cell.text = MailMergeData::resolve_text(&cell.text, record);
                        }
                    }
                }
            }
            out.pages.push(page);
        }
    }
    out
}

/// Executes a **Catalog Merge**, tiling objects inside `page.catalog_area` across a `cols × rows`
/// grid per page for every included recipient record!
pub fn execute_catalog_merge(doc: &Publication) -> Publication {
    let included: Vec<&MailMergeRecord> = doc.mail_merge.records.iter().filter(|r| r.included).collect();
    let Some(first_page) = doc.pages.first() else { return doc.clone(); };
    let Some(area) = first_page.catalog_area else {
        return execute_mail_merge(doc);
    };
    if included.is_empty() {
        return doc.clone();
    }

    let cols = first_page.catalog_cols.max(1) as usize;
    let rows = first_page.catalog_rows.max(1) as usize;
    let per_page = cols * rows;
    let gap = Emu::from_inches(0.18);

    // Partition template objects into header/static vs repeating catalog-area objects
    let (template_objs, static_objs): (Vec<_>, Vec<_>) = first_page
        .objects
        .iter()
        .cloned()
        .partition(|o| o.bounds.intersects(&area));

    let mut out = doc.clone();
    out.title = format!("{} (Catalog Merged)", doc.title);
    out.pages.clear();
    out.stories.clear();
    out.mail_merge.preview_enabled = false;

    for (chunk_idx, chunk) in included.chunks(per_page).enumerate() {
        let pid = out.alloc_page_id();
        let mut page = mypub_model::Page::new(pid, format!("Catalog Page {}", chunk_idx + 1), first_page.master_id);
        page.background = first_page.background.clone();

        // Clone static header objects
        for mut so in static_objs.clone() {
            so.id = out.alloc_object_id();
            if let ObjectKind::TextBox(ref mut tb) = so.kind {
                if let Some(src_story) = doc.get_story(tb.story_id) {
                    let nsid = out.alloc_story_id();
                    let mut st = src_story.clone();
                    st.id = nsid;
                    st.linked_frames = vec![so.id];
                    out.stories.insert(nsid.0, st);
                    tb.story_id = nsid;
                }
            }
            page.objects.push(so);
        }

        // Tile each record in the grid
        for (slot, record) in chunk.iter().enumerate() {
            let r = slot / cols;
            let c = slot % cols;
            let dx = Emu((c as i64) * (area.width.0 + gap.0));
            let dy = Emu((r as i64) * (area.height.0 + gap.0));
            for mut to in template_objs.clone() {
                to.id = out.alloc_object_id();
                to.bounds = Rect::new(to.bounds.x + dx, to.bounds.y + dy, to.bounds.width, to.bounds.height);
                if let ObjectKind::TextBox(ref mut tb) = to.kind {
                    if let Some(src_story) = doc.get_story(tb.story_id) {
                        let nsid = out.alloc_story_id();
                        let mut st = src_story.clone();
                        st.id = nsid;
                        st.linked_frames = vec![to.id];
                        for para in &mut st.paragraphs {
                            for run in &mut para.runs {
                                run.text = MailMergeData::resolve_text(&run.text, record);
                            }
                        }
                        out.stories.insert(nsid.0, st);
                        tb.story_id = nsid;
                    }
                }
                page.objects.push(to);
            }
        }
        out.pages.push(page);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_import_and_mail_merge_generate_pages() {
        let csv_text = "FirstName,LastName,Offer\nAlice,Smith,15% Off\nBob,Jones,Free Mug\n";
        let data = import_merge_csv("test.csv", csv_text, b',').unwrap();
        assert_eq!(data.records.len(), 2);

        let mut doc = Publication::default();
        doc.mail_merge = data;
        doc.add_text_box(0, Rect::from_inches(1.0, 1.0, 4.0, 1.0), "Hello «FirstName» — «Offer»");
        let merged = execute_mail_merge(&doc);
        assert_eq!(merged.pages.len(), 2);
        let texts: Vec<String> = merged.stories.values().map(|s| s.plain_text()).collect();
        assert!(texts.iter().any(|t| t.contains("Hello Alice — 15% Off")));
        assert!(texts.iter().any(|t| t.contains("Hello Bob — Free Mug")));
    }
}
