use crate::error::AppError;
use crate::pdf::{
    PageConfig, PdfDocBlock, load_pdf_bytes, make_simple_pdf_from_blocks, render_pdf_page_png,
};
use calamine::{Data, Reader, open_workbook_auto_from_rs};
use docx_rs::{BreakType, Docx, Paragraph, Run};
use hayro::hayro_syntax::Pdf;
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use quick_xml::Reader as XmlReader;
use quick_xml::events::Event as XmlEvent;
use rust_xlsxwriter::Workbook;
use std::io::{Cursor, Read, Write};
use std::sync::Arc;
use zip::ZipArchive;

fn extract_pages_text(pdf_bytes: &[u8]) -> Result<Vec<(u32, String)>, AppError> {
    let doc = load_pdf_bytes(pdf_bytes)?;
    if doc.is_encrypted() {
        return Err(AppError::BadRequest(
            "PDF terenkripsi. Buka kunci terlebih dahulu dengan alat Unlock PDF.".into(),
        ));
    }
    let pages = doc.get_pages();
    let mut out = Vec::with_capacity(pages.len());
    for page_num in pages.keys() {
        let text = doc.extract_text(&[*page_num]).unwrap_or_default();
        out.push((*page_num, text));
    }
    Ok(out)
}

pub fn pdf_to_text(pdf_bytes: &[u8]) -> Result<Vec<u8>, AppError> {
    let pages = extract_pages_text(pdf_bytes)?;
    let mut out = String::new();
    for (p, text) in pages {
        out.push_str(&format!("=== Halaman {p} ===\n"));
        out.push_str(text.trim());
        out.push_str("\n\n");
    }
    Ok(out.into_bytes())
}

pub fn pdf_to_word(pdf_bytes: &[u8]) -> Result<Vec<u8>, AppError> {
    let pages = extract_pages_text(pdf_bytes)?;
    let total = pages.len();
    let mut docx = Docx::new();

    for (idx, (pnum, text)) in pages.into_iter().enumerate() {
        if text.trim().is_empty() {
            docx = docx.add_paragraph(
                Paragraph::new().add_run(Run::new().add_text(format!("[Halaman {pnum} - tanpa teks terekstrak]"))),
            );
        } else {
            for line in text.lines() {
                let clean = line.trim_end();
                if clean.is_empty() {
                    docx = docx.add_paragraph(Paragraph::new());
                } else {
                    docx = docx.add_paragraph(Paragraph::new().add_run(Run::new().add_text(clean)));
                }
            }
        }
        if idx + 1 < total {
            docx = docx.add_paragraph(
                Paragraph::new().add_run(Run::new().add_break(BreakType::Page)),
            );
        }
    }

    let mut buf = Cursor::new(Vec::new());
    docx.build()
        .pack(&mut buf)
        .map_err(|e| AppError::Process(format!("Gagal membuat file Word: {e}")))?;
    Ok(buf.into_inner())
}

