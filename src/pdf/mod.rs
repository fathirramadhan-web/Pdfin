pub mod advanced;
pub mod annotate;
pub mod compress;
pub mod images;
pub mod imgtools;
pub mod inspect;
pub mod merge;
pub mod office;
pub mod organize;
pub mod security;
pub mod split;

use crate::error::AppError;
use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings};
use image::GenericImageView;
use lopdf::{Dictionary, Document, Object, ObjectId, Stream, dictionary};
use std::collections::BTreeSet;
use std::io::Cursor;
use std::sync::Arc;

pub fn load_pdf_bytes(bytes: &[u8]) -> Result<Document, AppError> {
    Document::load_mem(bytes).map_err(|e| AppError::Pdf(format!("File PDF tidak valid: {e}")))
}

pub fn save_pdf_bytes(doc: &mut Document) -> Result<Vec<u8>, AppError> {
    let mut out = Vec::new();
    doc.save_to(&mut out)?;
    Ok(out)
}

pub fn parse_page_spec(spec: &str, total_pages: u32) -> Result<Vec<u32>, AppError> {
    let trimmed = spec.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("all") {
        return Ok((1..=total_pages).collect());
    }
    let mut pages = BTreeSet::new();
    for part in trimmed.split(',') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        if let Some((a, b)) = p.split_once('-') {
            let start: u32 = a
                .trim()
                .parse()
                .map_err(|_| AppError::BadRequest(format!("Rentang halaman tidak valid: '{p}'")))?;
            let end: u32 = b
                .trim()
                .parse()
                .map_err(|_| AppError::BadRequest(format!("Rentang halaman tidak valid: '{p}'")))?;
            if start == 0 || end == 0 || start > end || end > total_pages {
                return Err(AppError::BadRequest(format!(
                    "Rentang halaman '{p}' di luar batas (1..={total_pages})"
                )));
            }
            for n in start..=end {
                pages.insert(n);
            }
        } else {
            let n: u32 = p
                .parse()
                .map_err(|_| AppError::BadRequest(format!("Nomor halaman tidak valid: '{p}'")))?;
            if n == 0 || n > total_pages {
                return Err(AppError::BadRequest(format!(
                    "Nomor halaman {n} di luar batas (1..={total_pages})"
                )));
            }
            pages.insert(n);
        }
    }
    if pages.is_empty() {
        return Err(AppError::BadRequest("Tidak ada halaman yang dipilih.".into()));
    }
    Ok(pages.into_iter().collect())
}

pub fn get_page_mediabox(doc: &Document, page_id: ObjectId) -> (f32, f32, f32, f32) {
    let mut cur = Some(page_id);
    while let Some(oid) = cur {
        if let Ok(dict) = doc.get_dictionary(oid) {
            if let Ok(Object::Array(arr)) = dict.get(b"MediaBox") {
                if arr.len() >= 4 {
                    let nums: Vec<f32> = arr.iter().take(4).map(obj_to_f32).collect();
                    return (nums[0], nums[1], nums[2], nums[3]);
                }
            }
            cur = dict.get(b"Parent").and_then(|o| o.as_reference()).ok();
        } else {
            break;
        }
    }
    (0.0, 0.0, 595.28, 841.89)
}

pub fn obj_to_f32(obj: &Object) -> f32 {
    match obj {
        Object::Real(v) => *v,
        Object::Integer(v) => *v as f32,
        _ => 0.0,
    }
}

