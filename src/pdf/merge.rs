use crate::error::AppError;
use crate::pdf::{load_pdf_bytes, save_pdf_bytes};
use lopdf::{Document, Object, ObjectId, dictionary};
use std::collections::{BTreeMap, BTreeSet};

pub fn merge_pdfs(inputs: Vec<Vec<u8>>) -> Result<Vec<u8>, AppError> {
    if inputs.len() < 2 {
        return Err(AppError::BadRequest(
            "Minimal dibutuhkan 2 file PDF untuk digabungkan.".into(),
        ));
    }

    let mut max_id: u32 = 1;
    let mut merged_pages: Vec<(ObjectId, Object)> = Vec::new();
    let mut page_id_set: BTreeSet<ObjectId> = BTreeSet::new();
    let mut merged_objects: BTreeMap<ObjectId, Object> = BTreeMap::new();

    for bytes in inputs {
        let mut doc = load_pdf_bytes(&bytes)?;
        if doc.is_encrypted() {
            return Err(AppError::BadRequest(
                "Salah satu PDF terenkripsi. Buka kunci terlebih dahulu dengan alat Unlock PDF.".into(),
            ));
        }

        doc.renumber_objects_with(max_id);
        max_id = doc.max_id + 1;

        let pages = doc.get_pages(); // BTreeMap<u32, ObjectId> ordered by 1-based page number
        for pid in pages.values() {
            if let Ok(obj) = doc.get_object(*pid) {
                merged_pages.push((*pid, obj.clone()));
                page_id_set.insert(*pid);
            }
        }
        for (oid, obj) in doc.objects {
            if !page_id_set.contains(&oid) {
                merged_objects.insert(oid, obj);
            }
        }
    }

    let mut out = Document::with_version("1.5");
    out.objects = merged_objects;
    out.max_id = max_id;

    let pages_id = out.new_object_id();
    let mut kids: Vec<Object> = Vec::with_capacity(merged_pages.len());

    for (pid, mut obj) in merged_pages {
        if let Object::Dictionary(ref mut dict) = obj {
            dict.set("Parent", pages_id);
        }
        out.objects.insert(pid, obj);
        kids.push(pid.into());
    }

    out.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kids.clone(),
            "Count" => kids.len() as i64,
        }),
    );

    let catalog_id = out.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    out.trailer.set("Root", catalog_id);
    out.prune_objects();

    save_pdf_bytes(&mut out)
}