pub fn word_to_pdf(docx_bytes: &[u8]) -> Result<Vec<u8>, AppError> {
    let mut archive = ZipArchive::new(Cursor::new(docx_bytes))
        .map_err(|_| AppError::BadRequest("File .docx tidak valid.".into()))?;
    let mut doc_xml = String::new();
    {
        let mut entry = archive
            .by_name("word/document.xml")
            .map_err(|_| AppError::BadRequest("Isi dokumen Word (word/document.xml) tidak ditemukan.".into()))?;
        entry.read_to_string(&mut doc_xml)?;
    }

    let mut blocks = Vec::new();
    let mut reader = XmlReader::from_str(&doc_xml);
    reader.config_mut().trim_text(false);

    let mut in_p = false;
    let mut in_t = false;
    let mut in_tbl = false;
    let mut in_tr = false;
    let mut in_tc = false;
    let mut cur_p_text = String::new();
    let mut cur_p_style = String::new();
    let mut cur_row: Vec<String> = Vec::new();
    let mut cur_cell = String::new();
    let mut is_first_tbl_row = true;

    loop {
        match reader.read_event() {
            Ok(XmlEvent::Start(e)) => {
                let name = local_xml_name(e.name().as_ref());
                match name.as_str() {
                    "tbl" => {
                        in_tbl = true;
                        is_first_tbl_row = true;
                    }
                    "tr" if in_tbl => {
                        in_tr = true;
                        cur_row.clear();
                    }
                    "tc" if in_tr => {
                        in_tc = true;
                        cur_cell.clear();
                    }
                    "p" => {
                        in_p = true;
                        cur_p_text.clear();
                        cur_p_style.clear();
                    }
                    "t" if in_p => in_t = true,
                    "pStyle" if in_p => {
                        for attr in e.attributes().flatten() {
                            if local_xml_name(attr.key.as_ref()) == "val" {
                                cur_p_style = String::from_utf8_lossy(&attr.value).to_string();
                            }
                        }
                    }
                    _ => {}
                }
            }
            Ok(XmlEvent::Empty(e)) => {
                let name = local_xml_name(e.name().as_ref());
                if name == "pStyle" && in_p {
                    for attr in e.attributes().flatten() {
                        if local_xml_name(attr.key.as_ref()) == "val" {
                            cur_p_style = String::from_utf8_lossy(&attr.value).to_string();
                        }
                    }
                } else if name == "br" && in_p {
                    for attr in e.attributes().flatten() {
                        if local_xml_name(attr.key.as_ref()) == "type"
                            && String::from_utf8_lossy(&attr.value) == "page"
                        {
                            blocks.push(PdfDocBlock::PageBreak);
                        }
                    }
                }
            }
            Ok(XmlEvent::Text(e)) if in_t => {
                if let Ok(txt) = e.unescape() {
                    if in_tc {
                        cur_cell.push_str(&txt);
                    } else {
                        cur_p_text.push_str(&txt);
                    }
                }
            }
            Ok(XmlEvent::End(e)) => {
                let name = local_xml_name(e.name().as_ref());
                match name.as_str() {
                    "t" => in_t = false,
                    "p" => {
                        in_p = false;
                        if in_tc {
                            if !cur_cell.is_empty() && !cur_cell.ends_with(' ') {
                                cur_cell.push(' ');
                            }
                        } else {
                            let trimmed = cur_p_text.trim();
                            if trimmed.is_empty() {
                                blocks.push(PdfDocBlock::Spacer(8.0));
                            } else if cur_p_style.to_ascii_lowercase().contains("heading1")
                                || cur_p_style.eq_ignore_ascii_case("title")
                            {
                                blocks.push(PdfDocBlock::Heading {
                                    level: 1,
                                    text: trimmed.to_string(),
                                });
                            } else if cur_p_style.to_ascii_lowercase().contains("heading2") {
                                blocks.push(PdfDocBlock::Heading {
                                    level: 2,
                                    text: trimmed.to_string(),
                                });
                            } else if cur_p_style.to_ascii_lowercase().contains("heading") {
                                blocks.push(PdfDocBlock::Heading {
                                    level: 3,
                                    text: trimmed.to_string(),
                                });
                            } else if cur_p_style.to_ascii_lowercase().contains("list") {
                                blocks.push(PdfDocBlock::Bullet(trimmed.to_string()));
                            } else {
                                blocks.push(PdfDocBlock::Paragraph(trimmed.to_string()));
                            }
                        }
                    }
                    "tc" if in_tr => {
                        in_tc = false;
                        cur_row.push(cur_cell.trim().to_string());
                    }
                    "tr" if in_tbl => {
                        in_tr = false;
                        if !cur_row.is_empty() {
                            blocks.push(PdfDocBlock::TableRow {
                                cells: std::mem::take(&mut cur_row),
                                is_header: is_first_tbl_row,
                            });
                            is_first_tbl_row = false;
                        }
                    }
                    "tbl" => {
                        in_tbl = false;
                        blocks.push(PdfDocBlock::Spacer(8.0));
                    }
                    _ => {}
                }
            }
            Ok(XmlEvent::Eof) => break,
            Err(e) => return Err(AppError::Process(format!("XML Word error: {e}"))),
            _ => {}
        }
    }

    if blocks.is_empty() {
        blocks.push(PdfDocBlock::Paragraph("Dokumen Word kosong.".into()));
    }
    make_simple_pdf_from_blocks(blocks, PageConfig::a4_portrait())
}