pub fn ensure_page_resources_dict(doc: &mut Document, page_id: ObjectId) -> Result<(), AppError> {
    let res_ref = doc
        .get_dictionary(page_id)
        .ok()
        .and_then(|d| d.get(b"Resources").ok())
        .and_then(|o| o.as_reference().ok());

    if let Some(rid) = res_ref {
        let cloned = doc.get_object(rid)?.clone();
        doc.get_dictionary_mut(page_id)?.set("Resources", cloned);
    }

    let has_res = doc
        .get_dictionary(page_id)?
        .get(b"Resources")
        .is_ok_and(|o| matches!(o, Object::Dictionary(_)));
    if !has_res {
        // Check parent inherited resources
        let inherited = {
            let mut cur = doc
                .get_dictionary(page_id)
                .ok()
                .and_then(|d| d.get(b"Parent").ok())
                .and_then(|o| o.as_reference().ok());
            let mut found = None;
            while let Some(pid) = cur {
                if let Ok(pdict) = doc.get_dictionary(pid) {
                    if let Ok(res_obj) = pdict.get(b"Resources") {
                        found = Some(match res_obj {
                            Object::Reference(r) => doc.get_object(*r)?.clone(),
                            other => other.clone(),
                        });
                        break;
                    }
                    cur = pdict.get(b"Parent").and_then(|o| o.as_reference()).ok();
                } else {
                    break;
                }
            }
            found
        };
        doc.get_dictionary_mut(page_id)?
            .set("Resources", inherited.unwrap_or_else(|| Object::Dictionary(Dictionary::new())));
    }
    Ok(())
}

pub fn add_font_to_page(
    doc: &mut Document,
    page_id: ObjectId,
    font_alias: &str,
    base_font: &str,
) -> Result<(), AppError> {
    ensure_page_resources_dict(doc, page_id)?;
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => base_font,
        "Encoding" => "WinAnsiEncoding",
    });

    let page_dict = doc.get_dictionary_mut(page_id)?;
    let res_dict = page_dict.get_mut(b"Resources")?.as_dict_mut()?;
    if res_dict.get(b"Font").is_err() {
        res_dict.set("Font", Dictionary::new());
    }
    if let Ok(Object::Reference(fref)) = res_dict.get(b"Font").cloned() {
        let cloned = doc.get_object(fref)?.clone();
        doc.get_dictionary_mut(page_id)?
            .get_mut(b"Resources")?
            .as_dict_mut()?
            .set("Font", cloned);
    }
    let fonts = doc
        .get_dictionary_mut(page_id)?
        .get_mut(b"Resources")?
        .as_dict_mut()?
        .get_mut(b"Font")?
        .as_dict_mut()?;
    fonts.set(font_alias, font_id);
    Ok(())
}

pub fn add_extgstate_alpha_to_page(
    doc: &mut Document,
    page_id: ObjectId,
    gs_alias: &str,
    alpha: f32,
) -> Result<(), AppError> {
    ensure_page_resources_dict(doc, page_id)?;
    let gs_id = doc.add_object(dictionary! {
        "Type" => "ExtGState",
        "ca" => alpha.clamp(0.05, 1.0),
        "CA" => alpha.clamp(0.05, 1.0),
    });
    let page_dict = doc.get_dictionary_mut(page_id)?;
    let res_dict = page_dict.get_mut(b"Resources")?.as_dict_mut()?;
    if res_dict.get(b"ExtGState").is_err() {
        res_dict.set("ExtGState", Dictionary::new());
    }
    if let Ok(Object::Reference(gref)) = res_dict.get(b"ExtGState").cloned() {
        let cloned = doc.get_object(gref)?.clone();
        doc.get_dictionary_mut(page_id)?
            .get_mut(b"Resources")?
            .as_dict_mut()?
            .set("ExtGState", cloned);
    }
    doc.get_dictionary_mut(page_id)?
        .get_mut(b"Resources")?
        .as_dict_mut()?
        .get_mut(b"ExtGState")?
        .as_dict_mut()?
        .set(gs_alias, gs_id);
    Ok(())
}

