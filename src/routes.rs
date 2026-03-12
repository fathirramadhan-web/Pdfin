use crate::error::AppError;
use crate::pdf::advanced::{
    PdfEditOp, create_pdf_template, crop_pdf, edit_pdf, ocr_pdf, pdf_to_pdfa, search_pdf_text,
};
use crate::pdf::annotate::{
    PageNumberOptions, WatermarkOptions, page_numbers_pdf, sign_pdf, watermark_pdf,
};
use crate::pdf::compress::compress_pdf;
use crate::pdf::images::{
    PdfToImagesOutput, extract_embedded_images, images_to_pdf_ex, pdf_to_images,
};
use crate::pdf::imgtools::{
    ImageBatchOutput, compress_images, convert_images_format, resize_images,
};
use crate::pdf::inspect::{InspectResult, inspect_pdf, preview_page};
use crate::pdf::merge::merge_pdfs;
use crate::pdf::office::{
    excel_to_pdf, html_or_markdown_to_pdf, pdf_to_excel, pdf_to_pptx, pdf_to_text, pdf_to_word,
    pptx_to_pdf, word_to_pdf,
};
use crate::pdf::organize::{PageOp, organize_pdf, repair_pdf, rotate_pdf};
use crate::pdf::security::{protect_pdf, unlock_pdf};
use crate::pdf::split::{SplitOutput, split_pdf};
use axum::Json;
use axum::extract::Multipart;
use axum::http::{HeaderValue, header};
use axum::response::{IntoResponse, Response};
use base64::Engine;
use std::collections::HashMap;

struct UploadedFile {
    filename: String,
    bytes: Vec<u8>,
}

struct ParsedMultipart {
    files: Vec<(String, UploadedFile)>,
    fields: HashMap<String, String>,
}

impl ParsedMultipart {
    async fn from(mut multipart: Multipart) -> Result<Self, AppError> {
        let mut files = Vec::new();
        let mut fields = HashMap::new();
        while let Some(field) = multipart
            .next_field()
            .await
            .map_err(|e| AppError::BadRequest(format!("Gagal membaca form upload: {e}")))?
        {
            let name = field.name().unwrap_or("").to_string();
            if let Some(fname) = field.file_name().map(|s| s.to_string()) {
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("Gagal membaca file '{fname}': {e}")))?
                    .to_vec();
                files.push((
                    name,
                    UploadedFile {
                        filename: fname,
                        bytes,
                    },
                ));
            } else {
                let text = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("Gagal membaca field '{name}': {e}")))?;
                fields.insert(name, text);
            }
        }
        Ok(Self { files, fields })
    }

    fn take_first_file(&mut self, field_name: &str) -> Result<UploadedFile, AppError> {
        if let Some(pos) = self.files.iter().position(|(n, _)| n == field_name) {
            return Ok(self.files.remove(pos).1);
        }
        if !self.files.is_empty() && field_name == "file" {
            return Ok(self.files.remove(0).1);
        }
        Err(AppError::BadRequest("File wajib diunggah.".into()))
    }

    fn take_all_files(&mut self, field_name: &str) -> Vec<UploadedFile> {
        let mut out = Vec::new();
        let mut remaining = Vec::new();
        for (n, f) in std::mem::take(&mut self.files) {
            if n == field_name || (field_name == "files" && n == "file") {
                out.push(f);
            } else {
                remaining.push((n, f));
            }
        }
        self.files = remaining;
        out
    }

    fn field(&self, key: &str) -> Option<&str> {
        self.fields.get(key).map(|s| s.as_str())
    }
}

fn stem_of(filename: &str) -> String {
    let base = filename
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("dokumen");
    match base.rsplit_once('.') {
        Some((s, _)) if !s.is_empty() => s.to_string(),
        _ => base.to_string(),
    }
}

fn file_response(bytes: Vec<u8>, content_type: &str, filename: &str) -> Response {
    let mut resp = bytes.into_response();
    let headers = resp.headers_mut();
    if let Ok(ct) = HeaderValue::from_str(content_type) {
        headers.insert(header::CONTENT_TYPE, ct);
    }
    let safe_name = filename.replace('"', "");
    if let Ok(cd) = HeaderValue::from_str(&format!("attachment; filename=\"{safe_name}\"")) {
        headers.insert(header::CONTENT_DISPOSITION, cd);
    }
    resp
}