pub fn pdf_to_excel(pdf_bytes: &[u8]) -> Result<Vec<u8>, AppError> {
    let pages = extract_pages_text(pdf_bytes)?;
    let mut wb = Workbook::new();

    for (pnum, text) in pages {
        let ws = wb.add_worksheet();
        let _ = ws.set_name(format!("Halaman_{pnum}"));
        for (row_idx, line) in text.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            // Split columns on tabs or 2+ consecutive spaces
            let cols: Vec<&str> = if trimmed.contains('\t') {
                trimmed.split('\t').map(|s| s.trim()).collect()
            } else {
                split_multi_space_cols(trimmed)
            };
            for (col_idx, cell) in cols.into_iter().enumerate() {
                if let Ok(num) = cell.replace(',', "").parse::<f64>() {
                    let _ = ws.write_number(row_idx as u32, col_idx as u16, num);
                } else {
                    let _ = ws.write_string(row_idx as u32, col_idx as u16, cell);
                }
            }
        }
    }

    wb.save_to_buffer()
        .map_err(|e| AppError::Process(format!("Gagal membuat file Excel: {e}")))
}

fn split_multi_space_cols(line: &str) -> Vec<&str> {
    let mut cols = Vec::new();
    let bytes = line.as_bytes();
    let mut start = 0;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b' ' {
            let mut j = i;
            while j < bytes.len() && bytes[j] == b' ' {
                j += 1;
            }
            if j - i >= 2 {
                let slice = line[start..i].trim();
                if !slice.is_empty() {
                    cols.push(slice);
                }
                start = j;
            }
            i = j;
        } else {
            i += 1;
        }
    }
    let tail = line[start..].trim();
    if !tail.is_empty() {
        cols.push(tail);
    }
    if cols.is_empty() {
        vec![line]
    } else {
        cols
    }
}

pub fn excel_to_pdf(xlsx_bytes: &[u8], orientation: &str) -> Result<Vec<u8>, AppError> {
    let mut wb = open_workbook_auto_from_rs(Cursor::new(xlsx_bytes))
        .map_err(|e| AppError::BadRequest(format!("File Excel tidak dapat dibaca: {e}")))?;

    let sheet_names = wb.sheet_names().to_vec();
    let mut blocks = Vec::new();

    for (s_idx, name) in sheet_names.iter().enumerate() {
        if s_idx > 0 {
            blocks.push(PdfDocBlock::PageBreak);
        }
        blocks.push(PdfDocBlock::Heading {
            level: 2,
            text: format!("Sheet: {name}"),
        });
        if let Ok(range) = wb.worksheet_range(name) {
            for (r_idx, row) in range.rows().enumerate() {
                let cells: Vec<String> = row.iter().map(calamine_cell_to_string).collect();
                if cells.iter().all(|c| c.is_empty()) {
                    continue;
                }
                blocks.push(PdfDocBlock::TableRow {
                    cells,
                    is_header: r_idx == 0,
                });
            }
        }
    }

    if blocks.is_empty() {
        blocks.push(PdfDocBlock::Paragraph("Workbook Excel kosong.".into()));
    }

    let cfg = if orientation == "portrait" {
        PageConfig::a4_portrait()
    } else {
        PageConfig::a4_landscape()
    };
    make_simple_pdf_from_blocks(blocks, cfg)
}

fn calamine_cell_to_string(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(s) => s.clone(),
        Data::Float(f) => {
            if (f.fract()).abs() < 1e-9 {
                format!("{}", *f as i64)
            } else {
                format!("{f:.2}")
            }
        }
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => b.to_string(),
        Data::DateTime(dt) => format!("{dt}"),
        Data::DateTimeIso(s) | Data::DurationIso(s) => s.clone(),
        Data::Error(e) => format!("#{e:?}"),
    }
}