pub fn add_xobject_to_page(
    doc: &mut Document,
    page_id: ObjectId,
    xobj_alias: &str,
    xobj_id: ObjectId,
) -> Result<(), AppError> {
    ensure_page_resources_dict(doc, page_id)?;
    let page_dict = doc.get_dictionary_mut(page_id)?;
    let res_dict = page_dict.get_mut(b"Resources")?.as_dict_mut()?;
    if res_dict.get(b"XObject").is_err() {
        res_dict.set("XObject", Dictionary::new());
    }
    if let Ok(Object::Reference(xref_id)) = res_dict.get(b"XObject").cloned() {
        let cloned = doc.get_object(xref_id)?.clone();
        doc.get_dictionary_mut(page_id)?
            .get_mut(b"Resources")?
            .as_dict_mut()?
            .set("XObject", cloned);
    }
    doc.get_dictionary_mut(page_id)?
        .get_mut(b"Resources")?
        .as_dict_mut()?
        .get_mut(b"XObject")?
        .as_dict_mut()?
        .set(xobj_alias, xobj_id);
    Ok(())
}

pub fn append_content_to_page(
    doc: &mut Document,
    page_id: ObjectId,
    overlay_ops: &[u8],
) -> Result<(), AppError> {
    let mut existing = doc.get_page_content(page_id);
    let mut combined = Vec::with_capacity(existing.len() + overlay_ops.len() + 16);
    combined.extend_from_slice(b"q\n");
    combined.append(&mut existing);
    combined.extend_from_slice(b"\nQ\n");
    combined.extend_from_slice(overlay_ops);

    let mut stream = Stream::new(Dictionary::new(), combined);
    let _ = stream.compress();
    let stream_id = doc.add_object(stream);
    doc.get_dictionary_mut(page_id)?.set("Contents", stream_id);
    Ok(())
}

pub fn prepend_content_to_page(
    doc: &mut Document,
    page_id: ObjectId,
    underlay_ops: &[u8],
) -> Result<(), AppError> {
    let mut existing = doc.get_page_content(page_id);
    let mut combined = Vec::with_capacity(existing.len() + underlay_ops.len() + 16);
    combined.extend_from_slice(b"q\n");
    combined.extend_from_slice(underlay_ops);
    combined.extend_from_slice(b"\nQ\nq\n");
    combined.append(&mut existing);
    combined.extend_from_slice(b"\nQ\n");

    let mut stream = Stream::new(Dictionary::new(), combined);
    let _ = stream.compress();
    let stream_id = doc.add_object(stream);
    doc.get_dictionary_mut(page_id)?.set("Contents", stream_id);
    Ok(())
}

pub fn embed_image_with_alpha(
    doc: &mut Document,
    img_bytes: &[u8],
) -> Result<(ObjectId, u32, u32), AppError> {
    let dyn_img = image::load_from_memory(img_bytes)?;
    let (w, h) = dyn_img.dimensions();

    if image::guess_format(img_bytes).ok() == Some(image::ImageFormat::Jpeg) {
        let stream = lopdf::xobject::image_from(img_bytes.to_vec())?;
        let id = doc.add_object(stream);
        return Ok((id, w, h));
    }

    let rgba = dyn_img.to_rgba8();
    let has_alpha = rgba.pixels().any(|p| p.0[3] < 255);
    let mut rgb_raw = Vec::with_capacity((w * h * 3) as usize);
    let mut alpha_raw = Vec::with_capacity((w * h) as usize);
    for px in rgba.pixels() {
        rgb_raw.push(px.0[0]);
        rgb_raw.push(px.0[1]);
        rgb_raw.push(px.0[2]);
        alpha_raw.push(px.0[3]);
    }

    let mut dict = dictionary! {
        "Type" => "XObject",
        "Subtype" => "Image",
        "Width" => w as i64,
        "Height" => h as i64,
        "ColorSpace" => "DeviceRGB",
        "BitsPerComponent" => 8,
    };

    if has_alpha {
        let mut smask_stream = Stream::new(
            dictionary! {
                "Type" => "XObject",
                "Subtype" => "Image",
                "Width" => w as i64,
                "Height" => h as i64,
                "ColorSpace" => "DeviceGray",
                "BitsPerComponent" => 8,
            },
            alpha_raw,
        );
        let _ = smask_stream.compress();
        let smask_id = doc.add_object(smask_stream);
        dict.set("SMask", smask_id);
    }

    let mut img_stream = Stream::new(dict, rgb_raw);
    let _ = img_stream.compress();
    let id = doc.add_object(img_stream);
    Ok((id, w, h))
}