pub async fn health() -> &'static str {
    "ok"
}

pub async fn api_inspect(multipart: Multipart) -> Result<Json<InspectResult>, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let pw = form.field("password").map(|s| s.to_string());
    let res = tokio::task::spawn_blocking(move || {
        inspect_pdf(file.filename, &file.bytes, pw.as_deref())
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(Json(res))
}

pub async fn api_preview(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let page: u32 = form.field("page").and_then(|s| s.parse().ok()).unwrap_or(1);
    let width: u32 = form.field("width").and_then(|s| s.parse().ok()).unwrap_or(280);
    let password = form.field("password").unwrap_or("").to_string();

    let png = tokio::task::spawn_blocking(move || preview_page(&file.bytes, page, width, &password))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(png, "image/png", "preview.png"))
}

pub async fn api_merge(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let files = form.take_all_files("files");
    let inputs: Vec<Vec<u8>> = files.into_iter().map(|f| f.bytes).collect();
    let out = tokio::task::spawn_blocking(move || merge_pdfs(inputs))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(out, "application/pdf", "pdfin-merged.pdf"))
}

pub async fn api_split(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let mode = form.field("mode").unwrap_or("ranges").to_string();
    let ranges = form.field("ranges").unwrap_or("all").to_string();
    let every_n: u32 = form.field("every_n").and_then(|s| s.parse().ok()).unwrap_or(1);
    let merge_ranges = form.field("merge_ranges").unwrap_or("true") == "true";

    let out = tokio::task::spawn_blocking(move || {
        split_pdf(&file.bytes, &mode, &ranges, every_n, merge_ranges)
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))??;

    match out {
        SplitOutput::SinglePdf(bytes) => {
            Ok(file_response(bytes, "application/pdf", &format!("{stem}-split.pdf")))
        }
        SplitOutput::ZipArchive(bytes) => {
            Ok(file_response(bytes, "application/zip", &format!("{stem}-split.zip")))
        }
    }
}

pub async fn api_compress(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let level = form.field("level").unwrap_or("recommended").to_string();

    let report = tokio::task::spawn_blocking(move || compress_pdf(&file.bytes, &level))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;

    let mut resp = file_response(
        report.bytes,
        "application/pdf",
        &format!("{stem}-compressed.pdf"),
    );
    if let Ok(v) = HeaderValue::from_str(&report.original_size.to_string()) {
        resp.headers_mut().insert("X-Original-Size", v);
    }
    if let Ok(v) = HeaderValue::from_str(&report.compressed_size.to_string()) {
        resp.headers_mut().insert("X-Compressed-Size", v);
    }
    Ok(resp)
}

pub async fn api_organize(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let pages_json = form
        .field("pages_json")
        .ok_or_else(|| AppError::BadRequest("Parameter pages_json wajib diisi.".into()))?;
    let ops: Vec<PageOp> = serde_json::from_str(pages_json)
        .map_err(|e| AppError::BadRequest(format!("Format pages_json tidak valid: {e}")))?;

    let out = tokio::task::spawn_blocking(move || organize_pdf(&file.bytes, ops))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(out, "application/pdf", &format!("{stem}-organized.pdf")))
}

pub async fn api_rotate(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let angle: i64 = form.field("angle").and_then(|s| s.parse().ok()).unwrap_or(90);
    let pages = form.field("pages").unwrap_or("all").to_string();

    let out = tokio::task::spawn_blocking(move || rotate_pdf(&file.bytes, angle, &pages))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(out, "application/pdf", &format!("{stem}-rotated.pdf")))
}

pub async fn api_repair(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let out = tokio::task::spawn_blocking(move || repair_pdf(&file.bytes))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(out, "application/pdf", &format!("{stem}-repaired.pdf")))
}

