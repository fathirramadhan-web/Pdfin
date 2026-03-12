<p align="center">
  <img src="static/icon.png" alt="Pdfin Logo" width="76" />
</p>

<h1 align="center">Pdfin</h1>

<p align="center">
  Studio dokumen PDF &amp; gambar <strong>100% lokal (offline)</strong> untuk Android dan Desktop Web dengan antarmuka Material 3 serta mesin pemrosesan <strong>Rust Native</strong>.
</p>

---

## Ringkasan Proyek

**Pdfin** adalah aplikasi utilitas dokumen lengkap yang memproses seluruh file PDF, Office, teks, dan gambar langsung di perangkat pengguna tanpa mengirim dokumen ke server eksternal. Antarmuka dibangun dengan UI responsif (Bottom Navigation di layar ponsel portrait dan Left Navigation Rail di layar lebar/landscape) serta terintegrasi dengan Android `WebView` dan jembatan native Java (`PdfinAndroid`).

### Fitur Utama
- **30 Alat PDF & Gambar Terintegrasi**: Gabung, pisah, kompres, atur halaman, konversi Office/HTML/Markdown/JPG, edit kanvas, tanda tangan digital, proteksi/buka kunci kata sandi, OCR, PDF/A, crop visual, hingga utilitas gambar.
- **Built-in PDF Viewer**: Pratinjau halaman, zoom in/out, strip thumbnail halaman, pencarian teks langsung di dalam PDF (`/api/pdf/search-text`), dan Mode Malam Pembaca (*Reader Night Mode*).
- **File Vault Lokal (`IndexedDB`)**: Pengelolaan `File Perangkat`, `File Diproses`, `Hasil Pindai`, `Favorit`, pencarian global, filter/urutkan, ubah nama, serta `Tempat Sampah (Bin)` dengan fitur pulihkan & hapus permanen.
- **Alur Chaining Alat**: Hasil dari satu alat (misalnya *Create PDF* → *Merge* → *Compress* → *Edit* → *Sign* → *Protect*) dapat langsung diteruskan ke alat berikutnya tanpa unggah ulang.
- **Mode Terang & Gelap (Dark Mode)** serta **Pemindai Dokumen** melalui pemilih media/kamera Android.

---

## Galeri Screenshot

| Tools (Light) | Tools (Dark) | Home | Files Vault | Settings |
| :---: | :---: | :---: | :---: | :---: |
| <img src="docs/screenshots/tools.png" width="180" alt="Tools Light" /> | <img src="docs/screenshots/tools_dark.png" width="180" alt="Tools Dark" /> | <img src="docs/screenshots/home.png" width="180" alt="Home" /> | <img src="docs/screenshots/files.png" width="180" alt="Files Vault" /> | <img src="docs/screenshots/settings.png" width="180" alt="Settings" /> |

| PDF Viewer & Search | Edit PDF | Sign PDF | Crop PDF | Organize PDF |
| :---: | :---: | :---: | :---: | :---: |
| <img src="docs/screenshots/viewer.png" width="180" alt="PDF Viewer" /> | <img src="docs/screenshots/edit_pdf.png" width="180" alt="Edit PDF" /> | <img src="docs/screenshots/sign_pdf.png" width="180" alt="Sign PDF" /> | <img src="docs/screenshots/crop_pdf.png" width="180" alt="Crop PDF" /> | <img src="docs/screenshots/organize_pdf.png" width="180" alt="Organize PDF" /> |

---

## Arsitektur Sistem

Pdfin menggunakan arsitektur **Hybrid Rust + WebView**:

```text
+-------------------------------------------------------------------+
|                     Android Shell (MainActivity)                   |
|  - Memanggil JNI Java_com_pdfin_app_MainActivity_startServer()     |
|  - Membuka WebView ke http://127.0.0.1:<ephemeral_port>/           |
|  - Bridge JS <-> Java: PdfinAndroid.saveFile / shareFile           |
|  - Tombol Back Android -> window.__pdfinHandleBack()               |
+---------------------------------+---------------------------------+
                                  | HTTP (127.0.0.1) & Multipart API
                                  v
+-------------------------------------------------------------------+
|                   Frontend SPA (static/index.html)                |
|  - static/index.html, static/styles.css, static/app.js             |
|  - State tab, workspace visual (Edit/Crop/Sign/Organize/Viewer)    |
|  - Penyimpanan file lokal di IndexedDB (PdfinVault)                |
+---------------------------------+---------------------------------+
                                  | fetch("/api/...") [limit 150 MB]
                                  v
+-------------------------------------------------------------------+
|                  Backend Rust Native (Axum + Tokio)               |
|  - Embedded static assets (include_str! / include_bytes!)          |
|  - Engine PDF & Gambar: lopdf, hayro, image, docx-rs, calamine,    |
|    rust_xlsxwriter, pulldown-cmark, zip, flate2, quick-xml         |
+-------------------------------------------------------------------+
```