pub fn pdf_to_pptx(pdf_bytes: &[u8], dpi: f32) -> Result<Vec<u8>, AppError> {
    let pdf = Pdf::new(Arc::new(pdf_bytes.to_vec()))
        .map_err(|_| AppError::Pdf("Tidak dapat membaca PDF (mungkin terenkripsi atau rusak).".into()))?;
    let total = pdf.pages().len() as u32;
    if total == 0 {
        return Err(AppError::Pdf("Dokumen PDF kosong.".into()));
    }

    let mut slides_png = Vec::with_capacity(total as usize);
    for p in 1..=total {
        let (png, w, h) = render_pdf_page_png(pdf_bytes, p, None, Some(dpi), "")?;
        slides_png.push((p, png, w, h));
    }

    let first_aspect = {
        let (_, _, w, h) = &slides_png[0];
        (*w as f64 / (*h).max(1) as f64).clamp(0.5, 2.5)
    };
    let slide_cx: i64 = 9144000; // 10 inches in EMU
    let slide_cy: i64 = ((slide_cx as f64) / first_aspect).round() as i64;

    let mut buf = Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut buf);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);

        // [Content_Types].xml
        let mut ct = String::from(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Default Extension="png" ContentType="image/png"/>
  <Override PartName="/ppt/presentation.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"/>
  <Override PartName="/ppt/slideMasters/slideMaster1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml"/>
  <Override PartName="/ppt/slideLayouts/slideLayout1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml"/>
"#,
        );
        for (p, _, _, _) in &slides_png {
            ct.push_str(&format!(
                r#"  <Override PartName="/ppt/slides/slide{p}.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slide+xml"/>
"#
            ));
        }
        ct.push_str("</Types>");
        zip.start_file("[Content_Types].xml", opts)?;
        zip.write_all(ct.as_bytes())?;

        // _rels/.rels
        zip.start_file("_rels/.rels", opts)?;
        zip.write_all(
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="ppt/presentation.xml"/>
</Relationships>"#,
        )?;

        // ppt/presentation.xml & ppt/_rels/presentation.xml.rels
        let mut sld_id_lst = String::new();
        let mut pres_rels = String::from(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="slideMasters/slideMaster1.xml"/>
"#,
        );
        for (p, _, _, _) in &slides_png {
            let rid = p + 1;
            let sid = 255 + p;
            sld_id_lst.push_str(&format!(r#"<p:sldId id="{sid}" r:id="rId{rid}"/>"#));
            pres_rels.push_str(&format!(
                r#"  <Relationship Id="rId{rid}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide" Target="slides/slide{p}.xml"/>
"#
            ));
        }
        pres_rels.push_str("</Relationships>");

        zip.start_file("ppt/_rels/presentation.xml.rels", opts)?;
        zip.write_all(pres_rels.as_bytes())?;

        let pres_xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:presentation xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst>
  <p:sldIdLst>{sld_id_lst}</p:sldIdLst>
  <p:sldSz cx="{slide_cx}" cy="{slide_cy}"/>
  <p:notesSz cx="6858000" cy="9144000"/>
</p:presentation>"#
        );
        zip.start_file("ppt/presentation.xml", opts)?;
        zip.write_all(pres_xml.as_bytes())?;

        // Minimal slideMaster & slideLayout
        zip.start_file("ppt/slideMasters/slideMaster1.xml", opts)?;
        zip.write_all(
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sldMaster xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld>
  <p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/>
  <p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/></p:sldLayoutIdLst>
</p:sldMaster>"#,
        )?;

        zip.start_file("ppt/slideMasters/_rels/slideMaster1.xml.rels", opts)?;
        zip.write_all(
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/>
</Relationships>"#,
        )?;

        zip.start_file("ppt/slideLayouts/slideLayout1.xml", opts)?;
        zip.write_all(
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sldLayout xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" type="blank">
  <p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld>
</p:sldLayout>"#,
        )?;

        zip.start_file("ppt/slideLayouts/_rels/slideLayout1.xml.rels", opts)?;
        zip.write_all(
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="../slideMasters/slideMaster1.xml"/>
</Relationships>"#,
        )?;

        // Slides & PNG media
        for (p, png, _, _) in slides_png {
            zip.start_file(format!("ppt/media/slide{p}.png"), opts)?;
            zip.write_all(&png)?;

            zip.start_file(format!("ppt/slides/_rels/slide{p}.xml.rels"), opts)?;
            zip.write_all(
                format!(
                    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="../media/slide{p}.png"/>
</Relationships>"#
                )
                .as_bytes(),
            )?;

            zip.start_file(format!("ppt/slides/slide{p}.xml"), opts)?;
            zip.write_all(
                format!(
                    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld>
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr/>
      <p:pic>
        <p:nvPicPr><p:cNvPr id="2" name="Slide {p}"/><p:cNvPicPr><a:picLocks noChangeAspect="1"/></p:cNvPicPr><p:nvPr/></p:nvPicPr>
        <p:blipFill><a:blip r:embed="rId2"/><a:stretch><a:fillRect/></a:stretch></p:blipFill>
        <p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="{slide_cx}" cy="{slide_cy}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr>
      </p:pic>
    </p:spTree>
  </p:cSld>
</p:sld>"#
                )
                .as_bytes(),
            )?;
        }
        zip.finish()?;
    }

    Ok(buf.into_inner())
}

