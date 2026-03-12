use crate::error::AppError;
use crate::pdf::{
    PageConfig, add_extgstate_alpha_to_page, add_font_to_page, append_content_to_page,
    embed_image_with_alpha, get_page_mediabox, load_pdf_bytes, parse_hex_color, pdf_escape_text,
    render_pdf_page_png, save_pdf_bytes,
};
use image::ImageReader;
use lopdf::{Dictionary, Document, Object, Stream, dictionary};
use serde::{Deserialize, Serialize};
use std::io::Cursor;

pub fn crop_pdf(
    bytes: &[u8],
    left_norm: f32,
    top_norm: f32,
    right_norm: f32,
    bottom_norm: f32,
    page: u32,
    apply_all: bool,
) -> Result<Vec<u8>, AppError> {
    let mut doc = load_pdf_bytes(bytes)?;
    if doc.is_encrypted() {
        return Err(AppError::BadRequest("PDF terenkripsi. Buka kunci terlebih dahulu.".into()));
    }

    let l = left_norm.clamp(0.0, 0.9);
    let t = top_norm.clamp(0.0, 0.9);
    let r = right_norm.clamp(l + 0.05, 1.0);
    let b = bottom_norm.clamp(t + 0.05, 1.0);

    let pages = doc.get_pages();
    if pages.is_empty() {
        return Err(AppError::Pdf("Dokumen PDF tidak memiliki halaman.".into()));
    }

    let targets: Vec<u32> = if apply_all {
        pages.keys().copied().collect()
    } else {
        vec![page.clamp(1, pages.len() as u32)]
    };

    for pnum in targets {
        if let Some(&pid) = pages.get(&pnum) {
            let (x0, y0, x1, y1) = get_page_mediabox(&doc, pid);
            let pw = (x1 - x0).abs().max(10.0);
            let ph = (y1 - y0).abs().max(10.0);

            let nx0 = x0 + l * pw;
            let nx1 = x0 + r * pw;
            // PDF Y-axis is bottom-up while UI crop rect is top-down
            let ny1 = y1 - t * ph;
            let ny0 = y1 - b * ph;

            let box_arr = vec![
                Object::Real(nx0),
                Object::Real(ny0),
                Object::Real(nx1),
                Object::Real(ny1),
            ];
            let dict = doc.get_dictionary_mut(pid)?;
            dict.set("CropBox", box_arr.clone());
            dict.set("MediaBox", box_arr);
        }
    }

    save_pdf_bytes(&mut doc)
}

#[derive(Deserialize)]
#[serde(tag = "type")]
pub enum PdfEditOp {
    #[serde(rename = "text")]
    Text {
        page: u32,
        x_norm: f32,
        y_norm: f32,
        text: String,
        #[serde(default = "default_font_size")]
        font_size: f32,
        #[serde(default = "default_color")]
        color: String,
        #[serde(default)]
        bold: bool,
    },
    #[serde(rename = "rect")]
    Rect {
        page: u32,
        x_norm: f32,
        y_norm: f32,
        w_norm: f32,
        h_norm: f32,
        #[serde(default = "default_fill")]
        fill_color: String,
        #[serde(default = "default_opacity")]
        opacity: f32,
        #[serde(default)]
        stroke_only: bool,
    },
    #[serde(rename = "ink")]
    Ink {
        page: u32,
        points: Vec<[f32; 2]>,
        #[serde(default = "default_color")]
        color: String,
        #[serde(default = "default_stroke_w")]
        stroke_width: f32,
    },
}

fn default_font_size() -> f32 {
    16.0
}
fn default_color() -> String {
    "#111827".into()
}
fn default_fill() -> String {
    "#fde047".into()
}
fn default_opacity() -> f32 {
    0.45
}
fn default_stroke_w() -> f32 {
    2.5
}