pub async fn api_jpg_to_pdf(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let files = form.take_all_files("files");
    let images: Vec<Vec<u8>> = files.into_iter().map(|f| f.bytes).collect();
    let page_size = form.field("page_size").unwrap_or("a4").to_string();
    let orientation = form.field("orientation").unwrap_or("auto").to_string();
    let margin = form.field("margin").unwrap_or("small").to_string();
    let merge_to_pdf = form.field("merge_to_pdf").unwrap_or("true") != "false";
    let rotations: Vec<i64> = form
        .field("rotations_json")
        .and_then(|s| serde_json::from_str(s).ok())
        .unwrap_or_default();

    let out = tokio::task::spawn_blocking(move || {
        images_to_pdf_ex(images, &page_size, &orientation, &margin, &rotations, merge_to_pdf)
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))??;
    match out {
        PdfToImagesOutput::SingleFile { bytes, .. } => {
            Ok(file_response(bytes, "application/pdf", "pdfin-images.pdf"))
        }
        PdfToImagesOutput::ZipArchive(bytes) => {
            Ok(file_response(bytes, "application/zip", "pdfin-images.zip"))
        }
    }
}

pub async fn api_pdf_to_jpg(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let mode = form.field("mode").unwrap_or("pages").to_string();
    let format = form.field("format").unwrap_or("jpg").to_string();
    let dpi: f32 = form.field("dpi").and_then(|s| s.parse().ok()).unwrap_or(150.0);
    let quality: u8 = form.field("quality").and_then(|s| s.parse().ok()).unwrap_or(88);

    let out = tokio::task::spawn_blocking(move || {
        if mode == "extract" {
            extract_embedded_images(&file.bytes, &format, quality)
        } else {
            pdf_to_images(&file.bytes, &format, dpi, quality)
        }
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))??;

    match out {
        PdfToImagesOutput::SingleFile { bytes, ext, mime } => {
            Ok(file_response(bytes, mime, &format!("{stem}.{ext}")))
        }
        PdfToImagesOutput::ZipArchive(bytes) => {
            Ok(file_response(bytes, "application/zip", &format!("{stem}-images.zip")))
        }
    }
}

pub async fn api_watermark(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let kind = form.field("kind").unwrap_or("text").to_string();
    let text = form.field("text").unwrap_or("RAHASIA").to_string();
    let font_size: f32 = form.field("font_size").and_then(|s| s.parse().ok()).unwrap_or(48.0);
    let color = form.field("color").unwrap_or("#e5322d").to_string();
    let opacity: f32 = form.field("opacity").and_then(|s| s.parse().ok()).unwrap_or(0.35);
    let rotation: f32 = form.field("rotation").and_then(|s| s.parse().ok()).unwrap_or(-35.0);
    let position = form.field("position").unwrap_or("center").to_string();
    let pages = form.field("pages").unwrap_or("all").to_string();
    let layer = form.field("layer").unwrap_or("over").to_string();
    let font_style = form.field("font_style").unwrap_or("bold").to_string();
    let image_bytes = form.take_first_file("watermark_image").ok().map(|f| f.bytes);

    let opts = WatermarkOptions {
        kind,
        text,
        font_size,
        color,
        opacity,
        rotation,
        position,
        pages,
        layer,
        font_style,
        image_bytes,
    };

    let out = tokio::task::spawn_blocking(move || watermark_pdf(&file.bytes, opts))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(out, "application/pdf", &format!("{stem}-watermarked.pdf")))
}

pub async fn api_page_numbers(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let opts = PageNumberOptions {
        position: form.field("position").unwrap_or("bottom-center").to_string(),
        format: form.field("format").unwrap_or("number").to_string(),
        start_number: form
            .field("start_number")
            .and_then(|s| s.parse().ok())
            .unwrap_or(1),
        font_size: form
            .field("font_size")
            .and_then(|s| s.parse().ok())
            .unwrap_or(12.0),
        color: form.field("color").unwrap_or("#111827").to_string(),
        skip_first: form.field("skip_first").unwrap_or("false") == "true",
        font_style: form.field("font_style").unwrap_or("regular").to_string(),
        v_adj: form.field("v_adj").and_then(|s| s.parse().ok()).unwrap_or(0.0),
        h_adj: form.field("h_adj").and_then(|s| s.parse().ok()).unwrap_or(0.0),
    };

    let out = tokio::task::spawn_blocking(move || page_numbers_pdf(&file.bytes, opts))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(out, "application/pdf", &format!("{stem}-numbered.pdf")))
}