### Mengapa Menggunakan HTML, CSS, dan JS?
- **HTML (`static/index.html`)** mendefinisikan struktur UI seluruh tab, drawer, modal, dan workspace editor.
- **CSS (`static/styles.css`)** mengatur tema Material 3, mode gelap/terang, serta layout responsif antara portrait (*Bottom Nav*) dan landscape (*Left Rail*).
- **JavaScript (`static/app.js`)** mengelola interaksi kanvas (coretan pena, tanda tangan, crop box, urutan halaman), penyimpanan lokal `IndexedDB`, komunikasi API ke backend Rust lokal, serta integrasi ke Android native bridge.
- Pada build Android (`build_app(true)`), seluruh aset statis ditanamkan langsung ke dalam library `libpdfin_android.so` sehingga aplikasi tetap berjalan penuh tanpa server eksternal maupun koneksi internet.

---

## Alur Aplikasi

### 1. Alur Startup Android
1. `MainActivity.onCreate()` memanggil fungsi JNI `startServer()` yang membuka socket TCP lokal (`127.0.0.1:0`) dengan runtime Tokio multi-thread dan server Axum (`build_app(true)`).
2. `WebView` memuat `http://127.0.0.1:<port>/`, mendaftarkan interface `PdfinAndroid`, dan mengaktifkan `ACTION_OPEN_DOCUMENT` melalui `onShowFileChooser`.
3. Saat pertama kali dijalankan, frontend menginisialisasi `IndexedDB` (`PdfinVault`) dan membuat dokumen panduan awal `Panduan Pdfin.pdf` jika penyimpanan masih kosong.

### 2. Alur Pemrosesan Alat (Tool Flow)
1. **Picker Stage**: Pengguna memilih file dari `File Tersimpan di Pdfin` (`IndexedDB`) atau dari penyimpanan perangkat (`<input type="file">`).
2. **Inspect & Prepare**: Frontend memanggil `/api/inspect` untuk membaca jumlah halaman dan `/api/preview` untuk merender pratinjau halaman menggunakan `hayro`.
3. **Options / Visual Workspace**: Pengguna mengatur parameter (atau berinteraksi di workspace visual `Edit PDF`, `Sign PDF`, `Crop PDF`, `Organize PDF`).
4. **Execute & Save**: Frontend mengirim `FormData` ke endpoint Rust (`/api/pdf/...`, `/api/convert/...`, atau `/api/image/...`). Hasil dikembalikan sebagai blob biner, otomatis tersimpan ke `IndexedDB` folder `processed` (bila auto-save aktif), dan siap dibuka di Viewer, diunduh ke `Downloads/Pdfin`, dibagikan lewat Android Share Sheet, atau di-*chain* ke alat lain.

---

## Daftar Alat & Endpoint API

Seluruh endpoint melayani permintaan `POST` multipart (batas 150 MB) kecuali `/api/health` (`GET`).

