use crate::error::AppError;
use crate::pdf::{
    add_extgstate_alpha_to_page, add_font_to_page, add_xobject_to_page, append_content_to_page,
    embed_image_with_alpha, get_page_mediabox, load_pdf_bytes, parse_hex_color, parse_page_spec,
    pdf_escape_text, prepend_content_to_page, save_pdf_bytes,
};

pub struct WatermarkOptions {
    pub kind: String,
    pub text: String,
    pub font_size: f32,
    pub color: String,
    pub opacity: f32,
    pub rotation: f32,
    pub position: String,
    pub pages: String,
    pub layer: String,
    pub font_style: String,
    pub image_bytes: Option<Vec<u8>>,
}

pub fn watermark_pdf(bytes: &[u8], opts: WatermarkOptions) -> Result<Vec<u8>, AppError> {
    let mut doc = load_pdf_bytes(bytes)?;
    if doc.is_encrypted() {
        return Err(AppError::BadRequest("PDF terenkripsi. Buka kunci terlebih dahulu.".into()));
    }
    let page_map = doc.get_pages();
    let total = page_map.len() as u32;
    let targets = parse_page_spec(&opts.pages, total)?;

    let img_embed = if opts.kind == "image" {
        let ib = opts
            .image_bytes
            .as_ref()
            .ok_or_else(|| AppError::BadRequest("Gambar watermark belum diunggah.".into()))?;
        Some(embed_image_with_alpha(&mut doc, ib)?)
    } else {
        None
    };

    let (r, g, b) = parse_hex_color(&opts.color);
    let rad = opts.rotation.to_radians();
    let cos_a = rad.cos();
    let sin_a = rad.sin();

    for pnum in targets {
        let Some(&pid) = page_map.get(&pnum) else {
            continue;
        };
        let (x0, y0, x1, y1) = get_page_mediabox(&doc, pid);
        let pw = (x1 - x0).abs().max(100.0);
        let ph = (y1 - y0).abs().max(100.0);

        add_extgstate_alpha_to_page(&mut doc, pid, "GSWm", opts.opacity)?;
        let mut ops = String::from("q\n/GSWm gs\n");

        if let Some((xobj_id, iw, ih)) = img_embed {
            add_xobject_to_page(&mut doc, pid, "ImWm", xobj_id)?;
            let target_w = pw * 0.35;
            let target_h = target_w * (ih.max(1) as f32 / iw.max(1) as f32);
            let positions = watermark_positions(&opts.position, x0, y0, pw, ph);
            for (cx, cy) in positions {
                ops.push_str(&format!(
                    "q\n1 0 0 1 {cx:.2} {cy:.2} cm\n{cos_a:.4} {sin_a:.4} {:.4} {cos_a:.4} 0 0 cm\n{target_w:.2} 0 0 {target_h:.2} {:.2} {:.2} cm\n/ImWm Do\nQ\n",
                    -sin_a,
                    -target_w * 0.5,
                    -target_h * 0.5
                ));
            }
        } else {
            let base_font = match opts.font_style.as_str() {
                "regular" => "Helvetica",
                "italic" => "Helvetica-Oblique",
                _ => "Helvetica-Bold",
            };
            add_font_to_page(&mut doc, pid, "FWm", base_font)?;
            let text = if opts.text.trim().is_empty() {
                "PDFIN"
            } else {
                opts.text.trim()
            };
            let escaped = pdf_escape_text(text);
            let fsize = opts.font_size.clamp(10.0, 140.0);
            let approx_w = text.chars().count() as f32 * fsize * 0.52;
            let positions = watermark_positions(&opts.position, x0, y0, pw, ph);
            for (cx, cy) in positions {
                let dx = -approx_w * 0.5;
                let dy = -fsize * 0.32;
                ops.push_str(&format!(
                    "q\n1 0 0 1 {cx:.2} {cy:.2} cm\n{cos_a:.4} {sin_a:.4} {:.4} {cos_a:.4} 0 0 cm\nBT /FWm {fsize:.1} Tf {r:.3} {g:.3} {b:.3} rg {dx:.2} {dy:.2} Td ({escaped}) Tj ET\nQ\n",
                    -sin_a
                ));
            }
        }
        ops.push_str("Q\n");
        if opts.layer == "under" {
            prepend_content_to_page(&mut doc, pid, ops.as_bytes())?;
        } else {
            append_content_to_page(&mut doc, pid, ops.as_bytes())?;
        }
    }

    save_pdf_bytes(&mut doc)
}

fn watermark_positions(pos: &str, x0: f32, y0: f32, pw: f32, ph: f32) -> Vec<(f32, f32)> {
    match pos {
        "tile" => {
            let mut pts = Vec::new();
            for ix in [0.22, 0.50, 0.78] {
                for iy in [0.22, 0.50, 0.78] {
                    pts.push((x0 + pw * ix, y0 + ph * iy));
                }
            }
            pts
        }
        "top-left" => vec![(x0 + pw * 0.22, y0 + ph * 0.82)],
        "top-right" => vec![(x0 + pw * 0.78, y0 + ph * 0.82)],
        "bottom-left" => vec![(x0 + pw * 0.22, y0 + ph * 0.18)],
        "bottom-right" => vec![(x0 + pw * 0.78, y0 + ph * 0.18)],
        _ => vec![(x0 + pw * 0.50, y0 + ph * 0.50)],
    }
}

