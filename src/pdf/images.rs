use crate::error::AppError;
use crate::pdf::{
    embed_image_with_alpha, load_pdf_bytes, png_to_jpeg_bytes, render_pdf_page_png,
    save_pdf_bytes, zip_named_files,
};
use hayro::hayro_syntax::Pdf;
use image::{ImageFormat, ImageReader};
use lopdf::{Dictionary, Document, Object, Stream, dictionary};
use std::io::Cursor;
use std::sync::Arc;

pub fn images_to_pdf_ex(
    images: Vec<Vec<u8>>,
    page_size: &str,
    orientation: &str,
    margin_kind: &str,
    rotations: &[i64],
    merge_to_pdf: bool,
) -> Result<PdfToImagesOutput, AppError> {
    if images.is_empty() {
        return Err(AppError::BadRequest("Pilih minimal 1 gambar.".into()));
    }
    let rotated_imgs: Vec<Vec<u8>> = images
        .into_iter()
        .enumerate()
        .map(|(i, bytes)| {
            let rot = rotations.get(i).copied().unwrap_or(0).rem_euclid(360);
            if rot == 0 {
                return Ok(bytes);
            }
            let img = ImageReader::new(Cursor::new(&bytes))
                .with_guessed_format()
                .map_err(|e| AppError::Process(e.to_string()))?
                .decode()?;
            let rotated = match rot {
                90 => img.rotate90(),
                180 => img.rotate180(),
                270 => img.rotate270(),
                _ => img,
            };
            let mut out = Vec::new();
            rotated.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)?;
            Ok(out)
        })
        .collect::<Result<Vec<_>, AppError>>()?;

    if merge_to_pdf || rotated_imgs.len() == 1 {
        let pdf = images_to_pdf(rotated_imgs, page_size, orientation, margin_kind)?;
        return Ok(PdfToImagesOutput::SingleFile {
            bytes: pdf,
            ext: "pdf",
            mime: "application/pdf",
        });
    }

    let mut pdf_items = Vec::with_capacity(rotated_imgs.len());
    for (idx, img_bytes) in rotated_imgs.into_iter().enumerate() {
        let pdf = images_to_pdf(vec![img_bytes], page_size, orientation, margin_kind)?;
        pdf_items.push((format!("gambar-{:03}.pdf", idx + 1), pdf));
    }
    Ok(PdfToImagesOutput::ZipArchive(zip_named_files(pdf_items)?))
}

pub fn images_to_pdf(
    images: Vec<Vec<u8>>,
    page_size: &str,
    orientation: &str,
    margin_kind: &str,
) -> Result<Vec<u8>, AppError> {
    if images.is_empty() {
        return Err(AppError::BadRequest("Pilih minimal 1 gambar.".into()));
    }

    let margin_pt: f32 = match margin_kind {
        "none" => 0.0,
        "big" => 48.0,
        _ => 20.0,
    };

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let mut kids = Vec::with_capacity(images.len());

    for (idx, img_bytes) in images.into_iter().enumerate() {
        let (img_id, iw, ih) = embed_image_with_alpha(&mut doc, &img_bytes)?;
        let iw_f = iw.max(1) as f32;
        let ih_f = ih.max(1) as f32;

        let (pw, ph) = match page_size {
            "fit" => (iw_f + margin_pt * 2.0, ih_f + margin_pt * 2.0),
            "letter" => match orientation {
                "landscape" => (792.0, 612.0),
                "portrait" => (612.0, 792.0),
                _ => {
                    if iw > ih {
                        (792.0, 612.0)
                    } else {
                        (612.0, 792.0)
                    }
                }
            },
            _ => match orientation {
                "landscape" => (841.89, 595.28),
                "portrait" => (595.28, 841.89),
                _ => {
                    if iw > ih {
                        (841.89, 595.28)
                    } else {
                        (595.28, 841.89)
                    }
                }
            },
        };

        let avail_w = (pw - margin_pt * 2.0).max(10.0);
        let avail_h = (ph - margin_pt * 2.0).max(10.0);
        let scale = (avail_w / iw_f).min(avail_h / ih_f);
        let draw_w = iw_f * scale;
        let draw_h = ih_f * scale;
        let draw_x = (pw - draw_w) * 0.5;
        let draw_y = (ph - draw_h) * 0.5;

        let alias = format!("Im{}", idx + 1);
        let ops = format!("q\n{draw_w:.2} 0 0 {draw_h:.2} {draw_x:.2} {draw_y:.2} cm\n/{alias} Do\nQ\n");
        let mut content_stream = Stream::new(Dictionary::new(), ops.into_bytes());
        let _ = content_stream.compress();
        let content_id = doc.add_object(content_stream);

        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), pw.into(), ph.into()],
            "Resources" => dictionary! {
                "XObject" => dictionary! {
                    alias => img_id,
                }
            },
            "Contents" => content_id,
        });
        kids.push(page_id.into());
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

