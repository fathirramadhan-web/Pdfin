use crate::error::AppError;
use crate::pdf::{load_pdf_bytes, save_pdf_bytes};
use lopdf::{Document, EncryptionState, EncryptionVersion, LoadOptions, Object, Permissions, StringFormat};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn protect_pdf(
    bytes: &[u8],
    user_password: &str,
    owner_password: &str,
) -> Result<Vec<u8>, AppError> {
    if user_password.is_empty() {
        return Err(AppError::BadRequest("Password tidak boleh kosong.".into()));
    }
    let mut doc = load_pdf_bytes(bytes)?;
    if doc.is_encrypted() {
        return Err(AppError::BadRequest("PDF sudah terenkripsi sebelumnya.".into()));
    }

    let has_valid_id = doc
        .trailer
        .get(b"ID")
        .ok()
        .and_then(|o| o.as_array().ok())
        .is_some_and(|arr| !arr.is_empty());
    if !has_valid_id {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(123456789);
        let mut id_bytes = nanos.to_le_bytes().to_vec();
        id_bytes.truncate(16);
        while id_bytes.len() < 16 {
            id_bytes.push(0x42);
        }
        doc.trailer.set(
            "ID",
            vec![
                Object::String(id_bytes.clone(), StringFormat::Hexadecimal),
                Object::String(id_bytes, StringFormat::Hexadecimal),
            ],
        );
    }

    let owner = if owner_password.is_empty() {
        user_password
    } else {
        owner_password
    };

    let state = EncryptionState::try_from(EncryptionVersion::V2 {
        document: &doc,
        owner_password: owner,
        user_password,
        key_length: 128,
        permissions: Permissions::PRINTABLE
            | Permissions::COPYABLE
            | Permissions::PRINTABLE_IN_HIGH_QUALITY,
    })
    .map_err(|e| AppError::Pdf(format!("Gagal membuat kunci enkripsi: {e}")))?;

    doc.encrypt(&state)
        .map_err(|e| AppError::Pdf(format!("Gagal mengenkripsi PDF: {e}")))?;

    save_pdf_bytes(&mut doc)
}

pub fn unlock_pdf(bytes: &[u8], password: &str) -> Result<Vec<u8>, AppError> {
    let raw_doc = load_pdf_bytes(bytes)?;
    if !raw_doc.is_encrypted() && !raw_doc.was_encrypted() {
        return Err(AppError::BadRequest("File PDF ini tidak terkunci password.".into()));
    }

    let mut doc = Document::load_mem_with_options(bytes, LoadOptions::with_password(password))
        .map_err(|_| AppError::BadRequest("Password salah atau tidak dapat mendekripsi PDF ini.".into()))?;

    if doc.is_encrypted() {
        doc.decrypt(password)
            .map_err(|_| AppError::BadRequest("Password salah atau tidak dapat mendekripsi PDF ini.".into()))?;
    }

    save_pdf_bytes(&mut doc)
}
