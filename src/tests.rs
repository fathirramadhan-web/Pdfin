use crate::pdf::annotate::{
    PageNumberOptions, WatermarkOptions, page_numbers_pdf, sign_pdf, watermark_pdf,
};
use crate::pdf::compress::compress_pdf;
use crate::pdf::images::{PdfToImagesOutput, images_to_pdf, pdf_to_images};
use crate::pdf::inspect::{inspect_pdf, preview_page};
use crate::pdf::merge::merge_pdfs;
use crate::pdf::office::{
    excel_to_pdf, html_or_markdown_to_pdf, pdf_to_excel, pdf_to_pptx, pdf_to_text, pdf_to_word,
    pptx_to_pdf, word_to_pdf,
};
use crate::pdf::organize::{PageOp, organize_pdf, repair_pdf, rotate_pdf};
use crate::pdf::security::{protect_pdf, unlock_pdf};
use crate::pdf::split::{SplitOutput, split_pdf};
use image::{ImageFormat, Rgba, RgbaImage};
use lopdf::Document;
use rust_xlsxwriter::Workbook;
use std::io::Cursor;

fn sample_pdf(title: &str) -> Vec<u8> {
    html_or_markdown_to_pdf(
        &format!("# {title}\n\nParagraf contoh 100   200   300\n\n- Poin pertama\n- Poin kedua"),
        "markdown",
        "a4",
    )
    .expect("sample_pdf should generate")
}

fn sample_png_bytes() -> Vec<u8> {
    let mut img = RgbaImage::new(64, 32);
    for y in 0..32 {
        for x in 0..64 {
            let alpha = if (x + y) % 2 == 0 { 255 } else { 128 };
            img.put_pixel(x, y, Rgba([229, 50, 45, alpha]));
        }
    }
    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, ImageFormat::Png).unwrap();
    buf.into_inner()
}

#[test]
fn test_core_pdf_operations() {
    let pdf1 = sample_pdf("Dokumen Satu");
    let pdf2 = sample_pdf("Dokumen Dua");

    // Inspect & preview
    let info = inspect_pdf("satu.pdf".into(), &pdf1, None).unwrap();
    assert_eq!(info.page_count, 1);
    assert!(!info.encrypted);

    let png = preview_page(&pdf1, 1, 240, "").unwrap();
    assert!(png.starts_with(b"\x89PNG"));

    // Merge
    let merged = merge_pdfs(vec![pdf1.clone(), pdf2.clone()]).unwrap();
    let merged_doc = Document::load_mem(&merged).unwrap();
    assert_eq!(merged_doc.get_pages().len(), 2);

    // Split all -> zip
    match split_pdf(&merged, "all", "all", 1, true).unwrap() {
        SplitOutput::ZipArchive(z) => assert!(!z.is_empty()),
        _ => panic!("Expected zip for split all"),
    }
    // Split range -> single pdf
    match split_pdf(&merged, "ranges", "2", 1, true).unwrap() {
        SplitOutput::SinglePdf(p) => {
            assert_eq!(Document::load_mem(&p).unwrap().get_pages().len(), 1);
        }
        _ => panic!("Expected single pdf"),
    }

    // Organize (reverse + duplicate + rotate)
    let org = organize_pdf(
        &merged,
        vec![
            PageOp { page: 2, rotation: 90 },
            PageOp { page: 1, rotation: 0 },
            PageOp { page: 1, rotation: 180 },
        ],
    )
    .unwrap();
    assert_eq!(Document::load_mem(&org).unwrap().get_pages().len(), 3);

    // Rotate & Repair
    let rot = rotate_pdf(&pdf1, 90, "all").unwrap();
    let rep = repair_pdf(&rot).unwrap();
    assert_eq!(Document::load_mem(&rep).unwrap().get_pages().len(), 1);

    // Compress
    let comp = compress_pdf(&merged, "recommended").unwrap();
    assert!(comp.compressed_size > 0);
}