pub enum PdfToImagesOutput {
    SingleFile {
        bytes: Vec<u8>,
        ext: &'static str,
        mime: &'static str,
    },
    ZipArchive(Vec<u8>),
}

pub fn extract_embedded_images(
    pdf_bytes: &[u8],
    format: &str,
    quality: u8,
) -> Result<PdfToImagesOutput, AppError> {
    let doc = load_pdf_bytes(pdf_bytes)?;
    if doc.is_encrypted() {
        return Err(AppError::BadRequest("PDF terenkripsi. Buka kunci terlebih dahulu.".into()));
    }
    let is_png = format.eq_ignore_ascii_case("png");
    let ext = if is_png { "png" } else { "jpg" };
    let mime = if is_png { "image/png" } else { "image/jpeg" };

    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut img_idx = 0usize;

    for (_id, obj) in &doc.objects {
        let Ok(stream) = obj.as_stream() else {
            continue;
        };
        let is_image = stream
            .dict
            .get(b"Subtype")
            .ok()
            .and_then(|v| v.as_name().ok())
            == Some(b"Image");
        if !is_image {
            continue;
        }
        let filter = stream
            .dict
            .get(b"Filter")
            .ok()
            .and_then(|v| v.as_name().ok());
        if filter == Some(b"DCTDecode") {
            img_idx += 1;
            if is_png {
                if let Ok(dyn_img) = image::load_from_memory(&stream.content) {
                    let mut buf = Cursor::new(Vec::new());
                    if dyn_img.write_to(&mut buf, ImageFormat::Png).is_ok() {
                        files.push((format!("extracted-{img_idx:03}.png"), buf.into_inner()));
                    }
                }
            } else {
                files.push((format!("extracted-{img_idx:03}.jpg"), stream.content.clone()));
            }
        } else if let Ok(dyn_img) = image::load_from_memory(&stream.content) {
            img_idx += 1;
            let mut png_buf = Cursor::new(Vec::new());
            if dyn_img.write_to(&mut png_buf, ImageFormat::Png).is_ok() {
                let data = if is_png {
                    png_buf.into_inner()
                } else {
                    png_to_jpeg_bytes(&png_buf.into_inner(), quality)?
                };
                files.push((format!("extracted-{img_idx:03}.{ext}"), data));
            }
        }
    }

    if files.is_empty() {
        // Fallback to rendering pages if embedded images are raw uncompressed streams
        return pdf_to_images(pdf_bytes, format, 150.0, quality);
    }

    if files.len() == 1 {
        Ok(PdfToImagesOutput::SingleFile {
            bytes: files.into_iter().next().unwrap().1,
            ext,
            mime,
        })
    } else {
        Ok(PdfToImagesOutput::ZipArchive(zip_named_files(files)?))
    }
}

pub fn pdf_to_images(
    pdf_bytes: &[u8],
    format: &str,
    dpi: f32,
    quality: u8,
) -> Result<PdfToImagesOutput, AppError> {
    let pdf = Pdf::new(Arc::new(pdf_bytes.to_vec()))
        .map_err(|_| AppError::Pdf("Tidak dapat membaca PDF (mungkin terenkripsi atau rusak).".into()))?;
    let total = pdf.pages().len() as u32;
    if total == 0 {
        return Err(AppError::Pdf("Dokumen PDF kosong.".into()));
    }

    let is_png = format.eq_ignore_ascii_case("png");
    let ext = if is_png { "png" } else { "jpg" };
    let mime = if is_png { "image/png" } else { "image/jpeg" };

    let mut files = Vec::with_capacity(total as usize);
    for p in 1..=total {
        let (png, _, _) = render_pdf_page_png(pdf_bytes, p, None, Some(dpi), "")?;
        let data = if is_png {
            png
        } else {
            png_to_jpeg_bytes(&png, quality)?
        };
        files.push((format!("halaman-{p:03}.{ext}"), data));
    }

    if files.len() == 1 {
        Ok(PdfToImagesOutput::SingleFile {
            bytes: files.into_iter().next().unwrap().1,
            ext,
            mime,
        })
    } else {
        Ok(PdfToImagesOutput::ZipArchive(zip_named_files(files)?))
    }
}