pub fn render_pdf_page_png(
    pdf_bytes: &[u8],
    page_1based: u32,
    target_width: Option<u32>,
    dpi: Option<f32>,
    password: &str,
) -> Result<(Vec<u8>, u32, u32), AppError> {
    let pdf = Pdf::new_with_password(Arc::new(pdf_bytes.to_vec()), password)
        .map_err(|_| AppError::Pdf("Tidak dapat merender PDF (mungkin terenkripsi atau rusak).".into()))?;
    let pages = pdf.pages();
    let idx = page_1based.saturating_sub(1) as usize;
    let page = pages
        .get(idx)
        .ok_or_else(|| AppError::BadRequest(format!("Halaman {page_1based} tidak ditemukan.")))?;

    let (pw, _ph) = page.render_dimensions();
    let scale = if let Some(w) = target_width {
        (w as f32 / pw.max(1.0)).clamp(0.1, 4.0)
    } else if let Some(d) = dpi {
        (d / 72.0).clamp(0.5, 5.0)
    } else {
        1.5
    };

    let cache = RenderCache::new();
    let pixmap = hayro::render(
        page,
        &cache,
        &InterpreterSettings::default(),
        &RenderSettings::default(),
        &PixmapSettings {
            x_scale: scale,
            y_scale: scale,
            bg_color: WHITE,
        },
    );
    let w = pixmap.width() as u32;
    let h = pixmap.height() as u32;
    let png_bytes = pixmap
        .into_png()
        .map_err(|e| AppError::Process(format!("Gagal encode PNG: {e}")))?;
    Ok((png_bytes, w, h))
}

pub fn png_to_jpeg_bytes(png_bytes: &[u8], quality: u8) -> Result<Vec<u8>, AppError> {
    let img = image::load_from_memory(png_bytes)?.to_rgb8();
    let mut out = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality);
    encoder.encode_image(&img)?;
    Ok(out)
}

pub fn parse_hex_color(hex: &str) -> (f32, f32, f32) {
    let h = hex.trim().trim_start_matches('#');
    if h.len() == 6 {
        let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(0) as f32 / 255.0;
        let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(0) as f32 / 255.0;
        let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(0) as f32 / 255.0;
        return (r, g, b);
    }
    (0.1, 0.1, 0.1)
}

pub fn sanitize_winansi(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' => '\'',
            '\u{201C}' | '\u{201D}' => '"',
            '\u{2013}' | '\u{2014}' => '-',
            '\u{2022}' => '*',
            '\t' => ' ',
            c if (c as u32) >= 32 && (c as u32) <= 255 => c,
            _ => '?',
        })
        .collect()
}

pub fn pdf_escape_text(s: &str) -> String {
    let clean = sanitize_winansi(s);
    let mut out = String::with_capacity(clean.len() + 8);
    for c in clean.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            _ => out.push(c),
        }
    }
    out
}

#[derive(Clone, Debug)]
pub enum PdfDocBlock {
    Heading { level: u8, text: String },
    Paragraph(String),
    Bullet(String),
    TableRow { cells: Vec<String>, is_header: bool },
    PageBreak,
    Spacer(f32),
}

pub struct PageConfig {
    pub width: f32,
    pub height: f32,
    pub margin: f32,
}

impl PageConfig {
    pub fn a4_portrait() -> Self {
        Self { width: 595.28, height: 841.89, margin: 48.0 }
    }
    pub fn a4_landscape() -> Self {
        Self { width: 841.89, height: 595.28, margin: 42.0 }
    }
    pub fn letter_portrait() -> Self {
        Self { width: 612.0, height: 792.0, margin: 48.0 }
    }
}