pub fn pptx_to_pdf(pptx_bytes: &[u8]) -> Result<Vec<u8>, AppError> {
    let mut archive = ZipArchive::new(Cursor::new(pptx_bytes))
        .map_err(|_| AppError::BadRequest("File .pptx tidak valid.".into()))?;

    let mut slide_entries: Vec<(u32, String)> = Vec::new();
    for i in 0..archive.len() {
        if let Ok(file) = archive.by_index(i) {
            let name = file.name().to_string();
            if name.starts_with("ppt/slides/slide") && name.ends_with(".xml") {
                let num_str = name
                    .trim_start_matches("ppt/slides/slide")
                    .trim_end_matches(".xml");
                if let Ok(n) = num_str.parse::<u32>() {
                    slide_entries.push((n, name));
                }
            }
        }
    }
    slide_entries.sort_by_key(|(n, _)| *n);

    if slide_entries.is_empty() {
        return Err(AppError::BadRequest("Tidak ada slide ditemukan dalam file .pptx.".into()));
    }

    let mut blocks = Vec::new();
    for (idx, (slide_num, path)) in slide_entries.iter().enumerate() {
        if idx > 0 {
            blocks.push(PdfDocBlock::PageBreak);
        }
        let mut xml = String::new();
        {
            let mut f = archive.by_name(path)?;
            f.read_to_string(&mut xml)?;
        }

        blocks.push(PdfDocBlock::Heading {
            level: 2,
            text: format!("Slide {slide_num}"),
        });

        let mut reader = XmlReader::from_str(&xml);
        let mut in_p = false;
        let mut in_t = false;
        let mut cur_p = String::new();

        loop {
            match reader.read_event() {
                Ok(XmlEvent::Start(e)) => match local_xml_name(e.name().as_ref()).as_str() {
                    "p" => {
                        in_p = true;
                        cur_p.clear();
                    }
                    "t" if in_p => in_t = true,
                    _ => {}
                },
                Ok(XmlEvent::Text(e)) if in_t => {
                    if let Ok(t) = e.unescape() {
                        cur_p.push_str(&t);
                    }
                }
                Ok(XmlEvent::End(e)) => match local_xml_name(e.name().as_ref()).as_str() {
                    "t" => in_t = false,
                    "p" => {
                        in_p = false;
                        let trimmed = cur_p.trim();
                        if !trimmed.is_empty() {
                            blocks.push(PdfDocBlock::Paragraph(trimmed.to_string()));
                        }
                    }
                    _ => {}
                },
                Ok(XmlEvent::Eof) => break,
                _ => {}
            }
        }
    }

    make_simple_pdf_from_blocks(blocks, PageConfig::a4_landscape())
}