pub struct PageNumberOptions {
    pub position: String,
    pub format: String,
    pub start_number: u32,
    pub font_size: f32,
    pub color: String,
    pub skip_first: bool,
    pub font_style: String,
    pub v_adj: f32,
    pub h_adj: f32,
}

pub fn page_numbers_pdf(bytes: &[u8], opts: PageNumberOptions) -> Result<Vec<u8>, AppError> {
    let mut doc = load_pdf_bytes(bytes)?;
    if doc.is_encrypted() {
        return Err(AppError::BadRequest("PDF terenkripsi. Buka kunci terlebih dahulu.".into()));
    }

    let page_map = doc.get_pages();
    let total = page_map.len() as u32;
    let (r, g, b) = parse_hex_color(&opts.color);
    let fsize = opts.font_size.clamp(8.0, 32.0);
    let margin = 28.0;
    let base_font = match opts.font_style.as_str() {
        "bold" => "Helvetica-Bold",
        "italic" => "Helvetica-Oblique",
        _ => "Helvetica",
    };

    for (pnum, pid) in page_map {
        if opts.skip_first && pnum == 1 {
            continue;
        }
        let display_num = opts.start_number + pnum - 1;
        let display_total = opts.start_number + total - 1;
        let label = match opts.format.as_str() {
            "page_of" => format!("Page {display_num} of {display_total}"),
            "slash" => format!("{display_num} / {display_total}"),
            _ => format!("{display_num}"),
        };

        let (x0, y0, x1, y1) = get_page_mediabox(&doc, pid);
        let pw = (x1 - x0).abs();
        let ph = (y1 - y0).abs();
        let approx_w = label.chars().count() as f32 * fsize * 0.50;

        let x = match opts.position.as_str() {
            "top-left" | "bottom-left" => x0 + margin,
            "top-right" | "bottom-right" => x0 + pw - margin - approx_w,
            _ => x0 + (pw - approx_w) * 0.5,
        } + opts.h_adj;
        let y = if opts.position.starts_with("top-") {
            y0 + ph - margin - fsize * 0.5
        } else {
            y0 + margin
        } + opts.v_adj;

        add_font_to_page(&mut doc, pid, "FPNum", base_font)?;
        let ops = format!(
            "q\nBT /FPNum {fsize:.1} Tf {r:.3} {g:.3} {b:.3} rg 1 0 0 1 {x:.2} {y:.2} Tm ({}) Tj ET\nQ\n",
            pdf_escape_text(&label)
        );
        append_content_to_page(&mut doc, pid, ops.as_bytes())?;
    }

    save_pdf_bytes(&mut doc)
}

pub fn sign_pdf(
    pdf_bytes: &[u8],
    sig_png_bytes: &[u8],
    page_1based: u32,
    x_norm: f32,
    y_norm: f32,
    w_norm: f32,
    h_norm: f32,
) -> Result<Vec<u8>, AppError> {
    let mut doc = load_pdf_bytes(pdf_bytes)?;
    if doc.is_encrypted() {
        return Err(AppError::BadRequest("PDF terenkripsi. Buka kunci terlebih dahulu.".into()));
    }
    let page_map = doc.get_pages();
    let pid = *page_map
        .get(&page_1based)
        .ok_or_else(|| AppError::BadRequest(format!("Halaman {page_1based} tidak ditemukan.")))?;

    let (x0, y0, x1, y1) = get_page_mediabox(&doc, pid);
    let pw = (x1 - x0).abs().max(1.0);
    let ph = (y1 - y0).abs().max(1.0);

    let draw_w = (w_norm.clamp(0.03, 0.95) * pw).max(10.0);
    let draw_h = (h_norm.clamp(0.02, 0.95) * ph).max(10.0);
    let draw_x = x0 + x_norm.clamp(0.0, 0.98) * pw;
    // y_norm is from top-left in browser; PDF Y is from bottom-left
    let draw_y = y0 + (1.0 - y_norm.clamp(0.0, 0.98) - h_norm.clamp(0.02, 0.95)) * ph;

    let (sig_id, _, _) = embed_image_with_alpha(&mut doc, sig_png_bytes)?;
    add_xobject_to_page(&mut doc, pid, "ImSig", sig_id)?;

    let ops = format!("q\n{draw_w:.2} 0 0 {draw_h:.2} {draw_x:.2} {draw_y:.2} cm\n/ImSig Do\nQ\n");
    append_content_to_page(&mut doc, pid, ops.as_bytes())?;

    save_pdf_bytes(&mut doc)
}