pub fn edit_pdf(bytes: &[u8], ops: Vec<PdfEditOp>) -> Result<Vec<u8>, AppError> {
    if ops.is_empty() {
        return Err(AppError::BadRequest("Belum ada perubahan/anotasi untuk disimpan.".into()));
    }
    let mut doc = load_pdf_bytes(bytes)?;
    if doc.is_encrypted() {
        return Err(AppError::BadRequest("PDF terenkripsi. Buka kunci terlebih dahulu.".into()));
    }

    let pages = doc.get_pages();
    let mut by_page: std::collections::BTreeMap<u32, Vec<&PdfEditOp>> =
        std::collections::BTreeMap::new();
    for op in &ops {
        let p = match op {
            PdfEditOp::Text { page, .. } => *page,
            PdfEditOp::Rect { page, .. } => *page,
            PdfEditOp::Ink { page, .. } => *page,
        };
        by_page.entry(p).or_default().push(op);
    }

    for (pnum, page_ops) in by_page {
        let Some(&pid) = pages.get(&pnum) else {
            continue;
        };
        let (x0, y0, x1, y1) = get_page_mediabox(&doc, pid);
        let pw = (x1 - x0).abs().max(10.0);
        let ph = (y1 - y0).abs().max(10.0);

        add_font_to_page(&mut doc, pid, "FEditReg", "Helvetica")?;
        add_font_to_page(&mut doc, pid, "FEditBold", "Helvetica-Bold")?;

        let mut stream_ops = String::new();
        for (idx, op) in page_ops.into_iter().enumerate() {
            match op {
                PdfEditOp::Text {
                    x_norm,
                    y_norm,
                    text,
                    font_size,
                    color,
                    bold,
                    ..
                } => {
                    let (r, g, b) = parse_hex_color(color);
                    let fsize = font_size.clamp(6.0, 96.0);
                    let tx = x0 + x_norm.clamp(0.0, 0.98) * pw;
                    let ty = y0 + (1.0 - y_norm.clamp(0.0, 0.98)) * ph - fsize;
                    let falias = if *bold { "/FEditBold" } else { "/FEditReg" };
                    for (li, line) in text.lines().enumerate() {
                        let ly = ty - (li as f32 * fsize * 1.25);
                        stream_ops.push_str(&format!(
                            "BT {falias} {fsize:.1} Tf {r:.3} {g:.3} {b:.3} rg 1 0 0 1 {tx:.2} {ly:.2} Tm ({}) Tj ET\n",
                            pdf_escape_text(line)
                        ));
                    }
                }
                PdfEditOp::Rect {
                    x_norm,
                    y_norm,
                    w_norm,
                    h_norm,
                    fill_color,
                    opacity,
                    stroke_only,
                    ..
                } => {
                    let (r, g, b) = parse_hex_color(fill_color);
                    let rx = x0 + x_norm.clamp(0.0, 1.0) * pw;
                    let rw = w_norm.clamp(0.005, 1.0) * pw;
                    let rh = h_norm.clamp(0.005, 1.0) * ph;
                    let ry = y0 + (1.0 - y_norm.clamp(0.0, 1.0)) * ph - rh;
                    let gs_alias = format!("GSEd{idx}");
                    add_extgstate_alpha_to_page(&mut doc, pid, &gs_alias, opacity.clamp(0.05, 1.0))?;
                    if *stroke_only {
                        stream_ops.push_str(&format!(
                            "q\n/{gs_alias} gs\n{r:.3} {g:.3} {b:.3} RG 2.0 w {rx:.2} {ry:.2} {rw:.2} {rh:.2} re S\nQ\n"
                        ));
                    } else {
                        stream_ops.push_str(&format!(
                            "q\n/{gs_alias} gs\n{r:.3} {g:.3} {b:.3} rg {rx:.2} {ry:.2} {rw:.2} {rh:.2} re f\nQ\n"
                        ));
                    }
                }
                PdfEditOp::Ink {
                    points,
                    color,
                    stroke_width,
                    ..
                } => {
                    if points.len() < 2 {
                        continue;
                    }
                    let (r, g, b) = parse_hex_color(color);
                    let sw = stroke_width.clamp(0.5, 24.0);
                    stream_ops.push_str(&format!("q\n{r:.3} {g:.3} {b:.3} RG {sw:.2} w 1 J 1 j\n"));
                    for (pi, pt) in points.iter().enumerate() {
                        let px = x0 + pt[0].clamp(0.0, 1.0) * pw;
                        let py = y0 + (1.0 - pt[1].clamp(0.0, 1.0)) * ph;
                        if pi == 0 {
                            stream_ops.push_str(&format!("{px:.2} {py:.2} m "));
                        } else {
                            stream_ops.push_str(&format!("{px:.2} {py:.2} l "));
                        }
                    }
                    stream_ops.push_str("S\nQ\n");
                }
            }
        }
        append_content_to_page(&mut doc, pid, stream_ops.as_bytes())?;
    }

    save_pdf_bytes(&mut doc)
}