| Kategori | Alat | Endpoint API | Modul Rust |
| :--- | :--- | :--- | :--- |
| **Atur PDF** | Merge PDF | `/api/pdf/merge` | `src/pdf/merge.rs` |
| | Split PDF (Rentang, Fixed, Hapus, Ekstrak Semua ZIP) | `/api/pdf/split` | `src/pdf/split.rs` |
| | Organize PDF (Urutkan, Putar, Duplikat, Halaman Kosong, Hapus) | `/api/pdf/organize` | `src/pdf/organize.rs` |
| | Create PDF (Blank, Lined, Grid, Dotted, Markdown/HTML) | `/api/pdf/create` | `src/pdf/advanced.rs` |
| **Optimalkan** | Compress PDF (Extreme / Recommended / Low) | `/api/pdf/compress` | `src/pdf/compress.rs` |
| | Repair PDF | `/api/pdf/repair` | `src/pdf/organize.rs` |
| | OCR PDF | `/api/pdf/ocr` | `src/pdf/advanced.rs` |
| **Ke PDF** | Image to PDF | `/api/convert/jpg-to-pdf` | `src/pdf/images.rs` |
| | Word to PDF (`.docx`) | `/api/convert/word-to-pdf` | `src/pdf/office.rs` |
| | PowerPoint to PDF (`.pptx`) | `/api/convert/pptx-to-pdf` | `src/pdf/office.rs` |
| | Excel to PDF (`.xlsx` / `.xls`) | `/api/convert/excel-to-pdf` | `src/pdf/office.rs` |
| | HTML / MD to PDF | `/api/convert/html-to-pdf` | `src/pdf/office.rs` |
| **Dari PDF** | PDF to JPG / PNG | `/api/convert/pdf-to-jpg` | `src/pdf/images.rs` |
| | PDF to Word | `/api/convert/pdf-to-word` | `src/pdf/office.rs` |
| | PDF to PowerPoint | `/api/convert/pdf-to-pptx` | `src/pdf/office.rs` |
| | PDF to Excel | `/api/convert/pdf-to-excel` | `src/pdf/office.rs` |
| | Extract TXT | `/api/convert/pdf-to-text` | `src/pdf/office.rs` |
| | PDF to PDF/A | `/api/pdf/pdfa` | `src/pdf/advanced.rs` |
| **Edit PDF** | Edit PDF (Teks, Sorot, Sensor Hitam, Pena) | `/api/pdf/edit` | `src/pdf/advanced.rs` |
| | Crop PDF | `/api/pdf/crop` | `src/pdf/advanced.rs` |
| | Rotate PDF | `/api/pdf/rotate` | `src/pdf/organize.rs` |
| | Watermark | `/api/pdf/watermark` | `src/pdf/annotate.rs` |
| | Page Numbers | `/api/pdf/page-numbers` | `src/pdf/annotate.rs` |
| **Keamanan** | Protect PDF | `/api/pdf/protect` | `src/pdf/security.rs` |
| | Unlock PDF | `/api/pdf/unlock` | `src/pdf/security.rs` |
| | Sign PDF | `/api/pdf/sign` | `src/pdf/annotate.rs` |
| **Alat Gambar** | Compress Image | `/api/image/compress` | `src/pdf/imgtools.rs` |
| | Resize Image | `/api/image/resize` | `src/pdf/imgtools.rs` |
| | Convert to JPG | `/api/image/convert-to-jpg` | `src/pdf/imgtools.rs` |
| | Convert from JPG (PNG / WebP) | `/api/image/convert-from-jpg` | `src/pdf/imgtools.rs` |
| **Utilitas Viewer** | Inspect, Render Halaman, Search Text | `/api/inspect`, `/api/preview`, `/api/pdf/search-text` | `src/pdf/inspect.rs`, `src/pdf/advanced.rs` |

---

## Struktur Proyek

```text
Pdfin/
├── .cargo/config.toml              # Konfigurasi linker NDK Android (x86_64 & aarch64)
├── Cargo.toml & Cargo.lock         # Manifest crate & dependensi Rust
├── src/
│   ├── lib.rs                      # Router Axum, embedded static, & JNI startServer
│   ├── main.rs                     # Server standalone desktop (default 127.0.0.1:3000)
│   ├── routes.rs                   # Handler multipart HTTP seluruh endpoint
│   ├── error.rs                    # Tipe error & respons JSON
│   ├── tests.rs                    # Integration & unit tests Rust
│   └── pdf/                        # Modul mesin pemroses dokumen & gambar
│       ├── mod.rs, inspect.rs, merge.rs, split.rs, compress.rs
│       ├── organize.rs, annotate.rs, security.rs, images.rs
│       ├── imgtools.rs, office.rs, advanced.rs
├── static/
│   ├── index.html                  # Markup SPA seluruh halaman & modal
│   ├── styles.css                  # Desain Material 3, Light/Dark, & responsif
│   ├── app.js                      # State, IndexedDB, workspace editor, API client
│   └── icon.png                    # Ikon utama aplikasi Pdfin
├── android/
│   ├── AndroidManifest.xml         # Manifest package com.pdfin.app
│   ├── build_apk.ps1               # Skrip build APK (aapt2, javac, d8, zipalign, apksigner)
│   ├── ic_launcher_source.png      # Sumber ikon launcher resolusi tinggi
│   ├── res/                        # Adaptive icon & mipmap mdpi-xxxhdpi
│   └── src/com/pdfin/app/MainActivity.java
└── docs/screenshots/               # Screenshot aplikasi untuk dokumentasi
```

---

## Cara Menjalankan & Build

### 1. Menjalankan Versi Server Lokal (Desktop / Browser)
```bash
cargo run
```
Aplikasi dapat diakses di `http://127.0.0.1:3000` (atau atur variabel lingkungan `PORT`).

### 2. Menjalankan Unit & Integration Test
```bash
cargo test
```

### 3. Build APK Android
Pastikan target Rust Android (`x86_64-linux-android` / `aarch64-linux-android`), Android NDK, Android SDK, dan JDK 21 tersedia (sesuaikan jalur SDK di `.cargo/config.toml` dan `android/build_apk.ps1`):

```powershell
# Compile shared library Android
cargo build --release --target x86_64-linux-android --lib

# Kemas & tandatangani APK (output: target/pdfin.apk)
powershell -ExecutionPolicy Bypass -File android/build_apk.ps1
```
