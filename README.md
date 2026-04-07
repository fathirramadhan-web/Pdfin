<p align="center">
  <img src="static/icon.png" alt="Pdfin Logo" width="76" />
</p>

<h1 align="center">Pdfin</h1>

<p align="center">
  A <strong>100% local (offline)</strong> PDF &amp; image document studio for Android and Desktop Web, featuring a Material 3 interface and a <strong>Rust Native</strong> processing engine.
</p>

---

## Project Overview

**Pdfin** is an all-in-one document utility app that processes PDF, Office, text, and image files directly on the user's device without uploading documents to external servers. The interface is built with a responsive UI (Bottom Navigation on portrait phone screens and Left Navigation Rail on wide/landscape screens), integrated with Android `WebView` and a native Java bridge (`PdfinAndroid`).

### Key Features
- **30 Integrated PDF & Image Tools**: Merge, split, compress, organize pages, convert Office/HTML/Markdown/JPG, canvas editing, digital signatures, password protection/unlocking, OCR, PDF/A, visual cropping, and image utilities.
- **Built-in PDF Viewer**: Page preview, zoom in/out, page thumbnail strip, in-document text search (`/api/pdf/search-text`), and Reader Night Mode.
- **Local File Vault (`IndexedDB`)**: Manage `Device Files`, `Processed Files`, `Scans`, `Favorites`, global search, filter/sort controls, rename, and `Trash (Bin)` with restore and permanent delete actions.
- **Tool Chaining Workflow**: Output from one tool (for example, *Create PDF* → *Merge* → *Compress* → *Edit* → *Sign* → *Protect*) can be passed directly into the next tool without re-uploading.
- **Light & Dark Mode** and **Document Scanner** via the Android media/camera picker.

---

## Screenshots Gallery

| Tools (Light) | Tools (Dark) | Home | Files Vault | Settings |
| :---: | :---: | :---: | :---: | :---: |
| <img src="docs/screenshots/tools.png" width="180" alt="Tools Light" /> | <img src="docs/screenshots/tools_dark.png" width="180" alt="Tools Dark" /> | <img src="docs/screenshots/home.png" width="180" alt="Home" /> | <img src="docs/screenshots/files.png" width="180" alt="Files Vault" /> | <img src="docs/screenshots/settings.png" width="180" alt="Settings" /> |

| PDF Viewer & Search | Edit PDF | Sign PDF | Crop PDF | Organize PDF |
| :---: | :---: | :---: | :---: | :---: |
| <img src="docs/screenshots/viewer.png" width="180" alt="PDF Viewer" /> | <img src="docs/screenshots/edit_pdf.png" width="180" alt="Edit PDF" /> | <img src="docs/screenshots/sign_pdf.png" width="180" alt="Sign PDF" /> | <img src="docs/screenshots/crop_pdf.png" width="180" alt="Crop PDF" /> | <img src="docs/screenshots/organize_pdf.png" width="180" alt="Organize PDF" /> |

---

## System Architecture

Pdfin uses a **Hybrid Rust + WebView** architecture:

```text
+-------------------------------------------------------------------+
|                     Android Shell (MainActivity)                   |
|  - Calls JNI Java_com_pdfin_app_MainActivity_startServer()         |
|  - Loads WebView at http://127.0.0.1:<ephemeral_port>/             |
|  - JS <-> Java Bridge: PdfinAndroid.saveFile / shareFile           |
|  - Android Back button -> window.__pdfinHandleBack()               |
+---------------------------------+---------------------------------+
                                  | HTTP (127.0.0.1) & Multipart API
                                  v
+-------------------------------------------------------------------+
|                   Frontend SPA (static/index.html)                |
|  - static/index.html, static/styles.css, static/app.js             |
|  - Tab state, visual workspaces (Edit/Crop/Sign/Organize/Viewer)   |
|  - Local file storage in IndexedDB (PdfinVault)                    |
+---------------------------------+---------------------------------+
                                  | fetch("/api/...") [150 MB limit]
                                  v
+-------------------------------------------------------------------+
|                  Rust Native Backend (Axum + Tokio)               |
|  - Embedded static assets (include_str! / include_bytes!)          |
|  - PDF & Image Engine: lopdf, hayro, image, docx-rs, calamine,     |
|    rust_xlsxwriter, pulldown-cmark, zip, flate2, quick-xml         |
+-------------------------------------------------------------------+
```