pub async fn api_sign(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let page: u32 = form.field("page").and_then(|s| s.parse().ok()).unwrap_or(1);
    let x_norm: f32 = form.field("x_norm").and_then(|s| s.parse().ok()).unwrap_or(0.58);
    let y_norm: f32 = form.field("y_norm").and_then(|s| s.parse().ok()).unwrap_or(0.75);
    let w_norm: f32 = form.field("w_norm").and_then(|s| s.parse().ok()).unwrap_or(0.28);
    let h_norm: f32 = form.field("h_norm").and_then(|s| s.parse().ok()).unwrap_or(0.11);

    let sig_bytes = if let Ok(sig_file) = form.take_first_file("signature_png") {
        sig_file.bytes
    } else if let Some(data_url) = form.field("signature_data") {
        let b64 = data_url
            .split_once(',')
            .map(|(_, rhs)| rhs)
            .unwrap_or(data_url);
        base64::engine::general_purpose::STANDARD
            .decode(b64.trim())
            .map_err(|e| AppError::BadRequest(format!("Data tanda tangan tidak valid: {e}")))?
    } else {
        return Err(AppError::BadRequest("Gambar tanda tangan tidak ditemukan.".into()));
    };

    let out = tokio::task::spawn_blocking(move || {
        sign_pdf(&file.bytes, &sig_bytes, page, x_norm, y_norm, w_norm, h_norm)
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(out, "application/pdf", &format!("{stem}-signed.pdf")))
}

pub async fn api_protect(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let user_pw = form.field("user_password").unwrap_or("").to_string();
    let owner_pw = form.field("owner_password").unwrap_or("").to_string();

    let out = tokio::task::spawn_blocking(move || protect_pdf(&file.bytes, &user_pw, &owner_pw))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(out, "application/pdf", &format!("{stem}-protected.pdf")))
}

pub async fn api_unlock(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let password = form.field("password").unwrap_or("").to_string();

    let out = tokio::task::spawn_blocking(move || unlock_pdf(&file.bytes, &password))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(out, "application/pdf", &format!("{stem}-unlocked.pdf")))
}

pub async fn api_pdf_to_word(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let out = tokio::task::spawn_blocking(move || pdf_to_word(&file.bytes))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(
        out,
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        &format!("{stem}.docx"),
    ))
}

pub async fn api_word_to_pdf(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let out = tokio::task::spawn_blocking(move || word_to_pdf(&file.bytes))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(out, "application/pdf", &format!("{stem}.pdf")))
}

pub async fn api_pdf_to_excel(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let out = tokio::task::spawn_blocking(move || pdf_to_excel(&file.bytes))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(
        out,
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        &format!("{stem}.xlsx"),
    ))
}

pub async fn api_excel_to_pdf(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let orientation = form.field("orientation").unwrap_or("landscape").to_string();
    let out = tokio::task::spawn_blocking(move || excel_to_pdf(&file.bytes, &orientation))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(out, "application/pdf", &format!("{stem}.pdf")))
}

pub async fn api_pdf_to_pptx(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let dpi: f32 = form.field("dpi").and_then(|s| s.parse().ok()).unwrap_or(150.0);
    let out = tokio::task::spawn_blocking(move || pdf_to_pptx(&file.bytes, dpi))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(
        out,
        "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        &format!("{stem}.pptx"),
    ))
}

pub async fn api_pptx_to_pdf(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let out = tokio::task::spawn_blocking(move || pptx_to_pdf(&file.bytes))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(out, "application/pdf", &format!("{stem}.pdf")))
}

