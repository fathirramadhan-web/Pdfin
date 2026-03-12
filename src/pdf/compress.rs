use crate::error::AppError;
use crate::pdf::{load_pdf_bytes, save_pdf_bytes};
use flate2::Compression;
use flate2::write::ZlibEncoder;
use image::imageops::FilterType;
use image::ImageReader;
use lopdf::Object;
use std::io::{Cursor, Write};

pub struct CompressReport {
    pub bytes: Vec<u8>,
    pub original_size: usize,
    pub compressed_size: usize,
}

pub fn compress_pdf(bytes: &[u8], level: &str) -> Result<CompressReport, AppError> {
    let original_size = bytes.len();
    let mut doc = load_pdf_bytes(bytes)?;
    if doc.is_encrypted() {
        return Err(AppError::BadRequest(
            "PDF terenkripsi tidak dapat dikompres langsung. Buka kunci terlebih dahulu.".into(),
        ));
    }

    doc.prune_objects();
    doc.delete_zero_length_streams();

    let (jpeg_quality, max_dim): (Option<u8>, Option<u32>) = match level {
        "extreme" => (Some(45), Some(1100)),
        "recommended" => (Some(72), Some(1650)),
        _ => (None, None), // "low"
    };

    if let (Some(quality), Some(max_side)) = (jpeg_quality, max_dim) {
        let ids: Vec<_> = doc.objects.keys().copied().collect();
        for id in ids {
            let is_image = doc
                .get_object(id)
                .ok()
                .and_then(|o| o.as_stream().ok())
                .is_some_and(|s| {
                    s.dict
                        .get(b"Subtype")
                        .ok()
                        .and_then(|v| v.as_name().ok())
                        == Some(b"Image")
                });
            if !is_image {
                continue;
            }
            if let Ok(Object::Stream(stream)) = doc.get_object_mut(id) {
                let is_dct = stream
                    .dict
                    .get(b"Filter")
                    .ok()
                    .and_then(|v| v.as_name().ok())
                    == Some(b"DCTDecode");
                if !is_dct {
                    continue;
                }
                // Re-encode embedded JPEG at lower quality/resolution if it actually reduces size
                if let Ok(reader) = ImageReader::new(Cursor::new(&stream.content)).with_guessed_format() {
                    if let Ok(img) = reader.decode() {
                        let (w, h) = (img.width(), img.height());
                        let resized = if w.max(h) > max_side {
                            img.resize(max_side, max_side, FilterType::Triangle)
                        } else {
                            img
                        };
                        let rgb = resized.to_rgb8();
                        let mut encoded = Vec::new();
                        let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut encoded, quality);
                        if enc.encode_image(&rgb).is_ok() && encoded.len() < stream.content.len() {
                            stream.dict.set("Width", rgb.width() as i64);
                            stream.dict.set("Height", rgb.height() as i64);
                            stream.dict.set("ColorSpace", "DeviceRGB");
                            stream.dict.set("BitsPerComponent", 8);
                            stream.dict.set("Filter", "DCTDecode");
                            stream.dict.set("Length", encoded.len() as i64);
                            stream.content = encoded;
                        }
                    }
                }
            }
        }
    }

    // Recompress all non-image / flate-able streams at level 9
    let ids: Vec<_> = doc.objects.keys().copied().collect();
    for id in ids {
        if let Ok(Object::Stream(stream)) = doc.get_object_mut(id) {
            let has_filter = stream.dict.get(b"Filter").is_ok();
            let is_flate = stream
                .dict
                .get(b"Filter")
                .ok()
                .and_then(|v| v.as_name().ok())
                == Some(b"FlateDecode");
            if !has_filter && !stream.content.is_empty() {
                let mut enc = ZlibEncoder::new(Vec::new(), Compression::best());
                if enc.write_all(&stream.content).is_ok() {
                    if let Ok(compressed) = enc.finish() {
                        if compressed.len() < stream.content.len() {
                            stream.dict.set("Filter", "FlateDecode");
                            stream.dict.set("Length", compressed.len() as i64);
                            stream.content = compressed;
                        }
                    }
                }
            } else if is_flate && stream.decompress().is_ok() {
                let mut enc = ZlibEncoder::new(Vec::new(), Compression::best());
                if enc.write_all(&stream.content).is_ok() {
                    if let Ok(compressed) = enc.finish() {
                        stream.dict.set("Filter", "FlateDecode");
                        stream.dict.set("Length", compressed.len() as i64);
                        stream.content = compressed;
                    }
                }
            }
        }
    }

    doc.compress();
    let out = save_pdf_bytes(&mut doc)?;
    let compressed_size = out.len();
    Ok(CompressReport {
        bytes: out,
        original_size,
        compressed_size,
    })
}
