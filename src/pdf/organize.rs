use crate::error::AppError;
use crate::pdf::split::build_page_tree_from_ids;
use crate::pdf::{load_pdf_bytes, parse_page_spec, save_pdf_bytes};
use lopdf::{Object, ObjectId, dictionary};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct PageOp {
    pub page: u32,
    #[serde(default)]
    pub rotation: i64,
}

fn get_existing_rotation(doc: &lopdf::Document, page_id: ObjectId) -> i64 {
    doc.get_dictionary(page_id)
        .ok()
        .and_then(|d| d.get(b"Rotate").ok())
        .and_then(|o| o.as_i64().ok())
        .unwrap_or(0)
}

pub fn organize_pdf(bytes: &[u8], ops: Vec<PageOp>) -> Result<Vec<u8>, AppError> {
    if ops.is_empty() {
        return Err(AppError::BadRequest("Daftar halaman tidak boleh kosong.".into()));
    }
    let mut doc = load_pdf_bytes(bytes)?;
    if doc.is_encrypted() {
        return Err(AppError::BadRequest("PDF terenkripsi. Buka kunci terlebih dahulu.".into()));
    }

    let orig_pages = doc.get_pages();
    let mut new_page_ids: Vec<ObjectId> = Vec::with_capacity(ops.len());

    for op in ops {
        if op.page == 0 {
            let blank_stream = lopdf::Stream::new(lopdf::Dictionary::new(), Vec::new());
            let cid = doc.add_object(blank_stream);
            let blank_id = doc.add_object(dictionary! {
                "Type" => "Page",
                "MediaBox" => vec![0.into(), 0.into(), 595.28_f32.into(), 841.89_f32.into()],
                "Contents" => cid,
            });
            new_page_ids.push(blank_id);
            continue;
        }
        let src_id = *orig_pages
            .get(&op.page)
            .ok_or_else(|| AppError::BadRequest(format!("Halaman {} tidak ditemukan.", op.page)))?;

        // Clone page dictionary as a new object so duplicates work independently
        let mut dict = doc.get_dictionary(src_id)?.clone();
        let rot = ((get_existing_rotation(&doc, src_id) + op.rotation) % 360 + 360) % 360;
        if rot != 0 {
            dict.set("Rotate", rot);
        } else {
            dict.remove(b"Rotate");
        }
        let cloned_id = doc.add_object(Object::Dictionary(dict));
        new_page_ids.push(cloned_id);
    }

    build_page_tree_from_ids(&mut doc, new_page_ids)?;
    doc.prune_objects();
    doc.compress();
    save_pdf_bytes(&mut doc)
}

pub fn rotate_pdf(bytes: &[u8], angle: i64, pages_spec: &str) -> Result<Vec<u8>, AppError> {
    let mut doc = load_pdf_bytes(bytes)?;
    if doc.is_encrypted() {
        return Err(AppError::BadRequest("PDF terenkripsi. Buka kunci terlebih dahulu.".into()));
    }
    let pages = doc.get_pages();
    let total = pages.len() as u32;
    let targets = parse_page_spec(pages_spec, total)?;

    for pnum in targets {
        if let Some(&pid) = pages.get(&pnum) {
            let cur = get_existing_rotation(&doc, pid);
            let next = ((cur + angle) % 360 + 360) % 360;
            doc.get_dictionary_mut(pid)?.set("Rotate", next);
        }
    }

    save_pdf_bytes(&mut doc)
}

pub fn repair_pdf(bytes: &[u8]) -> Result<Vec<u8>, AppError> {
    let mut doc = load_pdf_bytes(bytes)?;
    doc.prune_objects();
    doc.delete_zero_length_streams();
    doc.renumber_objects();
    doc.compress();
    save_pdf_bytes(&mut doc)
}