#[test]
fn test_images_annotations_and_security() {
    let pdf = sample_pdf("Kontrak Kerja");
    let png = sample_png_bytes();

    // Images to PDF & PDF to JPG
    let img_pdf = images_to_pdf(vec![png.clone()], "a4", "auto", "small").unwrap();
    assert_eq!(Document::load_mem(&img_pdf).unwrap().get_pages().len(), 1);

    match pdf_to_images(&pdf, "jpg", 96.0, 80).unwrap() {
        PdfToImagesOutput::SingleFile { bytes, ext, .. } => {
            assert_eq!(ext, "jpg");
            assert!(bytes.starts_with(&[0xFF, 0xD8]));
        }
        _ => panic!("Expected single jpg for 1-page PDF"),
    }

    // Watermark, Page Numbers, Sign
    let wm = watermark_pdf(
        &pdf,
        WatermarkOptions {
            kind: "text".into(),
            text: "RAHASIA".into(),
            font_size: 42.0,
            color: "#e5322d".into(),
            opacity: 0.3,
            rotation: -35.0,
            position: "center".into(),
            pages: "all".into(),
            layer: "over".into(),
            font_style: "bold".into(),
            image_bytes: None,
        },
    )
    .unwrap();

    let numbered = page_numbers_pdf(
        &wm,
        PageNumberOptions {
            position: "bottom-center".into(),
            format: "page_of".into(),
            start_number: 1,
            font_size: 11.0,
            color: "#111827".into(),
            skip_first: false,
            font_style: "regular".into(),
            v_adj: 0.0,
            h_adj: 0.0,
        },
    )
    .unwrap();

    let signed = sign_pdf(&numbered, &png, 1, 0.5, 0.7, 0.25, 0.1).unwrap();
    assert_eq!(Document::load_mem(&signed).unwrap().get_pages().len(), 1);

    // Protect & Unlock
    let protected = protect_pdf(&signed, "rahasia123", "owner123").unwrap();
    let locked_info = inspect_pdf("locked.pdf".into(), &protected, None).unwrap();
    assert!(locked_info.encrypted);

    assert!(unlock_pdf(&protected, "salah").is_err());
    let unlocked = unlock_pdf(&protected, "rahasia123").unwrap();
    let unlocked_info = inspect_pdf("unlocked.pdf".into(), &unlocked, None).unwrap();
    assert!(!unlocked_info.encrypted);
    assert_eq!(unlocked_info.page_count, 1);
}

#[test]
fn test_office_roundtrips() {
    let pdf = sample_pdf("Laporan Keuangan");

    // PDF -> Text
    let txt = pdf_to_text(&pdf).unwrap();
    let txt_str = String::from_utf8_lossy(&txt);
    assert!(txt_str.contains("Laporan Keuangan"));

    // PDF -> Word -> PDF
    let docx = pdf_to_word(&pdf).unwrap();
    let pdf_from_docx = word_to_pdf(&docx).unwrap();
    assert!(Document::load_mem(&pdf_from_docx).unwrap().get_pages().len() >= 1);

    // PDF -> Excel, and Excel -> PDF
    let xlsx_from_pdf = pdf_to_excel(&pdf).unwrap();
    assert!(!xlsx_from_pdf.is_empty());

    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.write_string(0, 0, "Produk").unwrap();
    ws.write_string(0, 1, "Harga").unwrap();
    ws.write_string(1, 0, "Pdfin Pro").unwrap();
    ws.write_number(1, 1, 99000.0).unwrap();
    let xlsx_bytes = wb.save_to_buffer().unwrap();
    let pdf_from_xlsx = excel_to_pdf(&xlsx_bytes, "landscape").unwrap();
    assert_eq!(Document::load_mem(&pdf_from_xlsx).unwrap().get_pages().len(), 1);

    // PDF -> PPTX -> PDF
    let pptx = pdf_to_pptx(&pdf, 96.0).unwrap();
    let pdf_from_pptx = pptx_to_pdf(&pptx).unwrap();
    assert_eq!(Document::load_mem(&pdf_from_pptx).unwrap().get_pages().len(), 1);

    // HTML -> PDF
    let html_pdf = html_or_markdown_to_pdf(
        "<h1>Judul</h1><p>Halo <b>dunia</b>!</p><ul><li>Item 1</li></ul>",
        "html",
        "letter",
    )
    .unwrap();
    assert_eq!(Document::load_mem(&html_pdf).unwrap().get_pages().len(), 1);
}