pub fn html_or_markdown_to_pdf(
    content: &str,
    format: &str,
    page_size: &str,
) -> Result<Vec<u8>, AppError> {
    let mut blocks = Vec::new();

    match format {
        "markdown" => {
            let parser = Parser::new(content);
            let mut cur_text = String::new();
            let mut heading_lvl: Option<u8> = None;
            let mut in_item = false;

            for event in parser {
                match event {
                    Event::Start(Tag::Heading { level, .. }) => {
                        cur_text.clear();
                        heading_lvl = Some(match level {
                            HeadingLevel::H1 => 1,
                            HeadingLevel::H2 => 2,
                            _ => 3,
                        });
                    }
                    Event::End(TagEnd::Heading(_)) => {
                        if let Some(lvl) = heading_lvl.take() {
                            blocks.push(PdfDocBlock::Heading {
                                level: lvl,
                                text: std::mem::take(&mut cur_text),
                            });
                        }
                    }
                    Event::Start(Tag::Paragraph) => cur_text.clear(),
                    Event::End(TagEnd::Paragraph) => {
                        let t = std::mem::take(&mut cur_text);
                        if !t.trim().is_empty() {
                            if in_item {
                                blocks.push(PdfDocBlock::Bullet(t));
                            } else {
                                blocks.push(PdfDocBlock::Paragraph(t));
                            }
                        }
                    }
                    Event::Start(Tag::Item) => {
                        in_item = true;
                        cur_text.clear();
                    }
                    Event::End(TagEnd::Item) => {
                        let t = std::mem::take(&mut cur_text);
                        if !t.trim().is_empty() {
                            blocks.push(PdfDocBlock::Bullet(t));
                        }
                        in_item = false;
                    }
                    Event::Text(t) | Event::Code(t) => cur_text.push_str(&t),
                    Event::SoftBreak | Event::HardBreak => cur_text.push(' '),
                    _ => {}
                }
            }
            if !cur_text.trim().is_empty() {
                blocks.push(PdfDocBlock::Paragraph(cur_text));
            }
        }
        "html" => {
            // Simple structured HTML text extraction preserving headings, paragraphs, list items
            let clean = strip_html_blocks(content);
            blocks.extend(clean);
        }
        _ => {
            for line in content.lines() {
                if line.trim().is_empty() {
                    blocks.push(PdfDocBlock::Spacer(8.0));
                } else {
                    blocks.push(PdfDocBlock::Paragraph(line.to_string()));
                }
            }
        }
    }

    if blocks.is_empty() {
        blocks.push(PdfDocBlock::Paragraph(content.to_string()));
    }
    let cfg = if page_size == "letter" {
        PageConfig::letter_portrait()
    } else {
        PageConfig::a4_portrait()
    };
    make_simple_pdf_from_blocks(blocks, cfg)
}

fn strip_html_blocks(html: &str) -> Vec<PdfDocBlock> {
    let mut blocks = Vec::new();
    let mut out = String::new();
    let mut in_tag = false;
    let mut tag_buf = String::new();
    let mut in_skip = false;
    let mut cur_heading: Option<u8> = None;
    let mut cur_li = false;

    for ch in html.chars() {
        if ch == '<' {
            in_tag = true;
            tag_buf.clear();
            continue;
        }
        if ch == '>' && in_tag {
            in_tag = false;
            let tag = tag_buf.trim().to_ascii_lowercase();
            let tname = tag.split_whitespace().next().unwrap_or("");
            match tname {
                "script" | "style" => in_skip = true,
                "/script" | "/style" => in_skip = false,
                "h1" => cur_heading = Some(1),
                "h2" => cur_heading = Some(2),
                "h3" | "h4" => cur_heading = Some(3),
                "li" => cur_li = true,
                "/h1" | "/h2" | "/h3" | "/h4" => {
                    let txt = out.trim().to_string();
                    out.clear();
                    if !txt.is_empty() {
                        blocks.push(PdfDocBlock::Heading {
                            level: cur_heading.unwrap_or(2),
                            text: txt,
                        });
                    }
                    cur_heading = None;
                }
                "/li" => {
                    let txt = out.trim().to_string();
                    out.clear();
                    if !txt.is_empty() {
                        blocks.push(PdfDocBlock::Bullet(txt));
                    }
                    cur_li = false;
                }
                "/p" | "/div" | "/tr" | "br" | "br/" => {
                    let txt = out.trim().to_string();
                    out.clear();
                    if !txt.is_empty() {
                        if cur_li {
                            blocks.push(PdfDocBlock::Bullet(txt));
                        } else {
                            blocks.push(PdfDocBlock::Paragraph(txt));
                        }
                    }
                }
                _ => {}
            }
            continue;
        }
        if in_tag {
            tag_buf.push(ch);
        } else if !in_skip {
            out.push(ch);
        }
    }
    let tail = out.trim().to_string();
    if !tail.is_empty() {
        blocks.push(PdfDocBlock::Paragraph(tail));
    }
    blocks
}

fn local_xml_name(raw: &[u8]) -> String {
    let s = String::from_utf8_lossy(raw);
    s.rsplit(':').next().unwrap_or(&s).to_string()
}