fn wrap_text_lines(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for raw_line in text.split('\n') {
        let words: Vec<&str> = raw_line.split_whitespace().collect();
        if words.is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut cur = String::new();
        for w in words {
            if cur.is_empty() {
                if w.chars().count() > max_chars {
                    let chars: Vec<char> = w.chars().collect();
                    for chunk in chars.chunks(max_chars.max(8)) {
                        lines.push(chunk.iter().collect());
                    }
                } else {
                    cur.push_str(w);
                }
            } else if cur.chars().count() + 1 + w.chars().count() <= max_chars {
                cur.push(' ');
                cur.push_str(w);
            } else {
                lines.push(std::mem::take(&mut cur));
                cur.push_str(w);
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
    }
    lines
}

pub fn make_simple_pdf_from_blocks(
    blocks: Vec<PdfDocBlock>,
    cfg: PageConfig,
) -> Result<Vec<u8>, AppError> {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let f_reg = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
        "Encoding" => "WinAnsiEncoding",
    });
    let f_bold = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica-Bold",
        "Encoding" => "WinAnsiEncoding",
    });
    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! {
            "F1" => f_reg,
            "F2" => f_bold,
        }
    });

    let usable_w = cfg.width - cfg.margin * 2.0;
    let mut page_streams: Vec<String> = Vec::new();
    let mut cur_ops = String::new();
    let mut y = cfg.height - cfg.margin;

    let flush_page = |ops: &mut String, pages: &mut Vec<String>, y_pos: &mut f32| {
        if !ops.is_empty() {
            pages.push(std::mem::take(ops));
        }
        *y_pos = cfg.height - cfg.margin;
    };

    for block in blocks {
        match block {
            PdfDocBlock::PageBreak => {
                flush_page(&mut cur_ops, &mut page_streams, &mut y);
            }
            PdfDocBlock::Spacer(h) => {
                y -= h;
                if y < cfg.margin + 20.0 {
                    flush_page(&mut cur_ops, &mut page_streams, &mut y);
                }
            }
            PdfDocBlock::Heading { level, text } => {
                let font_size = match level {
                    1 => 20.0,
                    2 => 15.5,
                    _ => 12.5,
                };
                let leading = font_size * 1.38;
                let max_chars = ((usable_w / (font_size * 0.54)) as usize).max(20);
                y -= 6.0;
                for line in wrap_text_lines(&text, max_chars) {
                    if y < cfg.margin + leading {
                        flush_page(&mut cur_ops, &mut page_streams, &mut y);
                    }
                    cur_ops.push_str(&format!(
                        "BT /F2 {font_size:.1} Tf 0.08 0.09 0.12 rg 1 0 0 1 {:.1} {:.1} Tm ({}) Tj ET\n",
                        cfg.margin,
                        y,
                        pdf_escape_text(&line)
                    ));
                    y -= leading;
                }
                y -= 4.0;
            }
            PdfDocBlock::Paragraph(text) => {
                let font_size = 10.8;
                let leading = 15.5;
                let max_chars = ((usable_w / (font_size * 0.50)) as usize).max(28);
                for line in wrap_text_lines(&text, max_chars) {
                    if y < cfg.margin + leading {
                        flush_page(&mut cur_ops, &mut page_streams, &mut y);
                    }
                    cur_ops.push_str(&format!(
                        "BT /F1 {font_size:.1} Tf 0.15 0.16 0.20 rg 1 0 0 1 {:.1} {:.1} Tm ({}) Tj ET\n",
                        cfg.margin,
                        y,
                        pdf_escape_text(&line)
                    ));
                    y -= leading;
                }
                y -= 5.0;
            }
            PdfDocBlock::Bullet(text) => {
                let font_size = 10.6;
                let leading = 15.0;
                let max_chars = (((usable_w - 18.0) / (font_size * 0.50)) as usize).max(24);
                let lines = wrap_text_lines(&text, max_chars);
                for (i, line) in lines.iter().enumerate() {
                    if y < cfg.margin + leading {
                        flush_page(&mut cur_ops, &mut page_streams, &mut y);
                    }
                    if i == 0 {
                        cur_ops.push_str(&format!(
                            "BT /F2 10.6 Tf 0.89 0.20 0.18 rg 1 0 0 1 {:.1} {:.1} Tm (*) Tj ET\n",
                            cfg.margin + 4.0,
                            y
                        ));
                    }
                    cur_ops.push_str(&format!(
                        "BT /F1 {font_size:.1} Tf 0.15 0.16 0.20 rg 1 0 0 1 {:.1} {:.1} Tm ({}) Tj ET\n",
                        cfg.margin + 16.0,
                        y,
                        pdf_escape_text(line)
                    ));
                    y -= leading;
                }
                y -= 2.0;
            }
            PdfDocBlock::TableRow { cells, is_header } => {
                if cells.is_empty() {
                    continue;
                }
                let cols = cells.len().min(12);
                let col_w = usable_w / cols as f32;
                let row_h = 20.0;
                if y < cfg.margin + row_h {
                    flush_page(&mut cur_ops, &mut page_streams, &mut y);
                }
                if is_header {
                    cur_ops.push_str(&format!(
                        "0.93 0.94 0.97 rg {:.1} {:.1} {:.1} {:.1} re f\n",
                        cfg.margin,
                        y - row_h + 5.0,
                        usable_w,
                        row_h
                    ));
                }
                cur_ops.push_str(&format!(
                    "0.78 0.80 0.85 RG 0.5 w {:.1} {:.1} {:.1} {:.1} re S\n",
                    cfg.margin,
                    y - row_h + 5.0,
                    usable_w,
                    row_h
                ));
                let font_alias = if is_header { "/F2" } else { "/F1" };
                let max_cell_chars = ((col_w - 8.0) / 5.2).max(4.0) as usize;
                for (ci, cell) in cells.iter().take(cols).enumerate() {
                    let cx = cfg.margin + ci as f32 * col_w;
                    if ci > 0 {
                        cur_ops.push_str(&format!(
                            "0.82 0.84 0.88 RG 0.4 w {:.1} {:.1} m {:.1} {:.1} l S\n",
                            cx,
                            y - row_h + 5.0,
                            cx,
                            y + 5.0
                        ));
                    }
                    let mut txt: String = cell.chars().take(max_cell_chars).collect();
                    if cell.chars().count() > max_cell_chars && max_cell_chars > 2 {
                        txt = format!("{}..", cell.chars().take(max_cell_chars - 2).collect::<String>());
                    }
                    cur_ops.push_str(&format!(
                        "BT {font_alias} 9.0 Tf 0.12 0.13 0.18 rg 1 0 0 1 {:.1} {:.1} Tm ({}) Tj ET\n",
                        cx + 4.0,
                        y - 9.0,
                        pdf_escape_text(&txt)
                    ));
                }
                y -= row_h;
            }
        }
    }
    flush_page(&mut cur_ops, &mut page_streams, &mut y);
    if page_streams.is_empty() {
        page_streams.push(String::new());
    }

    let mut kids = Vec::new();
    for ops in page_streams {
        let mut s = Stream::new(Dictionary::new(), ops.into_bytes());
        let _ = s.compress();
        let cid = doc.add_object(s);
        let pid = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), cfg.width.into(), cfg.height.into()],
            "Resources" => resources_id,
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

pub fn zip_named_files(items: Vec<(String, Vec<u8>)>) -> Result<Vec<u8>, AppError> {
    let mut buf = Cursor::new(Vec::new());
    {
        let mut writer = zip::ZipWriter::new(&mut buf);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, data) in items {
            writer.start_file(name, options)?;
            std::io::Write::write_all(&mut writer, &data)?;
        }
        writer.finish()?;
    }
    Ok(buf.into_inner())
}