#[test]
fn test_cloned_advanced_and_image_tools() {
    use crate::pdf::advanced::{
        PdfEditOp, create_pdf_template, crop_pdf, edit_pdf, ocr_pdf, pdf_to_pdfa, search_pdf_text,
    };
    use crate::pdf::imgtools::{
        ImageBatchOutput, compress_images, convert_images_format, resize_images,
    };

    let pdf = sample_pdf("Dokumen Lanjutan");
    let cropped = crop_pdf(&pdf, 0.1, 0.1, 0.9, 0.9, 1, true).unwrap();
    assert_eq!(Document::load_mem(&cropped).unwrap().get_pages().len(), 1);

    let edited = edit_pdf(
        &pdf,
        vec![
            PdfEditOp::Text {
                page: 1,
                x_norm: 0.2,
                y_norm: 0.3,
                text: "Catatan Baru".into(),
                font_size: 14.0,
                color: "#e5322d".into(),
                bold: true,
            },
            PdfEditOp::Rect {
                page: 1,
                x_norm: 0.1,
                y_norm: 0.5,
                w_norm: 0.3,
                h_norm: 0.08,
                fill_color: "#fde047".into(),
                opacity: 0.4,
                stroke_only: false,
            },
            PdfEditOp::Ink {
                page: 1,
                points: vec![[0.1, 0.7], [0.3, 0.75], [0.5, 0.7]],
                color: "#2563eb".into(),
                stroke_width: 2.5,
            },
        ],
    )
    .unwrap();
    assert_eq!(Document::load_mem(&edited).unwrap().get_pages().len(), 1);

    let pdfa = pdf_to_pdfa(&pdf, "2b", true).unwrap();
    assert_eq!(Document::load_mem(&pdfa).unwrap().get_pages().len(), 1);

    let (ocr_bytes, ocr_pages, _) = ocr_pdf(&pdf, "eng,ind", true).unwrap();
    assert_eq!(ocr_pages, 1);
    assert_eq!(Document::load_mem(&ocr_bytes).unwrap().get_pages().len(), 1);

    let tpl = create_pdf_template("lined", "a4", 2, "#94a3b8").unwrap();
    assert_eq!(Document::load_mem(&tpl).unwrap().get_pages().len(), 2);

    let matches = search_pdf_text(&pdf, "Dokumen").unwrap();
    assert!(!matches.is_empty());

    let png = sample_png_bytes();
    match compress_images(vec![("test.png".into(), png.clone())], "recommended").unwrap() {
        ImageBatchOutput::Single { bytes, .. } => assert!(!bytes.is_empty()),
        _ => panic!("Expected single compressed image"),
    }
    match resize_images(
        vec![("test.png".into(), png.clone())],
        "pixels",
        32,
        16,
        100.0,
        true,
    )
    .unwrap()
    {
        ImageBatchOutput::Single { bytes, .. } => {
            let decoded = image::load_from_memory(&bytes).unwrap();
            assert_eq!(decoded.width(), 32);
        }
        _ => panic!("Expected single resized image"),
    }
    match convert_images_format(vec![("test.png".into(), png)], "jpg", 85).unwrap() {
        ImageBatchOutput::Single { bytes, mime, .. } => {
            assert_eq!(mime, "image/jpeg");
            assert!(bytes.starts_with(&[0xFF, 0xD8]));
        }
        _ => panic!("Expected single jpg"),
    }
}
