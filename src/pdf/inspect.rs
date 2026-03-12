use crate::error::AppError;
use crate::pdf::{get_page_mediabox, load_pdf_bytes, render_pdf_page_png};
use serde::Serialize;

#[derive(Serialize)]
pub struct PageDimension {
    pub page: u32,
    pub width: f32,
    pub height: f32,
}

#[derive(Serialize)]
pub struct InspectResult {
    pub filename: String,
    pub size: usize,
    pub page_count: u32,
    pub encrypted: bool,
    pub title: Option<String>,
    pub author: Option<String>,
    pub pages: Vec<PageDimension>,
}

pub fn inspect_pdf(
    filename: String,
    bytes: &[u8],
    password: Option<&str>,
) -> Result<InspectResult, AppError> {
    let mut doc = load_pdf_bytes(bytes)?;
    let was_encrypted = doc.is_encrypted();
    if was_encrypted {
        if let Some(pw) = password.filter(|s| !s.is_empty()) {
            doc.decrypt(pw)
                .map_err(|_| AppError::BadRequest("Password PDF tidak cocok.".into()))?;
        } else {
            return Ok(InspectResult {
                filename,
                size: bytes.len(),
                page_count: 0,
                encrypted: true,
                title: None,
                author: None,
                pages: vec![],
            });
        }
    }

    let page_map = doc.get_pages();
    let mut pages = Vec::with_capacity(page_map.len());
    for (num, oid) in &page_map {
        let (x0, y0, x1, y1) = get_page_mediabox(&doc, *oid);
        pages.push(PageDimension {
            page: *num,
            width: (x1 - x0).abs(),
            height: (y1 - y0).abs(),
        });
    }

    let (title, author) = doc
        .trailer
        .get(b"Info")
        .ok()
        .and_then(|o| o.as_reference().ok())
        .and_then(|id| doc.get_dictionary(id).ok())
        .map(|info| {
            let t = info
                .get(b"Title")
                .ok()
                .and_then(|o| lopdf::decode_text_string(o).ok());
            let a = info
                .get(b"Author")
                .ok()
                .and_then(|o| lopdf::decode_text_string(o).ok());
            (t, a)
        })
        .unwrap_or((None, None));

    Ok(InspectResult {
        filename,
        size: bytes.len(),
        page_count: pages.len() as u32,
        encrypted: false,
        title,
        author,
        pages,
    })
}

pub fn preview_page(
    bytes: &[u8],
    page: u32,
    width: u32,
    password: &str,
) -> Result<Vec<u8>, AppError> {
    let (png, _, _) = render_pdf_page_png(bytes, page, Some(width.clamp(80, 1600)), None, password)?;
    Ok(png)
}
