use crate::error::AppError;
use crate::pdf::zip_named_files;
use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageFormat, Rgba};
use std::io::Cursor;

pub enum ImageBatchOutput {
    Single {
        bytes: Vec<u8>,
        filename: String,
        mime: &'static str,
        orig_size: usize,
        new_size: usize,
    },
    Zip {
        bytes: Vec<u8>,
        filename: String,
        orig_size: usize,
        new_size: usize,
    },
}

fn stem_of(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or("image");
    match base.rsplit_once('.') {
        Some((s, _)) if !s.is_empty() => s.to_string(),
        _ => base.to_string(),
    }
}

fn flatten_rgb(img: &DynamicImage) -> image::RgbImage {
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut rgb = image::RgbImage::new(w, h);
    for (x, y, p) in rgba.enumerate_pixels() {
        let a = p.0[3] as f32 / 255.0;
        let inv = 1.0 - a;
        let r = (p.0[0] as f32 * a + 255.0 * inv).round() as u8;
        let g = (p.0[1] as f32 * a + 255.0 * inv).round() as u8;
        let b = (p.0[2] as f32 * a + 255.0 * inv).round() as u8;
        rgb.put_pixel(x, y, image::Rgb([r, g, b]));
    }
    rgb
}

fn encode_jpeg(img: &DynamicImage, quality: u8) -> Result<Vec<u8>, AppError> {
    let rgb = flatten_rgb(img);
    let mut out = Vec::new();
    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality.clamp(10, 100));
    enc.encode_image(&rgb)?;
    Ok(out)
}

fn encode_format(img: &DynamicImage, fmt: ImageFormat, quality: u8) -> Result<Vec<u8>, AppError> {
    if fmt == ImageFormat::Jpeg {
        return encode_jpeg(img, quality);
    }
    let mut buf = Cursor::new(Vec::new());
    if fmt == ImageFormat::Bmp {
        DynamicImage::ImageRgb8(flatten_rgb(img)).write_to(&mut buf, fmt)?;
    } else {
        img.write_to(&mut buf, fmt)?;
    }
    Ok(buf.into_inner())
}

pub fn compress_images(
    files: Vec<(String, Vec<u8>)>,
    level: &str,
) -> Result<ImageBatchOutput, AppError> {
    if files.is_empty() {
        return Err(AppError::BadRequest("Pilih minimal 1 gambar.".into()));
    }
    let (quality, max_side): (u8, Option<u32>) = match level {
        "extreme" => (45, Some(1400)),
        "low" => (88, None),
        _ => (72, Some(2200)),
    };

    let orig_size: usize = files.iter().map(|(_, b)| b.len()).sum();
    let mut items = Vec::with_capacity(files.len());
    let mut total_out = 0usize;

    for (name, bytes) in files {
        let mut img = image::load_from_memory(&bytes)?;
        if let Some(m) = max_side {
            if img.width().max(img.height()) > m {
                img = img.resize(m, m, FilterType::Triangle);
            }
        }
        let detected = image::guess_format(&bytes).unwrap_or(ImageFormat::Jpeg);
        let (encoded, ext, mime) = match detected {
            ImageFormat::Png if level == "low" => {
                (encode_format(&img, ImageFormat::Png, quality)?, "png", "image/png")
            }
            ImageFormat::WebP => {
                (encode_format(&img, ImageFormat::WebP, quality)?, "webp", "image/webp")
            }
            _ => (encode_jpeg(&img, quality)?, "jpg", "image/jpeg"),
        };
        let final_bytes = if encoded.len() < bytes.len() || level != "low" {
            encoded
        } else {
            bytes
        };
        total_out += final_bytes.len();
        items.push((format!("{}-compressed.{ext}", stem_of(&name)), final_bytes, mime));
    }

    if items.len() == 1 {
        let (filename, bytes, mime) = items.into_iter().next().unwrap();
        Ok(ImageBatchOutput::Single {
            bytes,
            filename,
            mime,
            orig_size,
            new_size: total_out,
        })
    } else {
        let zip_bytes = zip_named_files(items.into_iter().map(|(n, b, _)| (n, b)).collect())?;
        let new_size = zip_bytes.len();
        Ok(ImageBatchOutput::Zip {
            bytes: zip_bytes,
            filename: "pdfin-compressed-images.zip".into(),
            orig_size,
            new_size,
        })
    }
}