pub async fn api_html_to_pdf(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let page_size = form.field("page_size").unwrap_or("a4").to_string();

    let (content, fmt, stem) = if let Ok(file) = form.take_first_file("file") {
        let lower = file.filename.to_ascii_lowercase();
        let f = if lower.ends_with(".html") || lower.ends_with(".htm") {
            "html"
        } else if lower.ends_with(".md") || lower.ends_with(".markdown") {
            "markdown"
        } else {
            "text"
        }
        .to_string();
        let txt = String::from_utf8_lossy(&file.bytes).to_string();
        (txt, f, stem_of(&file.filename))
    } else if let Some(txt) = form.field("content") {
        let f = form.field("format").unwrap_or("markdown").to_string();
        (txt.to_string(), f, "pdfin-document".to_string())
    } else {
        return Err(AppError::BadRequest(
            "Unggah file (.html/.md/.txt) atau isi teks terlebih dahulu.".into(),
        ));
    };

    let out = tokio::task::spawn_blocking(move || html_or_markdown_to_pdf(&content, &fmt, &page_size))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(out, "application/pdf", &format!("{stem}.pdf")))
}

pub async fn api_pdf_to_text(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let out = tokio::task::spawn_blocking(move || pdf_to_text(&file.bytes))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(out, "text/plain; charset=utf-8", &format!("{stem}.txt")))
}

pub async fn api_crop(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let left: f32 = form.field("left").and_then(|s| s.parse().ok()).unwrap_or(0.05);
    let top: f32 = form.field("top").and_then(|s| s.parse().ok()).unwrap_or(0.05);
    let right: f32 = form.field("right").and_then(|s| s.parse().ok()).unwrap_or(0.95);
    let bottom: f32 = form.field("bottom").and_then(|s| s.parse().ok()).unwrap_or(0.95);
    let page: u32 = form.field("page").and_then(|s| s.parse().ok()).unwrap_or(1);
    let apply_all = form.field("apply_all").unwrap_or("true") == "true";

    let out = tokio::task::spawn_blocking(move || {
        crop_pdf(&file.bytes, left, top, right, bottom, page, apply_all)
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(out, "application/pdf", &format!("{stem}-cropped.pdf")))
}

pub async fn api_edit_pdf(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let edits_json = form
        .field("edits_json")
        .ok_or_else(|| AppError::BadRequest("Parameter edits_json wajib diisi.".into()))?;
    let ops: Vec<PdfEditOp> = serde_json::from_str(edits_json)
        .map_err(|e| AppError::BadRequest(format!("Format edits_json tidak valid: {e}")))?;

    let out = tokio::task::spawn_blocking(move || edit_pdf(&file.bytes, ops))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(out, "application/pdf", &format!("{stem}-edited.pdf")))
}

pub async fn api_pdfa(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let level = form.field("level").unwrap_or("2b").to_string();
    let allow_downgrade = form.field("allow_downgrade").unwrap_or("true") == "true";

    let out = tokio::task::spawn_blocking(move || pdf_to_pdfa(&file.bytes, &level, allow_downgrade))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(file_response(out, "application/pdf", &format!("{stem}-pdfa.pdf")))
}

pub async fn api_ocr(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let stem = stem_of(&file.filename);
    let languages = form.field("languages").unwrap_or("eng,ind").to_string();
    let enhance_scan = form.field("enhance_scan").unwrap_or("true") == "true";

    let (out, pages, chars) =
        tokio::task::spawn_blocking(move || ocr_pdf(&file.bytes, &languages, enhance_scan))
            .await
            .map_err(|e| AppError::Internal(e.to_string()))??;
    let mut resp = file_response(out, "application/pdf", &format!("{stem}-ocr.pdf"));
    if let Ok(v) = HeaderValue::from_str(&pages.to_string()) {
        resp.headers_mut().insert("X-OCR-Pages", v);
    }
    if let Ok(v) = HeaderValue::from_str(&chars.to_string()) {
        resp.headers_mut().insert("X-OCR-Chars", v);
    }
    Ok(resp)
}

pub async fn api_create_pdf(multipart: Multipart) -> Result<Response, AppError> {
    let form = ParsedMultipart::from(multipart).await?;
    let mode = form.field("mode").unwrap_or("template").to_string();
    let page_size = form.field("page_size").unwrap_or("a4").to_string();

    let out = if mode == "document" {
        let content = form.field("content").unwrap_or("").to_string();
        let format = form.field("format").unwrap_or("markdown").to_string();
        tokio::task::spawn_blocking(move || html_or_markdown_to_pdf(&content, &format, &page_size))
            .await
            .map_err(|e| AppError::Internal(e.to_string()))??
    } else {
        let template = form.field("template").unwrap_or("blank").to_string();
        let page_count: u32 = form.field("page_count").and_then(|s| s.parse().ok()).unwrap_or(1);
        let line_color = form.field("line_color").unwrap_or("#cbd5e1").to_string();
        tokio::task::spawn_blocking(move || {
            create_pdf_template(&template, &page_size, page_count, &line_color)
        })
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??
    };
    Ok(file_response(out, "application/pdf", "pdfin-created.pdf"))
}