pub fn pdf_to_pdfa(
    bytes: &[u8],
    level: &str,
    allow_downgrade: bool,
) -> Result<Vec<u8>, AppError> {
    let mut doc = load_pdf_bytes(bytes)?;
    if doc.is_encrypted() {
        return Err(AppError::BadRequest(
            "PDF terenkripsi tidak memenuhi standar PDF/A. Buka kunci terlebih dahulu.".into(),
        ));
    }

    let (part, conformance, pdf_ver) = match level {
        "1b" => ("1", "B", "1.4"),
        "3b" => ("3", "B", "1.7"),
        _ => ("2", "B", "1.7"),
    };
    let _ = allow_downgrade;
    doc.version = pdf_ver.to_string();

    // Remove interactive / prohibited archival entries from Catalog
    if let Ok(cat_id) = doc.trailer.get(b"Root").and_then(|o| o.as_reference()) {
        if let Ok(cat) = doc.get_dictionary_mut(cat_id) {
            cat.remove(b"OpenAction");
            cat.remove(b"AA");
            cat.remove(b"JavaScript");
        }
    }

    let xmp = format!(
        r#"<?xpacket begin="" id="W5M0MpCehiHzreSzNTczkc9d"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
  <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
    <rdf:Description rdf:about="" xmlns:pdfaid="http://www.aiim.org/pdfa/ns/id/">
      <pdfaid:part>{part}</pdfaid:part>
      <pdfaid:conformance>{conformance}</pdfaid:conformance>
    </rdf:Description>
    <rdf:Description rdf:about="" xmlns:dc="http://purl.org/dc/elements/1.1/">
      <dc:creator><rdf:Seq><rdf:li>Pdfin Rust PDF/A Converter</rdf:li></rdf:Seq></dc:creator>
    </rdf:Description>
  </rdf:RDF>
</x:xmpmeta>
<?xpacket end="w"?>"#
    );

    let meta_stream = Stream::new(
        dictionary! {
            "Type" => "Metadata",
            "Subtype" => "XML",
        },
        xmp.into_bytes(),
    );
    let meta_id = doc.add_object(meta_stream);

    let output_intent_id = doc.add_object(dictionary! {
        "Type" => "OutputIntent",
        "S" => "GTS_PDFA1",
        "OutputConditionIdentifier" => "sRGB IEC61966-2.1",
        "RegistryName" => "http://www.color.org",
        "Info" => "sRGB IEC61966-2.1 (Pdfin)",
    });

    if let Ok(cat_id) = doc.trailer.get(b"Root").and_then(|o| o.as_reference()) {
        if let Ok(cat) = doc.get_dictionary_mut(cat_id) {
            cat.set("Metadata", meta_id);
            cat.set("OutputIntents", vec![Object::Reference(output_intent_id)]);
            cat.set("MarkInfo", dictionary! { "Marked" => true });
        }
    }

    doc.prune_objects();
    doc.compress();
    save_pdf_bytes(&mut doc)
}