pub fn resize_images(
    files: Vec<(String, Vec<u8>)>,
    mode: &str,
    target_w: u32,
    target_h: u32,
    percent: f32,
    keep_aspect: bool,
) -> Result<ImageBatchOutput, AppError> {
    if files.is_empty() {
        return Err(AppError::BadRequest("Pilih minimal 1 gambar.".into()));
    }
    let orig_size: usize = files.iter().map(|(_, b)| b.len()).sum();
    let mut items = Vec::with_capacity(files.len());
    let mut total_out = 0usize;

    for (name, bytes) in files {
        let img = image::load_from_memory(&bytes)?;
        let (cw, ch) = img.dimensions();
        let (nw, nh) = if mode == "percent" {
            let scale = (percent / 100.0).clamp(0.05, 4.0);
            (
                ((cw as f32 * scale).round() as u32).max(1),
                ((ch as f32 * scale).round() as u32).max(1),
            )
        } else if keep_aspect {
            let w = target_w.max(1);
            let h = target_h.max(1);
            if target_w > 0 && target_h == 0 {
                (w, ((ch as f32 * (w as f32 / cw.max(1) as f32)).round() as u32).max(1))
            } else if target_h > 0 && target_w == 0 {
                (((cw as f32 * (h as f32 / ch.max(1) as f32)).round() as u32).max(1), h)
            } else {
                let ratio = (w as f32 / cw.max(1) as f32).min(h as f32 / ch.max(1) as f32);
                (
                    ((cw as f32 * ratio).round() as u32).max(1),
                    ((ch as f32 * ratio).round() as u32).max(1),
                )
            }
        } else {
            (target_w.clamp(1, 10000), target_h.clamp(1, 10000))
        };

        let resized = img.resize_exact(nw, nh, FilterType::Lanczos3);
        let detected = image::guess_format(&bytes).unwrap_or(ImageFormat::Png);
        let (ext, mime, fmt) = match detected {
            ImageFormat::Jpeg => ("jpg", "image/jpeg", ImageFormat::Jpeg),
            ImageFormat::WebP => ("webp", "image/webp", ImageFormat::WebP),
            _ => ("png", "image/png", ImageFormat::Png),
        };
        let encoded = encode_format(&resized, fmt, 90)?;
        total_out += encoded.len();
        items.push((format!("{}-{}x{}.{ext}", stem_of(&name), nw, nh), encoded, mime));
    }

    if items.len() == 1 {
        let (filename, bytes, mime) = items.into_iter().next().unwrap();
        Ok(ImageBatchOutput::Single {
            bytes,
            filename,
            mime,
            orig_size,
            new_size: total_out,
        })
    } else {
        let zip_bytes = zip_named_files(items.into_iter().map(|(n, b, _)| (n, b)).collect())?;
        let new_size = zip_bytes.len();
        Ok(ImageBatchOutput::Zip {
            bytes: zip_bytes,
            filename: "pdfin-resized-images.zip".into(),
            orig_size,
            new_size,
        })
    }
}

pub fn convert_images_format(
    files: Vec<(String, Vec<u8>)>,
    target_fmt: &str,
    quality: u8,
) -> Result<ImageBatchOutput, AppError> {
    if files.is_empty() {
        return Err(AppError::BadRequest("Pilih minimal 1 gambar.".into()));
    }
    let (fmt, ext, mime) = match target_fmt.to_ascii_lowercase().as_str() {
        "png" => (ImageFormat::Png, "png", "image/png"),
        "webp" => (ImageFormat::WebP, "webp", "image/webp"),
        "bmp" => (ImageFormat::Bmp, "bmp", "image/bmp"),
        _ => (ImageFormat::Jpeg, "jpg", "image/jpeg"),
    };

    let orig_size: usize = files.iter().map(|(_, b)| b.len()).sum();
    let mut items = Vec::with_capacity(files.len());
    let mut total_out = 0usize;

    for (name, bytes) in files {
        let img = image::load_from_memory(&bytes)?;
        let encoded = encode_format(&img, fmt, quality)?;
        total_out += encoded.len();
        items.push((format!("{}.{ext}", stem_of(&name)), encoded, mime));
    }

    if items.len() == 1 {
        let (filename, bytes, mime) = items.into_iter().next().unwrap();
        Ok(ImageBatchOutput::Single {
            bytes,
            filename,
            mime,
            orig_size,
            new_size: total_out,
        })
    } else {
        let zip_bytes = zip_named_files(items.into_iter().map(|(n, b, _)| (n, b)).collect())?;
        let new_size = zip_bytes.len();
        Ok(ImageBatchOutput::Zip {
            bytes: zip_bytes,
            filename: format!("pdfin-images-{ext}.zip"),
            orig_size,
            new_size,
        })
    }
}

#[allow(dead_code)]
fn _keep_rgba_ref(_: Rgba<u8>) {}