pub async fn api_search_text(multipart: Multipart) -> Result<impl IntoResponse, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let file = form.take_first_file("file")?;
    let query = form.field("query").unwrap_or("").to_string();
    let matches = tokio::task::spawn_blocking(move || search_pdf_text(&file.bytes, &query))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(Json(serde_json::json!({ "matches": matches })))
}

fn image_batch_response(out: ImageBatchOutput) -> Response {
    match out {
        ImageBatchOutput::Single {
            bytes,
            filename,
            mime,
            orig_size,
            new_size,
        } => {
            let mut resp = file_response(bytes, mime, &filename);
            if let Ok(v) = HeaderValue::from_str(&orig_size.to_string()) {
                resp.headers_mut().insert("X-Original-Size", v);
            }
            if let Ok(v) = HeaderValue::from_str(&new_size.to_string()) {
                resp.headers_mut().insert("X-Compressed-Size", v);
            }
            resp
        }
        ImageBatchOutput::Zip {
            bytes,
            filename,
            orig_size,
            new_size,
        } => {
            let mut resp = file_response(bytes, "application/zip", &filename);
            if let Ok(v) = HeaderValue::from_str(&orig_size.to_string()) {
                resp.headers_mut().insert("X-Original-Size", v);
            }
            if let Ok(v) = HeaderValue::from_str(&new_size.to_string()) {
                resp.headers_mut().insert("X-Compressed-Size", v);
            }
            resp
        }
    }
}

pub async fn api_img_compress(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let files: Vec<(String, Vec<u8>)> = form
        .take_all_files("files")
        .into_iter()
        .map(|f| (f.filename, f.bytes))
        .collect();
    let level = form.field("level").unwrap_or("recommended").to_string();
    let out = tokio::task::spawn_blocking(move || compress_images(files, &level))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(image_batch_response(out))
}

pub async fn api_img_resize(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let files: Vec<(String, Vec<u8>)> = form
        .take_all_files("files")
        .into_iter()
        .map(|f| (f.filename, f.bytes))
        .collect();
    let mode = form.field("mode").unwrap_or("percent").to_string();
    let width: u32 = form.field("width").and_then(|s| s.parse().ok()).unwrap_or(1080);
    let height: u32 = form.field("height").and_then(|s| s.parse().ok()).unwrap_or(0);
    let percent: f32 = form.field("percent").and_then(|s| s.parse().ok()).unwrap_or(50.0);
    let keep_aspect = form.field("keep_aspect").unwrap_or("true") == "true";

    let out = tokio::task::spawn_blocking(move || {
        resize_images(files, &mode, width, height, percent, keep_aspect)
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(image_batch_response(out))
}

pub async fn api_img_to_jpg(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let files: Vec<(String, Vec<u8>)> = form
        .take_all_files("files")
        .into_iter()
        .map(|f| (f.filename, f.bytes))
        .collect();
    let quality: u8 = form.field("quality").and_then(|s| s.parse().ok()).unwrap_or(90);
    let out = tokio::task::spawn_blocking(move || convert_images_format(files, "jpg", quality))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(image_batch_response(out))
}

pub async fn api_img_from_jpg(multipart: Multipart) -> Result<Response, AppError> {
    let mut form = ParsedMultipart::from(multipart).await?;
    let files: Vec<(String, Vec<u8>)> = form
        .take_all_files("files")
        .into_iter()
        .map(|f| (f.filename, f.bytes))
        .collect();
    let format = form.field("format").unwrap_or("png").to_string();
    let out = tokio::task::spawn_blocking(move || convert_images_format(files, &format, 92))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(image_batch_response(out))
}