### Why HTML, CSS, and JS?
- **HTML (`static/index.html`)** defines the UI structure across all tabs, drawer, modals, and editor workspaces.
- **CSS (`static/styles.css`)** handles Material 3 styling, light/dark themes, and responsive adaptation between portrait (*Bottom Nav*) and landscape (*Left Rail*).
- **JavaScript (`static/app.js`)** manages interactive canvas editors (pen strokes, signatures, crop boxes, page ordering), `IndexedDB` local storage, API requests to the local Rust server, and calls to the Android native bridge.
- On Android builds (`build_app(true)`), all static assets are embedded directly into `libpdfin_android.so` so the app runs completely offline without external servers or internet access.

---

## Application Flows

### 1. Android Startup Flow
1. `MainActivity.onCreate()` calls the JNI function `startServer()`, binding a local TCP socket (`127.0.0.1:0`) running a multi-threaded Tokio runtime and Axum server (`build_app(true)`).
2. `WebView` loads `http://127.0.0.1:<port>/`, registers the `PdfinAndroid` JavaScript interface, and handles `ACTION_OPEN_DOCUMENT` file picking via `onShowFileChooser`.
3. On first launch, the frontend initializes `IndexedDB` (`PdfinVault`) and seeds the starter guide document `Panduan Pdfin.pdf` if the vault is empty.

### 2. Tool Processing Flow
1. **Picker Stage**: Users select files from the local vault (`PdfinVault`) or from device storage (`<input type="file">`).
2. **Inspect & Prepare**: The frontend calls `/api/inspect` to read page counts and `/api/preview` to render page previews via `hayro`.
3. **Options / Visual Workspace**: Users configure parameters (or interact with visual workspaces for `Edit PDF`, `Sign PDF`, `Crop PDF`, and `Organize PDF`).
4. **Execute & Save**: The frontend posts `FormData` to the corresponding Rust endpoint (`/api/pdf/...`, `/api/convert/...`, or `/api/image/...`). The returned binary blob is saved automatically to the `processed` folder in `IndexedDB` (when auto-save is enabled) and can be opened in the Viewer, saved to `Downloads/Pdfin`, shared via the Android Share Sheet, or chained into another tool.

---

## Tools & API Endpoints

All endpoints accept multipart `POST` requests (150 MB body limit) except `/api/health` (`GET`).

