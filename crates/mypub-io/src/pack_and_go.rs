use mypub_model::Publication;
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};
use crate::{export_pdf, save_mypub};

/// Builds a commercial printer **Pack and Go** ZIP bundle containing:
/// - Print-ready PDF (with CMYK/Bleed/Crop Marks)
/// - Native `.mypub` archive
/// - High-res embedded media assets
/// - Human-readable `Prepress_Report.txt`
pub fn export_pack_and_go(doc: &Publication) -> Result<Vec<u8>, String> {
    let pdf_bytes = export_pdf(doc)?;
    let mypub_bytes = save_mypub(doc)?;

    let safe_title: String = doc
        .title
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let base = if safe_title.is_empty() { "Publication" } else { safe_title.as_str() };

    let mut report = String::new();
    report.push_str("=== MyPublisher Pack and Go — Commercial Prepress Report ===\n\n");
    report.push_str(&format!("Publication: {}\n", doc.title));
    report.push_str(&format!("Page Count:  {}\n", doc.pages.len()));
    report.push_str(&format!(
        "Trim Size:   {:.3} in × {:.3} in ({:.1} × {:.1} mm)\n",
        doc.page_setup.width.to_inches(),
        doc.page_setup.height.to_inches(),
        doc.page_setup.width.to_mm(),
        doc.page_setup.height.to_mm()
    ));
    report.push_str(&format!("Bleed:       {:.3} in\n", doc.page_setup.bleed.to_inches()));
    report.push_str(&format!("Color Mode:  {:?}\n", doc.print_settings.color_mode));
    report.push_str(&format!("Imposition:  {}\n", doc.print_settings.imposition.label()));
    report.push_str(&format!("Color Scheme: {}\n", doc.color_scheme.name));
    report.push_str(&format!("Font Scheme:  {} (Heading: {} | Body: {})\n", doc.font_scheme.name, doc.font_scheme.heading_font, doc.font_scheme.body_font));
    report.push_str(&format!("Linked Media Assets: {}\n", doc.assets.len()));
    for asset in doc.assets.values() {
        report.push_str(&format!(
            "  - {} ({}×{} px, {}, {} bytes)\n",
            asset.name,
            asset.width,
            asset.height,
            asset.mime,
            asset.bytes.len()
        ));
    }

    let mut cursor = Cursor::new(Vec::new());
    {
        let mut zip = ZipWriter::new(&mut cursor);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

        zip.start_file(format!("{base}_PrintReady.pdf"), opts).map_err(|e| e.to_string())?;
        zip.write_all(&pdf_bytes).map_err(|e| e.to_string())?;

        zip.start_file(format!("{base}.mypub"), opts).map_err(|e| e.to_string())?;
        zip.write_all(&mypub_bytes).map_err(|e| e.to_string())?;

        zip.start_file("Prepress_Report.txt", opts).map_err(|e| e.to_string())?;
        zip.write_all(report.as_bytes()).map_err(|e| e.to_string())?;

        for asset in doc.assets.values() {
            zip.start_file(format!("media/{}", asset.name), opts).map_err(|e| e.to_string())?;
            zip.write_all(&asset.bytes).map_err(|e| e.to_string())?;
        }

        zip.finish().map_err(|e| e.to_string())?;
    }
    Ok(cursor.into_inner())
}