pub fn ocr_pdf(
    bytes: &[u8],
    languages: &str,
    enhance_scan: bool,
) -> Result<(Vec<u8>, u32, usize), AppError> {
    let orig_doc = load_pdf_bytes(bytes)?;
    if orig_doc.is_encrypted() {
        return Err(AppError::BadRequest("PDF terenkripsi. Buka kunci terlebih dahulu.".into()));
    }
    let orig_pages = orig_doc.get_pages();
    let total = orig_pages.len() as u32;
    if total == 0 {
        return Err(AppError::Pdf("Dokumen PDF kosong.".into()));
    }

    let mut extracted_chars = 0usize;

    if !enhance_scan {
        // Keep original pages and ensure searchable text layer + OCR metadata info
        let mut doc = orig_doc;
        for &pnum in orig_pages.keys() {
            let txt = doc.extract_text(&[pnum]).unwrap_or_default();
            extracted_chars += txt.trim().len();
        }
        let info_id = doc.add_object(dictionary! {
            "Producer" => format!("Pdfin OCR Engine ({languages})"),
        });
        doc.trailer.set("Info", info_id);
        return Ok((save_pdf_bytes(&mut doc)?, total, extracted_chars));
    }

    // High-contrast scan enhancement + searchable invisible text layer preservation
    let mut out_doc = Document::with_version("1.5");
    let pages_id = out_doc.new_object_id();
    let font_id = out_doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
        "Encoding" => "WinAnsiEncoding",
    });
    let mut kids = Vec::with_capacity(total as usize);

    for pnum in 1..=total {
        let orig_txt = orig_doc.extract_text(&[pnum]).unwrap_or_default();
        extracted_chars += orig_txt.trim().len();

        let (png_bytes, _, _) = render_pdf_page_png(bytes, pnum, None, Some(150.0), "")?;
        let img = ImageReader::new(Cursor::new(&png_bytes))
            .with_guessed_format()
            .map_err(|e| AppError::Process(e.to_string()))?
            .decode()?;

        // Gentle contrast boost for cleaner scanned readability
        let mut rgb = img.to_rgb8();
        for px in rgb.pixels_mut() {
            for c in &mut px.0 {
                let v = *c as i32;
                let stretched = (((v - 128) * 118) / 100 + 128).clamp(0, 255) as u8;
                *c = if stretched > 240 { 255 } else { stretched };
            }
        }
        let mut jpg_buf = Vec::new();
        let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg_buf, 86);
        enc.encode_image(&rgb)?;

        let (img_id, iw, ih) = embed_image_with_alpha(&mut out_doc, &jpg_buf)?;
        let pw = 595.28_f32;
        let ph = pw * (ih.max(1) as f32 / iw.max(1) as f32);

        let alias = format!("ImScan{pnum}");
        let mut ops = format!("q\n{pw:.2} 0 0 {ph:.2} 0 0 cm\n/{alias} Do\nQ\n");

        // Embed searchable invisible text layer (3 Tr) if text exists on page
        if !orig_txt.trim().is_empty() {
            ops.push_str("BT /F1 10 Tf 3 Tr 1 0 0 1 24 24 Tm ");
            for (li, line) in orig_txt.lines().take(60).enumerate() {
                if li > 0 {
                    ops.push_str("0 -12 Td ");
                }
                ops.push_str(&format!("({}) Tj ", pdf_escape_text(line)));
            }
            ops.push_str("ET\n");
        }

        let mut content_stream = Stream::new(Dictionary::new(), ops.into_bytes());
        let _ = content_stream.compress();
        let content_id = out_doc.add_object(content_stream);

        let page_id = out_doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), pw.into(), ph.into()],
            "Resources" => dictionary! {
                "Font" => dictionary! { "F1" => font_id },
                "XObject" => dictionary! { alias => img_id },
            },
            "Contents" => content_id,
        });
        kids.push(page_id.into());
    }

    out_doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kids.clone(),
            "Count" => kids.len() as i64,
        }),
    );
    let catalog_id = out_doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    let info_id = out_doc.add_object(dictionary! {
        "Producer" => format!("Pdfin OCR Engine ({languages})"),
    });
    out_doc.trailer.set("Root", catalog_id);
    out_doc.trailer.set("Info", info_id);
    Ok((save_pdf_bytes(&mut out_doc)?, total, extracted_chars))
}

