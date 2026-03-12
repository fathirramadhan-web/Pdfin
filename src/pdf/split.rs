use crate::error::AppError;
use crate::pdf::{load_pdf_bytes, parse_page_spec, save_pdf_bytes, zip_named_files};
use lopdf::{Document, Object, ObjectId, dictionary};

pub enum SplitOutput {
    SinglePdf(Vec<u8>),
    ZipArchive(Vec<u8>),
}

pub fn extract_pages_subset(source: &Document, keep_pages_1based: &[u32]) -> Result<Vec<u8>, AppError> {
    let mut doc = source.clone();
    let total = doc.get_pages().len() as u32;
    let delete_list: Vec<u32> = (1..=total)
        .filter(|p| !keep_pages_1based.contains(p))
        .collect();
    if !delete_list.is_empty() {
        doc.delete_pages(&delete_list);
    }

    // Reorder kids in exact order requested
    let current_pages = doc.get_pages();
    let ordered_ids: Vec<ObjectId> = keep_pages_1based
        .iter()
        .enumerate()
        .filter_map(|(idx, _)| current_pages.get(&((idx + 1) as u32)).copied())
        .collect();

    if !ordered_ids.is_empty() {
        if let Some(pages_id) = find_root_pages_id(&doc) {
            if let Ok(pages_dict) = doc.get_dictionary_mut(pages_id) {
                pages_dict.set(
                    "Kids",
                    ordered_ids.iter().map(|id| Object::Reference(*id)).collect::<Vec<_>>(),
                );
                pages_dict.set("Count", ordered_ids.len() as i64);
            }
        }
    }

    doc.prune_objects();
    doc.compress();
    save_pdf_bytes(&mut doc)
}

pub fn find_root_pages_id(doc: &Document) -> Option<ObjectId> {
    let catalog_id = doc.trailer.get(b"Root").ok()?.as_reference().ok()?;
    let catalog = doc.get_dictionary(catalog_id).ok()?;
    catalog.get(b"Pages").ok()?.as_reference().ok()
}

pub fn split_pdf(
    bytes: &[u8],
    mode: &str,
    ranges: &str,
    every_n: u32,
    merge_ranges: bool,
) -> Result<SplitOutput, AppError> {
    let doc = load_pdf_bytes(bytes)?;
    if doc.is_encrypted() {
        return Err(AppError::BadRequest(
            "PDF terenkripsi. Gunakan Unlock PDF terlebih dahulu.".into(),
        ));
    }

    let total = doc.get_pages().len() as u32;
    if total == 0 {
        return Err(AppError::Pdf("Dokumen PDF tidak memiliki halaman.".into()));
    }

    match mode {
        "delete" => {
            let to_delete = parse_page_spec(ranges, total)?;
            let keep: Vec<u32> = (1..=total).filter(|p| !to_delete.contains(p)).collect();
            if keep.is_empty() {
                return Err(AppError::BadRequest(
                    "Tidak dapat menghapus semua halaman. Minimal harus tersisa 1 halaman.".into(),
                ));
            }
            let pdf = extract_pages_subset(&doc, &keep)?;
            Ok(SplitOutput::SinglePdf(pdf))
        }
        "all" => {
            let mut items = Vec::with_capacity(total as usize);
            for p in 1..=total {
                let pdf = extract_pages_subset(&doc, &[p])?;
                items.push((format!("halaman-{p:03}.pdf"), pdf));
            }
            Ok(SplitOutput::ZipArchive(zip_named_files(items)?))
        }
        "every" => {
            let step = every_n.max(1);
            let mut items = Vec::new();
            let mut start = 1;
            let mut part = 1;
            while start <= total {
                let end = (start + step - 1).min(total);
                let subset: Vec<u32> = (start..=end).collect();
                let pdf = extract_pages_subset(&doc, &subset)?;
                items.push((format!("bagian-{part:02}_hal-{start}-{end}.pdf"), pdf));
                start = end + 1;
                part += 1;
            }
            if items.len() == 1 {
                Ok(SplitOutput::SinglePdf(items.into_iter().next().unwrap().1))
            } else {
                Ok(SplitOutput::ZipArchive(zip_named_files(items)?))
            }
        }
        _ => {
            if merge_ranges {
                let pages = parse_page_spec(ranges, total)?;
                let pdf = extract_pages_subset(&doc, &pages)?;
                Ok(SplitOutput::SinglePdf(pdf))
            } else {
                let parts: Vec<&str> = ranges
                    .split(',')
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .collect();
                if parts.is_empty() {
                    return Err(AppError::BadRequest("Masukkan rentang halaman.".into()));
                }
                let mut items = Vec::new();
                for (i, part) in parts.iter().enumerate() {
                    let pages = parse_page_spec(part, total)?;
                    let pdf = extract_pages_subset(&doc, &pages)?;
                    items.push((format!("potongan-{:02}_{}.pdf", i + 1, part), pdf));
                }
                if items.len() == 1 {
                    Ok(SplitOutput::SinglePdf(items.into_iter().next().unwrap().1))
                } else {
                    Ok(SplitOutput::ZipArchive(zip_named_files(items)?))
                }
            }
        }
    }
}

pub fn build_page_tree_from_ids(doc: &mut Document, page_ids: Vec<ObjectId>) -> Result<(), AppError> {
    let pages_id = doc.new_object_id();
    for &pid in &page_ids {
        if let Ok(dict) = doc.get_dictionary_mut(pid) {
            dict.set("Parent", pages_id);
        }
    }
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => page_ids.iter().map(|id| Object::Reference(*id)).collect::<Vec<_>>(),
            "Count" => page_ids.len() as i64,
        }),
    );
    let catalog_id = doc
        .trailer
        .get(b"Root")
        .ok()
        .and_then(|o| o.as_reference().ok())
        .unwrap_or_else(|| {
            let cid = doc.add_object(dictionary! {
                "Type" => "Catalog",
                "Pages" => pages_id,
            });
            doc.trailer.set("Root", cid);
            cid
        });
    if let Ok(cat) = doc.get_dictionary_mut(catalog_id) {
        cat.set("Pages", pages_id);
    }
    Ok(())
}