| Category | Tool | API Endpoint | Rust Module |
| :--- | :--- | :--- | :--- |
| **Organize PDF** | Merge PDF | `/api/pdf/merge` | `src/pdf/merge.rs` |
| | Split PDF (Ranges, Fixed, Delete, Extract All ZIP) | `/api/pdf/split` | `src/pdf/split.rs` |
| | Organize PDF (Reorder, Rotate, Duplicate, Blank Page, Delete) | `/api/pdf/organize` | `src/pdf/organize.rs` |
| | Create PDF (Blank, Lined, Grid, Dotted, Markdown/HTML) | `/api/pdf/create` | `src/pdf/advanced.rs` |
| **Optimize** | Compress PDF (Extreme / Recommended / Low) | `/api/pdf/compress` | `src/pdf/compress.rs` |
| | Repair PDF | `/api/pdf/repair` | `src/pdf/organize.rs` |
| | OCR PDF | `/api/pdf/ocr` | `src/pdf/advanced.rs` |
| **To PDF** | Image to PDF | `/api/convert/jpg-to-pdf` | `src/pdf/images.rs` |
| | Word to PDF (`.docx`) | `/api/convert/word-to-pdf` | `src/pdf/office.rs` |
| | PowerPoint to PDF (`.pptx`) | `/api/convert/pptx-to-pdf` | `src/pdf/office.rs` |
| | Excel to PDF (`.xlsx` / `.xls`) | `/api/convert/excel-to-pdf` | `src/pdf/office.rs` |
| | HTML / MD to PDF | `/api/convert/html-to-pdf` | `src/pdf/office.rs` |
| **From PDF** | PDF to JPG / PNG | `/api/convert/pdf-to-jpg` | `src/pdf/images.rs` |
| | PDF to Word | `/api/convert/pdf-to-word` | `src/pdf/office.rs` |
| | PDF to PowerPoint | `/api/convert/pdf-to-pptx` | `src/pdf/office.rs` |
| | PDF to Excel | `/api/convert/pdf-to-excel` | `src/pdf/office.rs` |
| | Extract TXT | `/api/convert/pdf-to-text` | `src/pdf/office.rs` |
| | PDF to PDF/A | `/api/pdf/pdfa` | `src/pdf/advanced.rs` |
| **Edit PDF** | Edit PDF (Text, Highlight, Redact, Pen) | `/api/pdf/edit` | `src/pdf/advanced.rs` |
| | Crop PDF | `/api/pdf/crop` | `src/pdf/advanced.rs` |
| | Rotate PDF | `/api/pdf/rotate` | `src/pdf/organize.rs` |
| | Watermark | `/api/pdf/watermark` | `src/pdf/annotate.rs` |
| | Page Numbers | `/api/pdf/page-numbers` | `src/pdf/annotate.rs` |
| **Security** | Protect PDF | `/api/pdf/protect` | `src/pdf/security.rs` |
| | Unlock PDF | `/api/pdf/unlock` | `src/pdf/security.rs` |
| | Sign PDF | `/api/pdf/sign` | `src/pdf/annotate.rs` |
| **Image Tools** | Compress Image | `/api/image/compress` | `src/pdf/imgtools.rs` |
| | Resize Image | `/api/image/resize` | `src/pdf/imgtools.rs` |
| | Convert to JPG | `/api/image/convert-to-jpg` | `src/pdf/imgtools.rs` |
| | Convert from JPG (PNG / WebP) | `/api/image/convert-from-jpg` | `src/pdf/imgtools.rs` |
| **Viewer Utilities** | Inspect, Render Page, Search Text | `/api/inspect`, `/api/preview`, `/api/pdf/search-text` | `src/pdf/inspect.rs`, `src/pdf/advanced.rs` |

---

## Project Structure

```text
Pdfin/
├── .cargo/config.toml              # Android NDK linker configuration (x86_64 & aarch64)
├── Cargo.toml & Cargo.lock         # Rust crate manifest & dependencies
├── src/
│   ├── lib.rs                      # Axum router, embedded static assets, & JNI startServer
│   ├── main.rs                     # Standalone desktop server (default 127.0.0.1:3000)
│   ├── routes.rs                   # Multipart HTTP handlers for all endpoints
│   ├── error.rs                    # Error types & JSON responses
│   ├── tests.rs                    # Rust unit & integration tests
│   └── pdf/                        # Document & image processing engine modules
│       ├── mod.rs, inspect.rs, merge.rs, split.rs, compress.rs
│       ├── organize.rs, annotate.rs, security.rs, images.rs
│       ├── imgtools.rs, office.rs, advanced.rs
├── static/
│   ├── index.html                  # SPA markup for all views and modals
│   ├── styles.css                  # Material 3, Light/Dark, and responsive layout styles
│   ├── app.js                      # State, IndexedDB vault, editor workspaces, API client
│   └── icon.png                    # Main Pdfin app icon
├── android/
│   ├── AndroidManifest.xml         # App manifest (package com.pdfin.app)
│   ├── build_apk.ps1               # APK build script (aapt2, javac, d8, zipalign, apksigner)
│   ├── ic_launcher_source.png      # High-res launcher icon source
│   ├── res/                        # Adaptive icons & mdpi-xxxhdpi mipmaps
│   └── src/com/pdfin/app/MainActivity.java
└── docs/screenshots/               # App screenshots for documentation
```

---

## Running & Building

### 1. Run Standalone Server (Desktop / Browser)
```bash
cargo run
```
Open `http://127.0.0.1:3000` in your browser (or customize via the `PORT` environment variable).

### 2. Run Unit & Integration Tests
```bash
cargo test
```

### 3. Build Android APK
Ensure the Rust Android targets (`x86_64-linux-android` / `aarch64-linux-android`), Android NDK, Android SDK, and JDK 21 are installed (adjust SDK paths in `.cargo/config.toml` and `android/build_apk.ps1` if needed):

```powershell
# Compile Android shared library
cargo build --release --target x86_64-linux-android --lib

# Package & sign APK (output: target/pdfin.apk)
powershell -ExecutionPolicy Bypass -File android/build_apk.ps1
```