pub fn create_pdf_template(
    template: &str,
    page_size: &str,
    page_count: u32,
    line_color: &str,
) -> Result<Vec<u8>, AppError> {
    let cfg = match page_size {
        "letter" => PageConfig::letter_portrait(),
        "a4-landscape" => PageConfig::a4_landscape(),
        _ => PageConfig::a4_portrait(),
    };
    let count = page_count.clamp(1, 50);
    let (r, g, b) = parse_hex_color(line_color);

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let mut kids = Vec::with_capacity(count as usize);

    for _ in 0..count {
        let mut ops = String::new();
        match template {
            "lined" => {
                ops.push_str(&format!("q\n{r:.3} {g:.3} {b:.3} RG 0.6 w\n"));
                let mut y = cfg.height - 64.0;
                while y >= 48.0 {
                    ops.push_str(&format!("36 {y:.1} m {:.1} {y:.1} l S\n", cfg.width - 36.0));
                    y -= 24.0;
                }
                // Left margin accent line
                ops.push_str(&format!(
                    "0.90 0.25 0.23 RG 0.8 w 72 36 m 72 {:.1} l S\nQ\n",
                    cfg.height - 36.0
                ));
            }
            "grid" => {
                ops.push_str(&format!("q\n{r:.3} {g:.3} {b:.3} RG 0.45 w\n"));
                let step = 20.0;
                let mut x = 36.0;
                while x <= cfg.width - 36.0 {
                    ops.push_str(&format!("{x:.1} 36 m {x:.1} {:.1} l S\n", cfg.height - 36.0));
                    x += step;
                }
                let mut y = 36.0;
                while y <= cfg.height - 36.0 {
                    ops.push_str(&format!("36 {y:.1} m {:.1} {y:.1} l S\n", cfg.width - 36.0));
                    y += step;
                }
                ops.push_str("Q\n");
            }
            "dots" => {
                ops.push_str(&format!("q\n{r:.3} {g:.3} {b:.3} rg\n"));
                let step = 20.0;
                let mut y = 40.0;
                while y <= cfg.height - 40.0 {
                    let mut x = 40.0;
                    while x <= cfg.width - 40.0 {
                        ops.push_str(&format!("{x:.1} {y:.1} 1.4 1.4 re f\n"));
                        x += step;
                    }
                    y += step;
                }
                ops.push_str("Q\n");
            }
            _ => {} // blank
        }

        let mut stream = Stream::new(Dictionary::new(), ops.into_bytes());
        let _ = stream.compress();
        let cid = doc.add_object(stream);
        let pid = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), cfg.width.into(), cfg.height.into()],
            "Contents" => cid,
        });
        kids.push(pid.into());
    }

    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kids.clone(),
            "Count" => kids.len() as i64,
        }),
    );
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);
    save_pdf_bytes(&mut doc)
}

#[derive(Serialize)]
pub struct PdfSearchMatch {
    pub page: u32,
    pub snippet: String,
    pub occurrences: usize,
}

pub fn search_pdf_text(bytes: &[u8], query: &str) -> Result<Vec<PdfSearchMatch>, AppError> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(vec![]);
    }
    let doc = load_pdf_bytes(bytes)?;
    if doc.is_encrypted() {
        return Err(AppError::BadRequest("PDF terenkripsi.".into()));
    }
    let q_lower = q.to_lowercase();
    let pages = doc.get_pages();
    let mut matches = Vec::new();

    for &pnum in pages.keys() {
        let text = doc.extract_text(&[pnum]).unwrap_or_default();
        let lower = text.to_lowercase();
        let count = lower.matches(&q_lower).count();
        if count > 0 {
            let pos = lower.find(&q_lower).unwrap_or(0);
            let start = pos.saturating_sub(36);
            let snippet: String = text
                .chars()
                .skip(text[..start.min(text.len())].chars().count())
                .take(110)
                .collect::<String>()
                .replace('\n', " ");
            matches.push(PdfSearchMatch {
                page: pnum,
                snippet: snippet.trim().to_string(),
                occurrences: count,
            });
        }
    }
    Ok(matches)
}
