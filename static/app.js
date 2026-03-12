/* Pdfin — Cloned iLovePDF Features & Modified Material 3 UI */

const TOOLS = [
  { id: 'merge', name: 'Merge PDF', desc: 'Gabungkan beberapa file PDF sesuai urutan yang Anda tentukan.', cat: 'organize', catLabel: 'Atur PDF', color: '#E85337', accept: '.pdf,application/pdf', multiple: true, endpoint: '/api/pdf/merge', kind: 'pdf',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="8" height="8" rx="1.5"/><rect x="13" y="13" width="8" height="8" rx="1.5"/><path d="M11 7h4a2 2 0 0 1 2 2v4M7 11v4a2 2 0 0 0 2 2h4"/></svg>` },
  { id: 'split', name: 'Split PDF', desc: 'Pisahkan halaman PDF berdasarkan rentang, interval, hapus halaman, atau ekstrak semua.', cat: 'organize', catLabel: 'Atur PDF', color: '#EA580C', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/pdf/split', kind: 'pdf',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M16 3h5v5M4 20 21 3M21 16v5h-5M15 15l6 6M4 4l5 5"/></svg>` },
  { id: 'compress', name: 'Compress PDF', desc: 'Perkecil ukuran file PDF dengan kualitas tetap tajam.', cat: 'optimize', catLabel: 'Optimalkan', color: '#65A30D', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/pdf/compress', kind: 'pdf',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 14h6v6M20 10h-6V4M14 10l7-7M3 21l7-7"/></svg>` },
  { id: 'pdf-to-word', name: 'PDF to Word', desc: 'Konversi PDF menjadi dokumen Word (.docx) yang dapat diedit.', cat: 'from-pdf', catLabel: 'Dari PDF', color: '#2563EB', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/convert/pdf-to-word', kind: 'pdf',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z"/><path d="M8 13l1.5 4L12 13l2.5 4L16 13"/></svg>` },
  { id: 'pdf-to-pptx', name: 'PDF to PowerPoint', desc: 'Ubah setiap halaman PDF menjadi slide presentasi (.pptx).', cat: 'from-pdf', catLabel: 'Dari PDF', color: '#EA580C', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/convert/pdf-to-pptx', kind: 'pdf',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="4" width="20" height="14" rx="2"/><path d="M8 21h8M12 18v3"/></svg>` },
  { id: 'pdf-to-excel', name: 'PDF to Excel', desc: 'Ekstrak baris dan kolom PDF menjadi file Excel (.xlsx).', cat: 'from-pdf', catLabel: 'Dari PDF', color: '#16A34A', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/convert/pdf-to-excel', kind: 'pdf',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="18" height="18" rx="2"/><path d="M3 9h18M3 15h18M9 3v18"/></svg>` },
  { id: 'word-to-pdf', name: 'Word to PDF', desc: 'Konversi dokumen Word (.docx) menjadi PDF siap cetak.', cat: 'to-pdf', catLabel: 'Ke PDF', color: '#3B82F6', accept: '.docx,application/vnd.openxmlformats-officedocument.wordprocessingml.document', multiple: false, endpoint: '/api/convert/word-to-pdf', kind: 'office',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z"/><path d="M14 2v6h6M9 15h6"/></svg>` },
  { id: 'pptx-to-pdf', name: 'PowerPoint to PDF', desc: 'Konversi slide PowerPoint (.pptx) menjadi dokumen PDF.', cat: 'to-pdf', catLabel: 'Ke PDF', color: '#F97316', accept: '.pptx,application/vnd.openxmlformats-officedocument.presentationml.presentation', multiple: false, endpoint: '/api/convert/pptx-to-pdf', kind: 'office',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="4" width="18" height="13" rx="2"/><path d="m10 9 5 2.5-5 2.5V9Z"/></svg>` },
  { id: 'excel-to-pdf', name: 'Excel to PDF', desc: 'Konversi spreadsheet Excel (.xlsx) menjadi tabel PDF rapi.', cat: 'to-pdf', catLabel: 'Ke PDF', color: '#22C55E', accept: '.xlsx,.xls,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet', multiple: false, endpoint: '/api/convert/excel-to-pdf', kind: 'office',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 3h18v18H3z"/><path d="M3 9h18M9 3v18"/></svg>` },
  { id: 'edit-pdf', name: 'Edit PDF', desc: 'Tambahkan teks, sorotan, coretan pena, atau sensor informasi pada PDF.', cat: 'edit', catLabel: 'Edit PDF', color: '#9D4E7B', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/pdf/edit', kind: 'pdf', isNew: true,
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 20h9"/><path d="M16.5 3.5a2.1 2.1 0 1 1 3 3L7 19l-4 1 1-4Z"/></svg>` },
  { id: 'pdf-to-jpg', name: 'PDF to JPG', desc: 'Render halaman PDF menjadi gambar JPG/PNG atau ekstrak gambar di dalamnya.', cat: 'from-pdf', catLabel: 'Dari PDF', color: '#EAB308', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/convert/pdf-to-jpg', kind: 'pdf',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="8.5" cy="8.5" r="1.5"/><path d="m21 15-5-5L5 21"/></svg>` },
  { id: 'jpg-to-pdf', name: 'Image to PDF', desc: 'Ubah gambar JPG, PNG, atau WebP menjadi dokumen PDF.', cat: 'to-pdf', catLabel: 'Ke PDF', color: '#F59E0B', accept: 'image/jpeg,image/png,image/webp,.jpg,.jpeg,.png,.webp', multiple: true, endpoint: '/api/convert/jpg-to-pdf', kind: 'image',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="18" height="18" rx="2"/><path d="m14 14 2.5-2.5L21 16"/><circle cx="8.5" cy="8.5" r="1.5"/></svg>` },
  { id: 'page-numbers', name: 'Page Numbers', desc: 'Tambahkan nomor halaman dengan posisi, gaya font, dan angka awal kustom.', cat: 'edit', catLabel: 'Edit PDF', color: '#A8557F', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/pdf/page-numbers', kind: 'pdf',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="7" height="7" rx="1"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/><rect x="14" y="14" width="7" height="7" rx="1"/></svg>` },
  { id: 'watermark', name: 'Watermark', desc: 'Bubuhkan cap air teks atau gambar di atas atau di bawah isi halaman.', cat: 'edit', catLabel: 'Edit PDF', color: '#9D4E7B', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/pdf/watermark', kind: 'pdf',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 2.7 17.7 8.4a8 8 0 1 1-11.4 0Z"/></svg>` },
  { id: 'rotate', name: 'Rotate PDF', desc: 'Putar halaman PDF 90°, 180°, atau 270° sesuai kebutuhan.', cat: 'edit', catLabel: 'Edit PDF', color: '#9333EA', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/pdf/rotate', kind: 'pdf',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/></svg>` },
  { id: 'unlock', name: 'Unlock PDF', desc: 'Hapus kata sandi dari PDF yang Anda miliki password-nya.', cat: 'security', catLabel: 'Keamanan', color: '#2E6DA4', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/pdf/unlock', kind: 'pdf',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 9.9-1"/></svg>` },
  { id: 'protect', name: 'Protect PDF', desc: 'Enkripsi dokumen PDF Anda dengan password keamanan.', cat: 'security', catLabel: 'Keamanan', color: '#255D90', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/pdf/protect', kind: 'pdf',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>` },
  { id: 'organize', name: 'Organize PDF', desc: 'Susun ulang, putar, duplikat, sisipkan halaman kosong, atau hapus halaman.', cat: 'organize', catLabel: 'Atur PDF', color: '#E85337', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/pdf/organize', kind: 'pdf',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M7 15V5M7 5l-3 3M7 5l3 3"/><rect x="13" y="4" width="7" height="6" rx="1"/><rect x="13" y="14" width="7" height="6" rx="1"/></svg>` },
  { id: 'repair', name: 'Repair PDF', desc: 'Perbaiki struktur dan tabel xref pada file PDF yang rusak.', cat: 'optimize', catLabel: 'Optimalkan', color: '#65A30D', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/pdf/repair', kind: 'pdf',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76Z"/></svg>` },
  { id: 'sign', name: 'Sign PDF', desc: 'Buat tanda tangan digital lalu tempatkan langsung pada halaman PDF.', cat: 'security', catLabel: 'Keamanan', color: '#2563EB', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/pdf/sign', kind: 'pdf',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M20 20H4M16.5 3.5a2.1 2.1 0 1 1 3 3L7 19l-4 1 1-4Z"/></svg>` },
  { id: 'pdf-to-text', name: 'Extract TXT', desc: 'Ekstrak seluruh teks dari halaman PDF ke file teks (.txt).', cat: 'from-pdf', catLabel: 'Dari PDF', color: '#E85337', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/convert/pdf-to-text', kind: 'pdf',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z"/><path d="M8 13h8M8 17h5"/></svg>` },
  { id: 'create-pdf', name: 'Create PDF', desc: 'Buat PDF baru dari halaman kosong, bergaris, grid, titik, atau Markdown/HTML.', cat: 'organize', catLabel: 'Atur PDF', color: '#F26419', accept: '.md,.html,.txt', multiple: false, endpoint: '/api/pdf/create', kind: 'none',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z"/><path d="M12 11v6M9 14h6"/></svg>` },
  { id: 'ocr', name: 'OCR PDF', desc: 'Tingkatkan kontras dokumen pindaian dan sematkan lapisan teks yang dapat dicari.', cat: 'optimize', catLabel: 'Optimalkan', color: '#65A30D', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/pdf/ocr', kind: 'pdf', isNew: true,
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 8V6a2 2 0 0 1 2-2h2M4 16v2a2 2 0 0 0 2 2h2M16 4h2a2 2 0 0 1 2 2v2M16 20h2a2 2 0 0 0 2-2v-2"/><path d="M8 12h8"/></svg>` },
  { id: 'pdfa', name: 'PDF to PDF/A', desc: 'Konversi PDF ke format arsip standar ISO PDF/A untuk penyimpanan jangka panjang.', cat: 'from-pdf', catLabel: 'Dari PDF', color: '#255D90', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/pdf/pdfa', kind: 'pdf', isNew: true,
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z"/><path d="M9 17l2-5 2 5M9.5 15.5h3"/></svg>` },
  { id: 'crop', name: 'Crop PDF', desc: 'Potong margin atau pilih area tertentu pada halaman PDF secara visual.', cat: 'edit', catLabel: 'Edit PDF', color: '#9D4E7B', accept: '.pdf,application/pdf', multiple: false, endpoint: '/api/pdf/crop', kind: 'pdf', isNew: true,
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M6 2v14a2 2 0 0 0 2 2h14"/><path d="M18 22V8a2 2 0 0 0-2-2H2"/></svg>` },
  { id: 'html-to-pdf', name: 'HTML / MD to PDF', desc: 'Konversi file atau teks HTML, Markdown, dan TXT menjadi PDF terformat.', cat: 'to-pdf', catLabel: 'Ke PDF', color: '#0D9488', accept: '.html,.htm,.md,.markdown,.txt', multiple: false, endpoint: '/api/convert/html-to-pdf', kind: 'none',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/></svg>` },
  { id: 'img-compress', name: 'Compress Image', desc: 'Kompres gambar JPG, PNG, atau WebP agar ukuran file jauh lebih ringan.', cat: 'image', catLabel: 'Alat Gambar', color: '#3B82F6', accept: 'image/*', multiple: true, endpoint: '/api/image/compress', kind: 'image',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 14h6v6M20 10h-6V4M14 10l7-7M3 21l7-7"/></svg>` },
  { id: 'img-resize', name: 'Resize Image', desc: 'Ubah resolusi dimensi gambar berdasarkan piksel atau persentase.', cat: 'image', catLabel: 'Alat Gambar', color: '#0EA5E9', accept: 'image/*', multiple: true, endpoint: '/api/image/resize', kind: 'image',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="15 3 21 3 21 9"/><polyline points="9 21 3 21 3 15"/><line x1="21" y1="3" x2="14" y2="10"/><line x1="3" y1="21" x2="10" y2="14"/></svg>` },
  { id: 'img-to-jpg', name: 'Convert to JPG', desc: 'Konversi gambar PNG, WebP, BMP, atau GIF menjadi file JPG berkualitas.', cat: 'image', catLabel: 'Alat Gambar', color: '#2563EB', accept: 'image/*', multiple: true, endpoint: '/api/image/convert-to-jpg', kind: 'image',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="8.5" cy="8.5" r="1.5"/><path d="m21 15-5-5L5 21"/></svg>` },
  { id: 'img-from-jpg', name: 'Convert from JPG', desc: 'Konversi gambar JPG ke format PNG transparan atau WebP modern.', cat: 'image', catLabel: 'Alat Gambar', color: '#0284C7', accept: 'image/*', multiple: true, endpoint: '/api/image/convert-from-jpg', kind: 'image',
    icon: `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="18" height="18" rx="2"/><path d="M8 15h8M12 11v8"/></svg>` }
];

const CATEGORIES = [
  { id: 'organize', label: 'Atur PDF' },
  { id: 'optimize', label: 'Optimalkan PDF' },
  { id: 'to-pdf', label: 'Konversi ke PDF' },
  { id: 'from-pdf', label: 'Konversi dari PDF' },
  { id: 'edit', label: 'Edit PDF' },
  { id: 'security', label: 'Keamanan PDF' },
  { id: 'image', label: 'Alat Gambar (Image Tools)' }
];

const OCR_LANGUAGES = [
  'English', 'Indonesian', 'Arabic', 'Chinese (Simplified)', 'Dutch',
  'French', 'German', 'Hindi', 'Italian', 'Japanese', 'Korean',
  'Malay', 'Portuguese', 'Russian', 'Spanish', 'Thai', 'Turkish', 'Vietnamese'
];

/* ----------------- IndexedDB Local Vault ----------------- */
const PdfinVault = {
  db: null,
  async open() {
    if (this.db) return this.db;
    return new Promise((resolve, reject) => {
      const req = indexedDB.open('pdfin_vault_v2', 1);
      req.onupgradeneeded = (e) => {
        const db = e.target.result;
        if (!db.objectStoreNames.contains('files')) {
          db.createObjectStore('files', { keyPath: 'id' });
        }
      };
      req.onsuccess = () => { this.db = req.result; resolve(this.db); };
      req.onerror = () => reject(req.error);
    });
  },
  async getAll() {
    const db = await this.open();
    return new Promise((resolve, reject) => {
      const tx = db.transaction('files', 'readonly');
      const req = tx.objectStore('files').getAll();
      req.onsuccess = () => resolve((req.result || []).sort((a, b) => b.createdAt - a.createdAt));
      req.onerror = () => reject(req.error);
    });
  },
  async put(item) {
    const db = await this.open();
    return new Promise((resolve, reject) => {
      const tx = db.transaction('files', 'readwrite');
      tx.objectStore('files').put(item);
      tx.oncomplete = () => resolve(item);
      tx.onerror = () => reject(tx.error);
    });
  },
  async remove(id) {
    const db = await this.open();
    return new Promise((resolve, reject) => {
      const tx = db.transaction('files', 'readwrite');
      tx.objectStore('files').delete(id);
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error);
    });
  },
  async clearAll() {
    const db = await this.open();
    return new Promise((resolve, reject) => {
      const tx = db.transaction('files', 'readwrite');
      tx.objectStore('files').clear();
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error);
    });
  }
};

/* ----------------- App State ----------------- */
const state = {
  activeTab: 'tools',
  toolsViewMode: localStorage.getItem('pdfin_tools_view') || 'grid',
  toolsCatFilter: 'all',
  homeFilter: 'all',
  currentFolder: null, // null = root, or 'uploads'|'processed'|'scans'|'favorites'|'bin'
  folderTypeFilter: 'all',
  folderSort: 'date',
  vaultItems: [],
  scannerTab: 'images',
  scannerFilter: 'original',
  scannerImages: [], // { id, name, dataUrl, file }
  toolFlow: {
    active: false,
    tool: null,
    stage: 'picker', // 'picker'|'options'|'progress'|'result'
    pickedFiles: [], // { file: File, info: any, thumbUrl: string|null, vaultId?: string }
    organizePages: [],
    organizeHistory: [],
    selectedPages: new Set(),
    rotateAngle: 90,
    splitMode: 'ranges',
    crop: { left: 0.02, top: 0.02, right: 0.98, bottom: 0.98, page: 1, total: 1, applyAll: true },
    edit: { mode: 'text', page: 1, total: 1, ops: [], color: '#e5322d', fontSize: 16, bold: true },
    sign: { page: 1, total: 1, xNorm: 0.56, yNorm: 0.72, wNorm: 0.30, hNorm: 0.12, dataUrl: localStorage.getItem('pdfin_saved_sig') || null },
    ocrLangs: new Set(['English', 'Indonesian']),
    imgRotations: [],
    lastOutput: null // { blob, filename, vaultItem }
  },
  viewer: {
    open: false,
    item: null,
    page: 1,
    total: 1,
    zoom: 1,
    night: false
  }
};

/* ----------------- Helpers ----------------- */
function uid() {
  return `${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
}

function escapeHtml(s) {
  return String(s ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

function formatBytes(b) {
  if (!b || b < 1024) return `${b || 0} B`;
  if (b < 1024 * 1024) return `${(b / 1024).toFixed(1)} kB`;
  return `${(b / (1024 * 1024)).toFixed(2)} MB`;
}

function formatTime(ts) {
  return new Date(ts).toLocaleString('id-ID', {
    day: '2-digit', month: 'short', hour: '2-digit', minute: '2-digit'
  });
}

async function blobToDataUrl(blob) {
  return new Promise((resolve) => {
    const r = new FileReader();
    r.onload = () => resolve(String(r.result || ''));
    r.readAsDataURL(blob);
  });
}

async function inspectPdf(file) {
  const fd = new FormData();
  fd.append('file', file);
  const res = await fetch('/api/inspect', { method: 'POST', body: fd });
  if (!res.ok) return null;
  return await res.json();
}

async function fetchPdfPreviewBlob(file, page = 1, width = 260) {
  const fd = new FormData();
  fd.append('file', file);
  fd.append('page', String(page));
  fd.append('width', String(width));
  const res = await fetch('/api/preview', { method: 'POST', body: fd });
  if (!res.ok) return null;
  return await res.blob();
}

async function saveToVault(blob, name, folder = 'processed', tag = '') {
  const file = new File([blob], name, { type: blob.type || 'application/octet-stream' });
  let thumbDataUrl = null;
  if ((blob.type || '').startsWith('image/')) {
    thumbDataUrl = await blobToDataUrl(blob);
  } else if (name.toLowerCase().endsWith('.pdf')) {
    const pblob = await fetchPdfPreviewBlob(file, 1, 200);
    if (pblob) thumbDataUrl = await blobToDataUrl(pblob);
  }
  const item = {
    id: uid(),
    name,
    folder,
    prevFolder: folder,
    mime: blob.type || 'application/octet-stream',
    size: blob.size,
    blob,
    thumbDataUrl,
    tag,
    favorite: false,
    createdAt: Date.now()
  };
  await PdfinVault.put(item);
  await refreshVault();
  return item;
}

async function refreshVault() {
  state.vaultItems = await PdfinVault.getAll();
  renderHomeTab();
  renderFilesTab();
  renderScannerTab();
}

async function seedWelcomeGuideIfNeeded() {
  const existing = await PdfinVault.getAll();
  if (existing.length > 0 || localStorage.getItem('pdfin_seeded_v2')) return;
  localStorage.setItem('pdfin_seeded_v2', '1');
  try {
    const fd = new FormData();
    fd.append('mode', 'document');
    fd.append('format', 'markdown');
    fd.append('page_size', 'a4');
    fd.append('content', `# Panduan Pengguna Pdfin\n\nSelamat datang di **Pdfin**, studio dokumen PDF & gambar berbasis mesin **Rust Native** yang bekerja 100% lokal di perangkat Anda.\n\n## Fitur Utama\n- Gabung, Pisah, Kompres, dan Atur Halaman PDF\n- Edit Teks, Sorotan, Sensor, Crop, Watermark, Nomor Halaman, dan Tanda Tangan\n- Konversi Word, Excel, PowerPoint, HTML, Markdown, dan Gambar ke/dari PDF\n- OCR PDF, PDF/A, Pemindai Dokumen Kamera, serta Alat Gambar lengkap\n\n## Tips Cepat\n1. Buka tab **Tools** untuk memilih salah satu dari 29+ alat.\n2. Ketuk file PDF di **Home** atau **Files** untuk membukanya di Penampil PDF bawaan.\n3. Aktifkan **Mode Gelap** kapan saja melalui tab **Settings**.`);
    const res = await fetch('/api/pdf/create', { method: 'POST', body: fd });
    if (res.ok) {
      const blob = await res.blob();
      await saveToVault(blob, 'Panduan Pdfin.pdf', 'uploads', 'Panduan');
    }
  } catch {}
}

/* ----------------- Navigation & Theme ----------------- */
function switchTab(tab) {
  state.activeTab = tab;
  document.querySelectorAll('.tab-page').forEach((el) => el.classList.add('hidden'));
  document.getElementById(`tab-${tab}`)?.classList.remove('hidden');

  document.querySelectorAll('.rail-item, .bnav-item, .drawer-nav-btn').forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.tab === tab);
  });

  // Show grid/list toggle mainly on Tools
  document.getElementById('toggleToolsViewBtn').classList.toggle('hidden', tab !== 'tools');
  closeDrawer();
  if (tab === 'home') renderHomeTab();
  if (tab === 'files') renderFilesTab();
  if (tab === 'tools') renderToolsTab();
  if (tab === 'scanner') renderScannerTab();
}

function applyTheme(theme) {
  document.documentElement.setAttribute('data-theme', theme);
  localStorage.setItem('pdfin_theme', theme);
  document.getElementById('darkModeSwitch').checked = theme === 'dark';
}

applyTheme(localStorage.getItem('pdfin_theme') || 'light');

document.getElementById('darkModeSwitch').addEventListener('change', (e) => {
  applyTheme(e.target.checked ? 'dark' : 'light');
});
document.getElementById('themeQuickBtn').addEventListener('click', () => {
  const cur = document.documentElement.getAttribute('data-theme');
  applyTheme(cur === 'dark' ? 'light' : 'dark');
});

document.querySelectorAll('.rail-item, .bnav-item, .drawer-nav-btn').forEach((btn) => {
  btn.addEventListener('click', () => switchTab(btn.dataset.tab));
});

const navDrawer = document.getElementById('navDrawer');
function openDrawer() { navDrawer.classList.remove('hidden'); }
function closeDrawer() { navDrawer.classList.add('hidden'); }
document.getElementById('railMenuBtn').addEventListener('click', openDrawer);
document.getElementById('mobileMenuBtn').addEventListener('click', openDrawer);
document.getElementById('navDrawerBackdrop').addEventListener('click', closeDrawer);
document.getElementById('railAvatarBtn')?.addEventListener('click', () => switchTab('settings'));
document.getElementById('railProBtn')?.addEventListener('click', () => switchTab('settings'));
document.getElementById('brandHomeLink').addEventListener('click', (e) => { e.preventDefault(); switchTab('tools'); });

/* ----------------- Home Tab ----------------- */
function renderHomeTab() {
  const activeItems = state.vaultItems.filter((x) => x.folder !== 'bin');
  const filtered = activeItems.filter((x) => {
    if (state.homeFilter === 'all') return true;
    return x.folder === state.homeFilter;
  });

  const carousel = document.getElementById('recentCarousel');
  if (filtered.length === 0) {
    carousel.innerHTML = `<div class="empty-muted">Belum ada file terbaru. Unggah atau proses file dari tab Tools.</div>`;
  } else {
    carousel.innerHTML = filtered.slice(0, 14).map((item) => `
      <div class="recent-file-card" data-open-id="${item.id}">
        <div class="recent-thumb">
          ${item.thumbDataUrl
            ? `<img src="${item.thumbDataUrl}" alt="${escapeHtml(item.name)}" />`
            : `<span style="font-weight:900;color:var(--primary)">${escapeHtml((item.name.split('.').pop() || 'FILE').toUpperCase())}</span>`}
          ${item.tag ? `<span class="recent-thumb-badge">${escapeHtml(item.tag)}</span>` : ''}
        </div>
        <div class="recent-name" title="${escapeHtml(item.name)}">${escapeHtml(item.name)}</div>
      </div>
    `).join('');
  }

  carousel.querySelectorAll('[data-open-id]').forEach((card) => {
    card.addEventListener('click', () => openVaultItem(card.dataset.openId));
  });

  const favs = activeItems.filter((x) => x.favorite);
  const favWrap = document.getElementById('favoritesList');
  if (favs.length === 0) {
    favWrap.innerHTML = `<div class="empty-muted">File favorit Anda akan muncul di sini. Ketuk ikon &#8942; pada file untuk menandai favorit.</div>`;
  } else {
    favWrap.innerHTML = favs.map((item) => renderFileRowHtml(item)).join('');
    bindFileRowEvents(favWrap);
  }
}

document.getElementById('homeFolderChips').addEventListener('click', (e) => {
  const chip = e.target.closest('[data-hfilter]');
  if (!chip) return;
  document.querySelectorAll('#homeFolderChips .filter-chip').forEach((c) => c.classList.remove('active'));
  chip.classList.add('active');
  state.homeFilter = chip.dataset.hfilter;
  renderHomeTab();
});
document.getElementById('homeOpenAllFilesBtn').addEventListener('click', () => {
  switchTab('files');
  openFolder('uploads');
});

/* ----------------- Files Tab ----------------- */
function renderFilesTab() {
  const all = state.vaultItems;
  document.getElementById('countUploads').textContent = all.filter((x) => x.folder === 'uploads').length;
  document.getElementById('countProcessed').textContent = all.filter((x) => x.folder === 'processed').length;
  document.getElementById('countScans').textContent = all.filter((x) => x.folder === 'scans').length;
  document.getElementById('countFavorites').textContent = all.filter((x) => x.folder !== 'bin' && x.favorite).length;
  document.getElementById('countBin').textContent = all.filter((x) => x.folder === 'bin').length;

  const rootView = document.getElementById('filesRootView');
  const folderView = document.getElementById('filesFolderView');
  if (!state.currentFolder) {
    rootView.classList.remove('hidden');
    folderView.classList.add('hidden');
    return;
  }

  rootView.classList.add('hidden');
  folderView.classList.remove('hidden');
  document.getElementById('emptyBinBtn').classList.toggle('hidden', state.currentFolder !== 'bin');

  const titles = {
    uploads: 'File Perangkat',
    processed: 'File Diproses',
    scans: 'Hasil Pindai',
    favorites: 'Favorit',
    bin: 'Tempat Sampah (Bin)'
  };
  document.getElementById('folderViewTitle').textContent = titles[state.currentFolder] || 'File';

  let list = all.filter((item) => {
    if (state.currentFolder === 'favorites') return item.folder !== 'bin' && item.favorite;
    return item.folder === state.currentFolder;
  });

  list = list.filter((item) => {
    const n = item.name.toLowerCase();
    if (state.folderTypeFilter === 'pdf') return n.endsWith('.pdf');
    if (state.folderTypeFilter === 'image') return /\.(png|jpg|jpeg|webp|bmp|gif)$/i.test(n);
    if (state.folderTypeFilter === 'office') return /\.(docx|xlsx|xls|pptx|txt|md|html)$/i.test(n);
    return true;
  });

  if (state.folderSort === 'name') list.sort((a, b) => a.name.localeCompare(b.name));
  else if (state.folderSort === 'size') list.sort((a, b) => b.size - a.size);
  else list.sort((a, b) => b.createdAt - a.createdAt);

  const container = document.getElementById('folderFilesContainer');
  if (list.length === 0) {
    container.innerHTML = `<div class="empty-illustration-box"><h3>Folder kosong</h3><p>Belum ada file di kategori ini.</p></div>`;
  } else {
    container.innerHTML = list.map((item) => renderFileRowHtml(item)).join('');
    bindFileRowEvents(container);
  }
}

function renderFileRowHtml(item) {
  const ext = (item.name.split('.').pop() || 'FILE').toUpperCase();
  return `
    <div class="file-row-card" data-fid="${item.id}">
      <div class="file-row-thumb">
        ${item.thumbDataUrl ? `<img src="${item.thumbDataUrl}" alt="" />` : `<span>${escapeHtml(ext)}</span>`}
      </div>
      <div class="file-row-info">
        <div class="file-row-title-line">
          <span class="file-row-name">${escapeHtml(item.name)}</span>
          ${item.tag ? `<span class="file-tag-pill">${escapeHtml(item.tag)}</span>` : ''}
          ${item.favorite ? `<span style="color:var(--primary)">&#9829;</span>` : ''}
        </div>
        <div class="file-row-meta">${escapeHtml(ext)} &bull; ${formatBytes(item.size)} &bull; ${formatTime(item.createdAt)}</div>
      </div>
      <button type="button" class="icon-circle-btn" data-fmenu="${item.id}" title="Opsi File">
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="5" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="12" cy="19" r="1"/></svg>
      </button>
    </div>
  `;
}

function bindFileRowEvents(container) {
  container.querySelectorAll('.file-row-card').forEach((row) => {
    row.addEventListener('click', (e) => {
      if (e.target.closest('[data-fmenu]')) return;
      openVaultItem(row.dataset.fid);
    });
  });
  container.querySelectorAll('[data-fmenu]').forEach((btn) => {
    btn.addEventListener('click', (e) => {
      e.stopPropagation();
      openFileActionSheet(btn.dataset.fmenu);
    });
  });
}

function openFolder(folder) {
  state.currentFolder = folder;
  renderFilesTab();
}

document.querySelectorAll('[data-folder]').forEach((btn) => {
  btn.addEventListener('click', () => openFolder(btn.dataset.folder));
});
document.getElementById('filesBackRootBtn').addEventListener('click', () => {
  state.currentFolder = null;
  renderFilesTab();
});
document.getElementById('folderTypeChips').addEventListener('click', (e) => {
  const chip = e.target.closest('[data-ftype]');
  if (!chip) return;
  document.querySelectorAll('#folderTypeChips .filter-chip').forEach((c) => c.classList.remove('active'));
  chip.classList.add('active');
  state.folderTypeFilter = chip.dataset.ftype;
  renderFilesTab();
});
document.getElementById('folderSortBtn').addEventListener('click', () => {
  const order = ['date', 'name', 'size'];
  state.folderSort = order[(order.indexOf(state.folderSort) + 1) % order.length];
  renderFilesTab();
});
document.getElementById('emptyBinBtn').addEventListener('click', async () => {
  const bins = state.vaultItems.filter((x) => x.folder === 'bin');
  for (const b of bins) await PdfinVault.remove(b.id);
  await refreshVault();
});

const vaultImportInput = document.getElementById('vaultImportInput');
document.getElementById('filesImportFab').addEventListener('click', () => vaultImportInput.click());
document.getElementById('importFilesShortcut').addEventListener('click', () => vaultImportInput.click());
vaultImportInput.addEventListener('change', async (e) => {
  const files = Array.from(e.target.files || []);
  for (const f of files) {
    await saveToVault(f, f.name, 'uploads', 'Diunggah');
  }
  vaultImportInput.value = '';
  if (files.length > 0) openFolder('uploads');
});

async function openVaultItem(id) {
  const item = state.vaultItems.find((x) => x.id === id);
  if (!item) return;
  if (item.name.toLowerCase().endsWith('.pdf')) {
    openPdfViewer(item);
  } else {
    openFileActionSheet(id);
  }
}

/* ----------------- File Action Sheet ----------------- */
const fileActionSheet = document.getElementById('fileActionSheet');
const fileActionContent = document.getElementById('fileActionContent');

function closeFileActionSheet() {
  fileActionSheet.classList.add('hidden');
}
document.getElementById('fileActionBackdrop').addEventListener('click', closeFileActionSheet);

function openFileActionSheet(id) {
  const item = state.vaultItems.find((x) => x.id === id);
  if (!item) return;
  const isPdf = item.name.toLowerCase().endsWith('.pdf');
  const isBin = item.folder === 'bin';

  fileActionContent.innerHTML = `
    <div style="padding:4px 12px 12px;border-bottom:1px solid var(--border);margin-bottom:8px">
      <strong style="font-size:1rem">${escapeHtml(item.name)}</strong>
      <div style="font-size:0.78rem;color:var(--text-muted)">${formatBytes(item.size)} &bull; ${formatTime(item.createdAt)}</div>
    </div>
    ${isPdf ? `<button type="button" class="sheet-row-btn" data-act="view">Buka di Penampil PDF</button>` : ''}
    ${isPdf ? `<button type="button" class="sheet-row-btn" data-act="tool-compress">Kompres PDF Ini</button>` : ''}
    ${isPdf ? `<button type="button" class="sheet-row-btn" data-act="tool-edit">Edit / Anotasi PDF Ini</button>` : ''}
    ${isPdf ? `<button type="button" class="sheet-row-btn" data-act="tool-sign">Tanda Tangani PDF Ini</button>` : ''}
    <button type="button" class="sheet-row-btn" data-act="download">Unduh ke Perangkat</button>
    <button type="button" class="sheet-row-btn" data-act="share">Bagikan File</button>
    <button type="button" class="sheet-row-btn" data-act="fav">${item.favorite ? 'Hapus dari Favorit' : 'Tambahkan ke Favorit'}</button>
    <button type="button" class="sheet-row-btn" data-act="rename">Ubah Nama</button>
    ${isBin
      ? `<button type="button" class="sheet-row-btn" data-act="restore">Pulihkan File</button>
         <button type="button" class="sheet-row-btn" data-act="delete-perm" style="color:var(--primary)">Hapus Permanen</button>`
      : `<button type="button" class="sheet-row-btn" data-act="bin" style="color:var(--primary)">Pindahkan ke Tempat Sampah</button>`}
  `;
  fileActionSheet.classList.remove('hidden');

  fileActionContent.querySelectorAll('[data-act]').forEach((btn) => {
    btn.addEventListener('click', async () => {
      const act = btn.dataset.act;
      closeFileActionSheet();
      if (act === 'view') return openPdfViewer(item);
      if (act.startsWith('tool-')) {
        const tid = act === 'tool-compress' ? 'compress' : act === 'tool-edit' ? 'edit-pdf' : 'sign';
        const file = new File([item.blob], item.name, { type: item.mime });
        return openToolFlow(TOOLS.find((t) => t.id === tid), [file], { skipSave: true });
      }
      if (act === 'download') return downloadOrBridgeBlob(item.blob, item.name);
      if (act === 'share') return shareOrDownloadBlob(item.blob, item.name);
      if (act === 'fav') {
        item.favorite = !item.favorite;
        await PdfinVault.put(item);
        return refreshVault();
      }
      if (act === 'rename') {
        const next = prompt('Nama file baru:', item.name);
        if (next && next.trim()) {
          item.name = next.trim();
          await PdfinVault.put(item);
          return refreshVault();
        }
      }
      if (act === 'bin') {
        item.prevFolder = item.folder;
        item.folder = 'bin';
        await PdfinVault.put(item);
        return refreshVault();
      }
      if (act === 'restore') {
        item.folder = item.prevFolder || 'uploads';
        await PdfinVault.put(item);
        return refreshVault();
      }
      if (act === 'delete-perm') {
        await PdfinVault.remove(item.id);
        return refreshVault();
      }
    });
  });
}

/* ----------------- Tools Tab (Grid + Categorized List) ----------------- */
function renderToolsTab() {
  const gridEl = document.getElementById('toolsGridContainer');
  const listEl = document.getElementById('toolsListContainer');
  const filtered = TOOLS.filter((t) => state.toolsCatFilter === 'all' || t.cat === state.toolsCatFilter);

  if (state.toolsViewMode === 'grid') {
    gridEl.classList.remove('hidden');
    listEl.classList.add('hidden');
    gridEl.innerHTML = filtered.map((t) => `
      <button type="button" class="ilove-tool-tile" data-tid="${t.id}">
        ${t.isNew ? `<span class="tile-new-badge">New!</span>` : ''}
        <div class="tool-sq-icon" style="background:${t.color}">${t.icon}</div>
        <span class="tool-tile-title">${escapeHtml(t.name)}</span>
      </button>
    `).join('');
  } else {
    gridEl.classList.add('hidden');
    listEl.classList.remove('hidden');
    const cats = state.toolsCatFilter === 'all'
      ? CATEGORIES
      : CATEGORIES.filter((c) => c.id === state.toolsCatFilter);

    listEl.innerHTML = cats.map((c) => {
      const items = filtered.filter((t) => t.cat === c.id);
      if (items.length === 0) return '';
      return `
        <div class="tool-list-group">
          <div class="tool-cat-section-title">${escapeHtml(c.label)}</div>
          ${items.map((t) => `
            <button type="button" class="tool-list-row" data-tid="${t.id}">
              <div class="tool-sq-icon" style="background:${t.color}">${t.icon}</div>
              <span class="tool-list-row-name">${escapeHtml(t.name)}</span>
              ${t.isNew ? `<span class="tile-new-badge" style="position:static;margin-right:6px">New!</span>` : ''}
              <span class="row-chev">&rsaquo;</span>
            </button>
          `).join('')}
        </div>
      `;
    }).join('');
  }

  document.querySelectorAll('#tab-tools [data-tid]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const tool = TOOLS.find((t) => t.id === btn.dataset.tid);
      if (tool) openToolFlow(tool);
    });
  });

  // Update toggle icon
  document.getElementById('viewToggleIcon').innerHTML = state.toolsViewMode === 'grid'
    ? `<line x1="8" y1="6" x2="21" y2="6"/><line x1="8" y1="12" x2="21" y2="12"/><line x1="8" y1="18" x2="21" y2="18"/><line x1="3" y1="6" x2="3.01" y2="6"/><line x1="3" y1="12" x2="3.01" y2="12"/><line x1="3" y1="18" x2="3.01" y2="18"/>`
    : `<rect x="3" y="3" width="7" height="7" rx="1"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/><rect x="14" y="14" width="7" height="7" rx="1"/>`;
}

document.getElementById('toggleToolsViewBtn').addEventListener('click', () => {
  state.toolsViewMode = state.toolsViewMode === 'grid' ? 'list' : 'grid';
  localStorage.setItem('pdfin_tools_view', state.toolsViewMode);
  renderToolsTab();
});

document.getElementById('toolsQuickCats').addEventListener('click', (e) => {
  const chip = e.target.closest('[data-tcat]');
  if (!chip) return;
  document.querySelectorAll('#toolsQuickCats .filter-chip').forEach((c) => c.classList.remove('active'));
  chip.classList.add('active');
  state.toolsCatFilter = chip.dataset.tcat;
  renderToolsTab();
});

/* ----------------- Scanner Tab ----------------- */
function renderScannerTab() {
  const emptyEl = document.getElementById('scannerEmptyState');
  const wsEl = document.getElementById('scannerWorkspace');
  const gridEl = document.getElementById('scannerItemsGrid');

  if (state.scannerTab === 'pdfs') {
    const scanPdfs = state.vaultItems.filter((x) => x.folder === 'scans');
    if (scanPdfs.length === 0) {
      emptyEl.classList.remove('hidden');
      wsEl.classList.add('hidden');
    } else {
      emptyEl.classList.add('hidden');
      wsEl.classList.remove('hidden');
      document.querySelector('.scanner-actions-bar').classList.add('hidden');
      gridEl.innerHTML = scanPdfs.map((item) => `
        <div class="scan-item-card" data-open-scan="${item.id}" style="cursor:pointer">
          ${item.thumbDataUrl ? `<img src="${item.thumbDataUrl}" alt="" />` : `<div style="height:170px;display:grid;place-items:center;font-weight:900">PDF</div>`}
          <div style="font-size:0.8rem;font-weight:700;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${escapeHtml(item.name)}</div>
        </div>
      `).join('');
      gridEl.querySelectorAll('[data-open-scan]').forEach((el) => {
        el.addEventListener('click', () => openVaultItem(el.dataset.openScan));
      });
    }
    return;
  }

  document.querySelector('.scanner-actions-bar').classList.remove('hidden');
  if (state.scannerImages.length === 0) {
    emptyEl.classList.remove('hidden');
    wsEl.classList.add('hidden');
    return;
  }

  emptyEl.classList.add('hidden');
  wsEl.classList.remove('hidden');
  const filterCss = state.scannerFilter === 'bw'
    ? 'grayscale(1) contrast(1.45) brightness(1.06)'
    : state.scannerFilter === 'enhance'
      ? 'contrast(1.28) saturate(1.15)'
      : 'none';

  gridEl.innerHTML = state.scannerImages.map((im, idx) => `
    <div class="scan-item-card">
      <img src="${im.dataUrl}" style="filter:${filterCss}" alt="" />
      <div style="display:flex;justify-content:space-between;align-items:center;font-size:0.78rem">
        <span>Halaman ${idx + 1}</span>
        <button type="button" class="mini-btn danger" data-del-scan="${idx}">&times;</button>
      </div>
    </div>
  `).join('');

  gridEl.querySelectorAll('[data-del-scan]').forEach((btn) => {
    btn.addEventListener('click', () => {
      state.scannerImages.splice(Number(btn.dataset.delScan), 1);
      renderScannerTab();
    });
  });
}

document.querySelectorAll('[data-scantab]').forEach((btn) => {
  btn.addEventListener('click', () => {
    document.querySelectorAll('[data-scantab]').forEach((b) => b.classList.remove('active'));
    btn.classList.add('active');
    state.scannerTab = btn.dataset.scantab;
    renderScannerTab();
  });
});

document.querySelectorAll('[data-scanfilter]').forEach((btn) => {
  btn.addEventListener('click', () => {
    document.querySelectorAll('[data-scanfilter]').forEach((b) => b.classList.remove('active'));
    btn.classList.add('active');
    state.scannerFilter = btn.dataset.scanfilter;
    renderScannerTab();
  });
});

document.getElementById('scannerCameraInput').addEventListener('change', async (e) => {
  const files = Array.from(e.target.files || []);
  for (const f of files) {
    const dataUrl = await blobToDataUrl(f);
    state.scannerImages.push({ id: uid(), name: f.name, dataUrl, file: f });
  }
  e.target.value = '';
  state.scannerTab = 'images';
  document.querySelectorAll('[data-scantab]').forEach((b) => b.classList.toggle('active', b.dataset.scantab === 'images'));
  renderScannerTab();
});

document.getElementById('scannerConvertPdfBtn').addEventListener('click', async () => {
  if (state.scannerImages.length === 0) return;
  const fd = new FormData();
  for (const item of state.scannerImages) {
    if (state.scannerFilter === 'original') {
      fd.append('files', item.file);
    } else {
      // Apply canvas filter before sending
      const img = new Image();
      img.src = item.dataUrl;
      await new Promise((r) => { img.onload = r; });
      const c = document.createElement('canvas');
      c.width = img.width; c.height = img.height;
      const ctx = c.getContext('2d');
      ctx.filter = state.scannerFilter === 'bw'
        ? 'grayscale(1) contrast(1.45) brightness(1.06)'
        : 'contrast(1.28) saturate(1.15)';
      ctx.drawImage(img, 0, 0);
      const filteredBlob = await new Promise((r) => c.toBlob(r, 'image/jpeg', 0.9));
      fd.append('files', new File([filteredBlob], item.name, { type: 'image/jpeg' }));
    }
  }
  fd.append('page_size', localStorage.getItem('pdfin_pref_pagesize') || 'a4');
  fd.append('orientation', 'auto');
  fd.append('margin', 'small');
  const res = await fetch('/api/convert/jpg-to-pdf', { method: 'POST', body: fd });
  if (res.ok) {
    const blob = await res.blob();
    const saved = await saveToVault(blob, `Scan-${Date.now().toString().slice(-5)}.pdf`, 'scans', 'Pindaian');
    state.scannerImages = [];
    state.scannerTab = 'pdfs';
    document.querySelectorAll('[data-scantab]').forEach((b) => b.classList.toggle('active', b.dataset.scantab === 'pdfs'));
    renderScannerTab();
    openPdfViewer(saved);
  }
});

/* ----------------- Settings Actions ----------------- */
document.getElementById('prefPageSize').value = localStorage.getItem('pdfin_pref_pagesize') || 'a4';
document.getElementById('prefPageSize').addEventListener('change', (e) => {
  localStorage.setItem('pdfin_pref_pagesize', e.target.value);
});
document.getElementById('prefOcrLang').value = localStorage.getItem('pdfin_pref_ocr') || 'eng,ind';
document.getElementById('prefOcrLang').addEventListener('change', (e) => {
  localStorage.setItem('pdfin_pref_ocr', e.target.value);
});
document.getElementById('openWelcomeGuideBtn').addEventListener('click', () => {
  const guide = state.vaultItems.find((x) => x.name.includes('Panduan'));
  if (guide) openPdfViewer(guide);
  else seedWelcomeGuideIfNeeded().then(() => {
    const g = state.vaultItems.find((x) => x.name.includes('Panduan'));
    if (g) openPdfViewer(g);
  });
});
document.getElementById('clearVaultBtn').addEventListener('click', async () => {
  if (confirm('Hapus semua file tersimpan di penyimpanan lokal aplikasi?')) {
    await PdfinVault.clearAll();
    await refreshVault();
  }
});

/* ----------------- Tool Flow (Picker -> Options -> Progress -> Result) ----------------- */
const toolOverlay = document.getElementById('toolOverlay');
const toolPickerStage = document.getElementById('toolPickerStage');
const toolOptionsStage = document.getElementById('toolOptionsStage');
const toolProgressStage = document.getElementById('toolProgressStage');
const toolResultStage = document.getElementById('toolResultStage');
const toolFileInput = document.getElementById('toolFileInput');
const toolErrorBanner = document.getElementById('toolErrorBanner');

function showToolError(msg) {
  if (!msg) {
    toolErrorBanner.classList.add('hidden');
    toolErrorBanner.textContent = '';
    return;
  }
  toolErrorBanner.textContent = msg;
  toolErrorBanner.classList.remove('hidden');
}

function setToolStage(stage) {
  state.toolFlow.stage = stage;
  toolPickerStage.classList.toggle('hidden', stage !== 'picker');
  toolOptionsStage.classList.toggle('hidden', stage !== 'options');
  toolProgressStage.classList.toggle('hidden', stage !== 'progress');
  toolResultStage.classList.toggle('hidden', stage !== 'result');
}

function formatAcceptHint(accept) {
  const map = {
    '.pdf,application/pdf': 'Dokumen PDF (.pdf)',
    'image/*': 'Gambar (JPG, PNG, WebP, BMP)',
    '.docx': 'Dokumen Word (.docx)',
    '.xlsx,.xls': 'Spreadsheet Excel (.xlsx, .xls)',
    '.pptx': 'Presentasi PowerPoint (.pptx)',
    '.md,.html,.txt': 'HTML, Markdown, atau TXT',
    '.html,.htm,.md,.markdown,.txt': 'HTML, Markdown, atau TXT'
  };
  return map[accept] || accept;
}

function openToolFlow(tool, preloadedFiles = null, opts = {}) {
  state.toolFlow.active = true;
  state.toolFlow.tool = tool;
  state.toolFlow.pickedFiles = [];
  state.toolFlow.organizePages = [];
  state.toolFlow.organizeHistory = [];
  state.toolFlow.selectedPages = new Set();
  state.toolFlow.rotateAngle = 90;
  state.toolFlow.splitMode = 'ranges';
  state.toolFlow.crop = { left: 0.02, top: 0.02, right: 0.98, bottom: 0.98, page: 1, total: 1, applyAll: true };
  state.toolFlow.edit = { mode: 'text', page: 1, total: 1, ops: [], color: '#e5322d', fontSize: 16, bold: true };
  state.toolFlow.imgRotations = [];
  showToolError('');

  document.getElementById('toolOverlayTitle').textContent = tool.name;
  document.getElementById('pickerToolName').textContent = tool.name;
  document.getElementById('pickerToolDesc').textContent = tool.desc;
  const badge = document.getElementById('pickerToolIcon');
  badge.style.background = tool.color;
  badge.innerHTML = tool.icon;
  document.getElementById('pickerAcceptHint').textContent = `Format didukung: ${formatAcceptHint(tool.accept)}`;
  document.getElementById('pickerSelectBtnText').textContent = tool.multiple ? 'Pilih File (Bisa Banyak)' : 'Pilih File dari Perangkat';
  toolFileInput.accept = tool.accept;
  toolFileInput.multiple = tool.multiple;
  toolFileInput.value = '';
  document.getElementById('toolRunBtnText').textContent = tool.name;

  toolOverlay.classList.remove('hidden');

  if (tool.kind === 'none') {
    setToolStage('options');
    renderToolOptionsStage();
    return;
  }

  if (preloadedFiles && preloadedFiles.length > 0) {
    loadPickedFiles(preloadedFiles, { skipSave: Boolean(opts.skipSave) }).then(() => proceedFromPicker());
  } else {
    setToolStage('picker');
    renderPickerVaultList();
  }
}

function closeToolFlow() {
  state.toolFlow.active = false;
  toolOverlay.classList.add('hidden');
}

document.getElementById('toolCloseBtn').addEventListener('click', () => {
  if (state.toolFlow.stage === 'options' && state.toolFlow.tool?.kind !== 'none') {
    setToolStage('picker');
    renderPickerVaultList();
  } else {
    closeToolFlow();
  }
});

function isFileCompatibleWithTool(fileName, tool) {
  const n = fileName.toLowerCase();
  if (tool.kind === 'pdf') return n.endsWith('.pdf');
  if (tool.kind === 'image') return /\.(jpg|jpeg|png|webp|bmp|gif)$/i.test(n);
  if (tool.kind === 'office') {
    if (tool.id === 'word-to-pdf') return n.endsWith('.docx');
    if (tool.id === 'excel-to-pdf') return n.endsWith('.xlsx') || n.endsWith('.xls');
    if (tool.id === 'pptx-to-pdf') return n.endsWith('.pptx');
  }
  return true;
}

function renderPickerVaultList() {
  const tool = state.toolFlow.tool;
  const compatible = state.vaultItems.filter((x) => x.folder !== 'bin' && isFileCompatibleWithTool(x.name, tool));
  document.getElementById('pickerVaultCount').textContent = `${compatible.length} file tersedia`;

  const selectedIds = new Set(state.toolFlow.pickedFiles.map((f) => f.vaultId).filter(Boolean));
  const listEl = document.getElementById('pickerVaultList');
  if (compatible.length === 0) {
    listEl.innerHTML = `<div class="empty-muted" style="grid-column:1/-1">Tidak ada file yang cocok di penyimpanan Pdfin. Gunakan tombol di atas untuk memilih file dari perangkat.</div>`;
  } else {
    listEl.innerHTML = compatible.map((item) => `
      <div class="vault-pick-item ${selectedIds.has(item.id) ? 'selected' : ''}" data-pick-vid="${item.id}">
        <div class="file-row-thumb" style="width:40px;height:50px">
          ${item.thumbDataUrl ? `<img src="${item.thumbDataUrl}" alt="" />` : `<span>${escapeHtml((item.name.split('.').pop() || 'FILE').toUpperCase())}</span>`}
        </div>
        <div style="min-width:0;flex:1">
          <div style="font-weight:700;font-size:0.84rem;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">${escapeHtml(item.name)}</div>
          <div style="font-size:0.74rem;color:var(--text-muted)">${formatBytes(item.size)}</div>
        </div>
      </div>
    `).join('');
  }

  listEl.querySelectorAll('[data-pick-vid]').forEach((el) => {
    el.addEventListener('click', () => {
      const vid = el.dataset.pickVid;
      const vItem = state.vaultItems.find((x) => x.id === vid);
      if (!vItem) return;
      const idx = state.toolFlow.pickedFiles.findIndex((p) => p.vaultId === vid);
      if (idx >= 0) {
        state.toolFlow.pickedFiles.splice(idx, 1);
      } else {
        const f = new File([vItem.blob], vItem.name, { type: vItem.mime });
        if (!tool.multiple) state.toolFlow.pickedFiles = [];
        state.toolFlow.pickedFiles.push({ file: f, info: null, thumbUrl: vItem.thumbDataUrl, vaultId: vid });
      }
      updatePickerBottomBar();
      renderPickerVaultList();
    });
  });
  updatePickerBottomBar();
}

function updatePickerBottomBar() {
  const n = state.toolFlow.pickedFiles.length;
  document.getElementById('pickerSelectedInfo').textContent = `${n} File dipilih`;
  document.getElementById('pickerNextBtn').disabled = n === 0;
}

async function loadPickedFiles(rawFiles, opts = {}) {
  const tool = state.toolFlow.tool;
  const list = tool.multiple ? rawFiles : [rawFiles[0]];
  if (!tool.multiple) state.toolFlow.pickedFiles = [];
  for (const f of list) {
    let thumbUrl = null;
    if (f.type.startsWith('image/')) {
      thumbUrl = await blobToDataUrl(f);
    } else if (f.name.toLowerCase().endsWith('.pdf')) {
      const pb = await fetchPdfPreviewBlob(f, 1, 200);
      if (pb) thumbUrl = await blobToDataUrl(pb);
    }
    state.toolFlow.pickedFiles.push({ file: f, info: null, thumbUrl });
    if (!opts.skipSave && localStorage.getItem('pdfin_autosave') !== 'false') {
      saveToVault(f, f.name, 'uploads', 'Diunggah').catch(() => {});
    }
  }
}

toolFileInput.addEventListener('change', async (e) => {
  const files = Array.from(e.target.files || []);
  if (files.length === 0) return;
  await loadPickedFiles(files);
  e.target.value = '';
  updatePickerBottomBar();
  if (state.toolFlow.pickedFiles.length > 0 && !state.toolFlow.tool.multiple) {
    proceedFromPicker();
  } else {
    renderPickerVaultList();
  }
});

const pickerDropzone = document.getElementById('pickerDropzone');
['dragenter', 'dragover'].forEach((ev) => pickerDropzone.addEventListener(ev, (e) => { e.preventDefault(); pickerDropzone.classList.add('drag-over'); }));
['dragleave', 'drop'].forEach((ev) => pickerDropzone.addEventListener(ev, (e) => { e.preventDefault(); pickerDropzone.classList.remove('drag-over'); }));
pickerDropzone.addEventListener('drop', async (e) => {
  if (e.dataTransfer?.files?.length) {
    await loadPickedFiles(Array.from(e.dataTransfer.files));
    proceedFromPicker();
  }
});

document.getElementById('pickerNextBtn').addEventListener('click', proceedFromPicker);

async function proceedFromPicker() {
  const tool = state.toolFlow.tool;
  if (state.toolFlow.pickedFiles.length === 0) return;
  for (const p of state.toolFlow.pickedFiles) {
    if (p.file.name.toLowerCase().endsWith('.pdf') && !p.info) {
      p.info = await inspectPdf(p.file);
    }
  }
  state.toolFlow.imgRotations = state.toolFlow.pickedFiles.map(() => 0);

  // Instant-run tools with no options screen (matching iLovePDF flow)
  if (['pdf-to-word', 'pdf-to-pptx', 'pdf-to-excel', 'word-to-pdf', 'pptx-to-pdf', 'repair', 'pdf-to-text'].includes(tool.id)) {
    return executeToolFlow();
  }

  setToolStage('options');
  await prepareToolOptionsState();
  renderToolOptionsStage();
}

async function prepareToolOptionsState() {
  const tool = state.toolFlow.tool;
  const first = state.toolFlow.pickedFiles[0];
  const total = first?.info?.page_count || 1;
  state.toolFlow.crop.total = total;
  state.toolFlow.crop.page = 1;
  state.toolFlow.edit.total = total;
  state.toolFlow.edit.page = 1;
  state.toolFlow.sign.total = total;
  state.toolFlow.sign.page = 1;

  if (tool.id === 'organize' || tool.id === 'split') {
    state.toolFlow.organizePages = [];
    state.toolFlow.selectedPages = new Set();
    for (let p = 1; p <= total; p++) {
      state.toolFlow.organizePages.push({ page: p, rotation: 0, thumbUrl: null });
      state.toolFlow.selectedPages.add(p);
    }
    const maxThumbs = Math.min(total, 24);
    for (let i = 0; i < maxThumbs; i++) {
      fetchPdfPreviewBlob(first.file, i + 1, 200).then(async (b) => {
        if (!b || !state.toolFlow.organizePages[i]) return;
        const url = await blobToDataUrl(b);
        state.toolFlow.organizePages[i].thumbUrl = url;
        const img = document.getElementById(`orgImg-${i}`);
        if (img) img.src = url;
      });
    }
  }
}

/* ----------------- Options & Interactive Editors ----------------- */
function renderToolOptionsStage() {
  const tool = state.toolFlow.tool;
  const visual = document.getElementById('toolVisualArea');
  const form = document.getElementById('toolFormArea');
  visual.classList.add('hidden');
  visual.innerHTML = '';
  showToolError('');

  switch (tool.id) {
    case 'merge':
      form.innerHTML = `
        <div class="opt-list-section">Seret atau atur urutan penggabungan PDF (${state.toolFlow.pickedFiles.length} file)</div>
        <div id="mergeFilesList">
          ${state.toolFlow.pickedFiles.map((p, i) => `
            <div class="merge-order-row" data-midx="${i}">
              <div class="file-row-thumb" style="width:42px;height:54px">${p.thumbUrl ? `<img src="${p.thumbUrl}"/>` : 'PDF'}</div>
              <div style="flex:1;min-width:0">
                <strong style="font-size:0.9rem;display:block;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${escapeHtml(p.file.name)}</strong>
                <span style="font-size:0.76rem;color:var(--text-muted)">${formatBytes(p.file.size)}${p.info ? ` &bull; ${p.info.page_count} hal` : ''}</span>
              </div>
              <button type="button" class="mini-btn" data-mact="up" data-idx="${i}">&uarr;</button>
              <button type="button" class="mini-btn" data-mact="dn" data-idx="${i}">&darr;</button>
              <button type="button" class="mini-btn danger" data-mact="rm" data-idx="${i}">&times;</button>
            </div>
          `).join('')}
        </div>
        <div style="margin-top:12px">
          <label class="opt-list-section" style="display:block">Nama File Output</label>
          <input type="text" id="optMergeOutName" class="opt-input-clean" value="pdfin-merged.pdf" />
        </div>
      `;
      form.querySelectorAll('[data-mact]').forEach((b) => b.addEventListener('click', () => {
        const i = Number(b.dataset.idx);
        const a = b.dataset.mact;
        const arr = state.toolFlow.pickedFiles;
        if (a === 'up' && i > 0) [arr[i - 1], arr[i]] = [arr[i], arr[i - 1]];
        else if (a === 'dn' && i < arr.length - 1) [arr[i + 1], arr[i]] = [arr[i], arr[i + 1]];
        else if (a === 'rm' && arr.length > 1) arr.splice(i, 1);
        renderToolOptionsStage();
      }));
      break;

    case 'split': {
      const total = state.toolFlow.pickedFiles[0]?.info?.page_count || 1;
      form.innerHTML = `
        <div class="opt-list-section">Pilih Mode Pemisahan (${total} halaman)</div>
        <label class="opt-row-item"><div class="opt-row-copy"><strong>Split by ranges</strong><span>Ekstrak rentang halaman kustom (mis. 1-2, 4)</span></div><input type="radio" name="splitMode" value="ranges" checked /></label>
        <label class="opt-row-item"><div class="opt-row-copy"><strong>Fixed ranges</strong><span>Bagi setiap N halaman menjadi PDF terpisah</span></div><input type="radio" name="splitMode" value="every" /></label>
        <label class="opt-row-item"><div class="opt-row-copy"><strong>Delete pages</strong><span>Hapus halaman tertentu dari dokumen PDF</span></div><input type="radio" name="splitMode" value="delete" /></label>
        <label class="opt-row-item"><div class="opt-row-copy"><strong>Extract all pages</strong><span>Setiap halaman menjadi 1 file PDF terpisah (.zip)</span></div><input type="radio" name="splitMode" value="all" /></label>
        <div id="splitRangeBox" style="margin-top:12px">
          <label class="opt-list-section">Rentang / Nomor Halaman</label>
          <input type="text" id="optSplitRanges" class="opt-input-clean" value="1" placeholder="mis. 1-3, 5" />
          <label style="display:flex;align-items:center;gap:8px;margin-top:10px;font-size:0.86rem">
            <input type="checkbox" id="optSplitMerge" checked /> Gabungkan rentang terpilih jadi 1 PDF
          </label>
        </div>
        <div id="splitEveryBox" class="hidden" style="margin-top:12px">
          <label class="opt-list-section">Halaman per File</label>
          <input type="number" id="optSplitEveryN" class="opt-input-clean" min="1" value="1" />
        </div>
      `;
      form.querySelectorAll('input[name="splitMode"]').forEach((r) => r.addEventListener('change', () => {
        const v = form.querySelector('input[name="splitMode"]:checked').value;
        document.getElementById('splitRangeBox').classList.toggle('hidden', v === 'every' || v === 'all');
        document.getElementById('splitEveryBox').classList.toggle('hidden', v !== 'every');
      }));
      break;
    }

    case 'organize':
      visual.classList.remove('hidden');
      renderOrganizeWorkspace();
      form.innerHTML = `<p class="empty-muted">Klik kartu halaman untuk memilih, lalu gunakan toolbar kiri untuk Putar, Duplikat, Tambah Halaman Kosong, Geser, atau Hapus.</p>`;
      break;

    case 'compress':
      form.innerHTML = `
        <div class="opt-list-section">Tingkat Kompresi</div>
        <label class="opt-row-item"><div class="opt-row-copy"><strong>Extreme Compression</strong><span>Ukuran paling kecil, reduksi gambar lebih agresif</span></div><input type="radio" name="compLevel" value="extreme" /></label>
        <label class="opt-row-item"><div class="opt-row-copy"><strong>Recommended Compression</strong><span>Kualitas tinggi, ukuran kecil (Disarankan)</span></div><input type="radio" name="compLevel" value="recommended" checked /></label>
        <label class="opt-row-item"><div class="opt-row-copy"><strong>Low Compression</strong><span>Kualitas maksimal, optimasi stream saja</span></div><input type="radio" name="compLevel" value="low" /></label>
      `;
      break;

    case 'rotate': {
      const f = state.toolFlow.pickedFiles[0];
      form.innerHTML = `
        <div class="opt-list-section">Putar PDF sesuai keinginan Anda</div>
        <div class="merge-order-row" style="padding:14px">
          <div class="file-row-thumb" style="width:58px;height:74px">
            <img id="rotatePreviewImg" src="${f?.thumbUrl || ''}" style="transform:rotate(${state.toolFlow.rotateAngle}deg);transition:transform 0.2s" />
          </div>
          <div style="flex:1">
            <strong>${escapeHtml(f?.file.name || '')}</strong>
            <div style="font-size:0.8rem;color:var(--text-muted)">Rotasi saat ini: <strong id="rotAngleLbl">${state.toolFlow.rotateAngle}&deg;</strong></div>
          </div>
          <button type="button" class="btn-primary-sm" id="tapRotateBtn">&#8635; Putar 90&deg;</button>
        </div>
        <div style="margin-top:12px">
          <label class="opt-list-section">Target Halaman</label>
          <input type="text" id="optRotatePages" class="opt-input-clean" value="all" placeholder="all atau 1,3-5" />
        </div>
      `;
      document.getElementById('tapRotateBtn').addEventListener('click', () => {
        state.toolFlow.rotateAngle = (state.toolFlow.rotateAngle + 90) % 360 || 90;
        if (state.toolFlow.rotateAngle === 0) state.toolFlow.rotateAngle = 90;
        document.getElementById('rotatePreviewImg').style.transform = `rotate(${state.toolFlow.rotateAngle}deg)`;
        document.getElementById('rotAngleLbl').textContent = `${state.toolFlow.rotateAngle}°`;
      });
      break;
    }

    case 'pdf-to-jpg':
      form.innerHTML = `
        <label class="opt-row-item"><div class="opt-row-copy"><strong>Pages to JPG / PNG</strong><span>Konversi setiap halaman PDF menjadi gambar</span></div><input type="radio" name="p2jMode" value="pages" checked /></label>
        <label class="opt-row-item"><div class="opt-row-copy"><strong>Extract images</strong><span>Ekstrak gambar yang tertanam di dalam PDF</span></div><input type="radio" name="p2jMode" value="extract" /></label>
        <div class="opt-list-section">Kualitas &amp; Format</div>
        <label class="opt-row-item"><div class="opt-row-copy"><strong>Medium (150 DPI)</strong><span>Cepat dan ukuran ringan</span></div><input type="radio" name="p2jDpi" value="150" checked /></label>
        <label class="opt-row-item"><div class="opt-row-copy"><strong>High (300 DPI)</strong><span>Resolusi tajam kualitas cetak</span></div><input type="radio" name="p2jDpi" value="300" /></label>
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Format Output</strong></div>
          <select id="optP2jFmt" class="inline-select"><option value="jpg">JPG</option><option value="png">PNG</option></select>
        </div>
      `;
      break;

    case 'jpg-to-pdf':
      form.innerHTML = `
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Orientasi Halaman</strong></div>
          <select id="optI2pOrient" class="inline-select"><option value="auto">Otomatis</option><option value="portrait">Portrait</option><option value="landscape">Landscape</option></select>
        </div>
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Ukuran Kertas</strong></div>
          <select id="optI2pSize" class="inline-select"><option value="a4">A4</option><option value="letter">Letter</option><option value="fit">Sesuai Gambar</option></select>
        </div>
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Tambah Margin Halaman</strong><span>Beri jarak tepi pada PDF</span></div>
          <label class="switch"><input type="checkbox" id="optI2pMargin" checked /><span class="slider"></span></label>
        </div>
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Gabung ke 1 PDF</strong><span>Satukan semua gambar dalam satu PDF</span></div>
          <label class="switch"><input type="checkbox" id="optI2pMerge" checked /><span class="slider"></span></label>
        </div>
      `;
      break;

    case 'page-numbers':
      form.innerHTML = `
        <div class="opt-list-section">Format Teks</div>
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Format Nomor</strong></div>
          <select id="pnFormat" class="inline-select"><option value="number">Angka (1, 2, 3)</option><option value="page_of">Page 1 of N</option><option value="slash">1 / N</option></select>
        </div>
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Gaya Font</strong></div>
          <select id="pnFontStyle" class="inline-select"><option value="regular">Regular</option><option value="bold">Bold</option><option value="italic">Italic</option></select>
        </div>
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Ukuran &amp; Warna</strong></div>
          <div style="display:flex;gap:8px;align-items:center">
            <input type="number" id="pnSize" value="12" min="8" max="32" class="inline-select" style="width:68px" />
            <input type="color" id="pnColor" value="#111827" style="width:36px;height:32px;border:none;border-radius:6px" />
          </div>
        </div>
        <div class="opt-list-section">Posisi Nomor Halaman</div>
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Posisi</strong></div>
          <select id="pnPosition" class="inline-select">
            <option value="bottom-center">Bawah Tengah</option>
            <option value="bottom-right">Bawah Kanan</option>
            <option value="bottom-left">Bawah Kiri</option>
            <option value="top-center">Atas Tengah</option>
            <option value="top-right">Atas Kanan</option>
            <option value="top-left">Atas Kiri</option>
          </select>
        </div>
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Nomor Awal</strong></div>
          <input type="number" id="pnStart" value="1" min="1" class="inline-select" style="width:80px" />
        </div>
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Lewati Halaman Pertama</strong><span>Jangan beri nomor pada sampul</span></div>
          <label class="switch"><input type="checkbox" id="pnSkipFirst" /><span class="slider"></span></label>
        </div>
      `;
      break;

    case 'watermark':
      form.innerHTML = `
        <div class="segmented-pill">
          <button type="button" class="seg-btn active" data-wmkind="text">Teks</button>
          <button type="button" class="seg-btn" data-wmkind="image">Gambar</button>
        </div>
        <input type="hidden" id="wmKind" value="text" />
        <div id="wmTextGroup">
          <label class="opt-list-section">Teks Watermark</label>
          <input type="text" id="wmText" class="opt-input-clean" value="RAHASIA - PDFIN" />
          <div class="opt-row-item"><div class="opt-row-copy"><strong>Gaya, Ukuran &amp; Warna</strong></div>
            <div style="display:flex;gap:6px;align-items:center">
              <select id="wmFontStyle" class="inline-select"><option value="bold">Bold</option><option value="regular">Regular</option><option value="italic">Italic</option></select>
              <input type="number" id="wmFontSize" value="44" min="10" max="140" class="inline-select" style="width:66px" />
              <input type="color" id="wmColor" value="#e5322d" style="width:36px;height:32px;border:none;border-radius:6px" />
            </div>
          </div>
        </div>
        <div id="wmImgGroup" class="hidden" style="margin-bottom:12px">
          <label class="opt-list-section">Pilih Gambar Watermark (PNG/JPG)</label>
          <input type="file" id="wmImgInput" accept="image/png,image/jpeg" class="opt-input-clean" />
        </div>
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Posisi</strong></div>
          <select id="wmPosition" class="inline-select">
            <option value="center">Tengah</option><option value="tile">Pola Ubin (Tile)</option>
            <option value="top-left">Kiri Atas</option><option value="top-right">Kanan Atas</option>
            <option value="bottom-left">Kiri Bawah</option><option value="bottom-right">Kanan Bawah</option>
          </select>
        </div>
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Lapisan (Layer)</strong></div>
          <select id="wmLayer" class="inline-select"><option value="over">Di Atas Konten</option><option value="under">Di Bawah Konten</option></select>
        </div>
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Transparansi</strong><span id="wmOpLbl">0.35</span></div>
          <input type="range" id="wmOpacity" min="0.1" max="1" step="0.05" value="0.35" />
        </div>
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Rotasi</strong><span id="wmRotLbl">-35&deg;</span></div>
          <input type="range" id="wmRotation" min="-90" max="90" step="5" value="-35" />
        </div>
      `;
      form.querySelectorAll('[data-wmkind]').forEach((b) => b.addEventListener('click', () => {
        form.querySelectorAll('[data-wmkind]').forEach((x) => x.classList.remove('active'));
        b.classList.add('active');
        const k = b.dataset.wmkind;
        document.getElementById('wmKind').value = k;
        document.getElementById('wmTextGroup').classList.toggle('hidden', k !== 'text');
        document.getElementById('wmImgGroup').classList.toggle('hidden', k !== 'image');
      }));
      document.getElementById('wmOpacity').addEventListener('input', (e) => { document.getElementById('wmOpLbl').textContent = e.target.value; });
      document.getElementById('wmRotation').addEventListener('input', (e) => { document.getElementById('wmRotLbl').textContent = `${e.target.value}°`; });
      break;

    case 'protect':
      form.innerHTML = `
        <div class="opt-list-section">Masukkan kata sandi untuk dokumen Anda</div>
        <label class="opt-list-section">Password</label>
        <input type="password" id="optProtectPw1" class="opt-input-clean" placeholder="Ketik password..." />
        <label class="opt-list-section" style="margin-top:12px;display:block">Konfirmasi Password</label>
        <input type="password" id="optProtectPw2" class="opt-input-clean" placeholder="Ulangi password..." />
      `;
      break;

    case 'unlock':
      form.innerHTML = `
        <div class="opt-list-section">Masukkan password PDF saat ini untuk membuka kunci</div>
        <input type="password" id="optUnlockPw" class="opt-input-clean" placeholder="Password PDF..." />
      `;
      break;

    case 'ocr':
      form.innerHTML = `
        <div class="opt-list-section">Pilih bahasa dokumen untuk meningkatkan akurasi OCR</div>
        <div class="chip-row" id="ocrSelectedChips">${Array.from(state.toolFlow.ocrLangs).map((l) => `<span class="filter-chip active">${escapeHtml(l)}</span>`).join('')}</div>
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Tingkatkan Kontras Pindaian</strong><span>Bersihkan latar belakang &amp; pertajam teks</span></div>
          <label class="switch"><input type="checkbox" id="optOcrEnhance" checked /><span class="slider"></span></label>
        </div>
        <div style="max-height:260px;overflow-y:auto;margin-top:8px">
          ${OCR_LANGUAGES.map((lang) => `
            <label class="opt-row-item">
              <div class="opt-row-copy"><strong>${escapeHtml(lang)}</strong></div>
              <input type="checkbox" data-ocrlang="${escapeHtml(lang)}" ${state.toolFlow.ocrLangs.has(lang) ? 'checked' : ''} />
            </label>
          `).join('')}
        </div>
      `;
      form.querySelectorAll('[data-ocrlang]').forEach((cb) => cb.addEventListener('change', () => {
        const l = cb.dataset.ocrlang;
        if (cb.checked) state.toolFlow.ocrLangs.add(l); else state.toolFlow.ocrLangs.delete(l);
        document.getElementById('ocrSelectedChips').innerHTML = Array.from(state.toolFlow.ocrLangs).map((x) => `<span class="filter-chip active">${escapeHtml(x)}</span>`).join('');
      }));
      break;

    case 'pdfa':
      form.innerHTML = `
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Level Konformitas PDF/A</strong></div>
          <select id="optPdfaLevel" class="inline-select"><option value="2b">PDF/A-2b</option><option value="1b">PDF/A-1b</option><option value="3b">PDF/A-3b</option></select>
        </div>
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Izinkan Downgrade</strong><span>Sesuaikan level konformitas jika ditemukan elemen tertentu</span></div>
          <label class="switch"><input type="checkbox" id="optPdfaDown" checked /><span class="slider"></span></label>
        </div>
      `;
      break;

    case 'crop':
      visual.classList.remove('hidden');
      renderCropWorkspace();
      form.innerHTML = `
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Terapkan ke semua halaman</strong></div>
          <label class="switch"><input type="checkbox" id="optCropAll" ${state.toolFlow.crop.applyAll ? 'checked' : ''} /><span class="slider"></span></label>
        </div>
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Preset Cepat</strong></div>
          <div style="display:flex;gap:6px">
            <button type="button" class="mini-btn" id="cropResetBtn">Reset</button>
            <button type="button" class="mini-btn" id="cropMarginBtn">Margin 10%</button>
            <button type="button" class="mini-btn" id="cropTightBtn">Rapat 20%</button>
          </div>
        </div>
      `;
      document.getElementById('optCropAll').addEventListener('change', (e) => { state.toolFlow.crop.applyAll = e.target.checked; });
      document.getElementById('cropResetBtn').addEventListener('click', () => { Object.assign(state.toolFlow.crop, { left: 0.02, top: 0.02, right: 0.98, bottom: 0.98 }); updateCropBoxDom(); });
      document.getElementById('cropMarginBtn').addEventListener('click', () => { Object.assign(state.toolFlow.crop, { left: 0.1, top: 0.1, right: 0.9, bottom: 0.9 }); updateCropBoxDom(); });
      document.getElementById('cropTightBtn').addEventListener('click', () => { Object.assign(state.toolFlow.crop, { left: 0.18, top: 0.18, right: 0.82, bottom: 0.82 }); updateCropBoxDom(); });
      break;

    case 'edit-pdf':
      visual.classList.remove('hidden');
      renderEditPdfWorkspace();
      form.innerHTML = `<p class="empty-muted">Pilih mode di atas halaman: Ketuk untuk menaruh teks, atau seret untuk menyorot / menyensor / mencoret pena.</p>`;
      break;

    case 'sign':
      visual.classList.remove('hidden');
      renderSignWorkspace();
      form.innerHTML = `
        <div style="display:flex;gap:10px;flex-wrap:wrap;margin-top:8px">
          <button type="button" class="btn-primary-pill" id="openSignPadBtn">Gambar / Ubah Tanda Tangan</button>
        </div>
      `;
      document.getElementById('openSignPadBtn').addEventListener('click', openSignaturePadModal);
      break;

    case 'create-pdf':
    case 'html-to-pdf':
      form.innerHTML = `
        <div class="segmented-pill">
          <button type="button" class="seg-btn ${tool.id === 'create-pdf' ? 'active' : ''}" data-cmode="template">Template Kertas</button>
          <button type="button" class="seg-btn ${tool.id === 'html-to-pdf' ? 'active' : ''}" data-cmode="document">Tulis Dokumen (MD/HTML)</button>
        </div>
        <input type="hidden" id="optCreateMode" value="${tool.id === 'html-to-pdf' ? 'document' : 'template'}" />
        <div id="createTemplateBox" class="${tool.id === 'html-to-pdf' ? 'hidden' : ''}">
          <div class="opt-row-item"><div class="opt-row-copy"><strong>Jenis Kertas</strong></div>
            <select id="optTplType" class="inline-select"><option value="blank">Polos (Blank)</option><option value="lined">Bergaris (Lined)</option><option value="grid">Kotak (Grid)</option><option value="dots">Titik (Dotted)</option></select>
          </div>
          <div class="opt-row-item"><div class="opt-row-copy"><strong>Jumlah Halaman</strong></div>
            <input type="number" id="optTplCount" value="2" min="1" max="50" class="inline-select" style="width:80px" />
          </div>
        </div>
        <div id="createDocBox" class="${tool.id === 'create-pdf' ? 'hidden' : ''}">
          <div class="opt-row-item"><div class="opt-row-copy"><strong>Format Teks</strong></div>
            <select id="optDocFmt" class="inline-select"><option value="markdown">Markdown (.md)</option><option value="html">HTML (.html)</option><option value="text">Teks Biasa</option></select>
          </div>
          <textarea id="optDocContent" class="opt-input-clean" rows="8"># Dokumen Baru Pdfin\n\nTulis catatan atau laporan Anda di sini untuk langsung dikonversi menjadi PDF.\n\n- Poin 1\n- Poin 2</textarea>
        </div>
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Ukuran Kertas</strong></div>
          <select id="optCreateSize" class="inline-select"><option value="a4">A4</option><option value="letter">Letter</option></select>
        </div>
      `;
      form.querySelectorAll('[data-cmode]').forEach((b) => b.addEventListener('click', () => {
        form.querySelectorAll('[data-cmode]').forEach((x) => x.classList.remove('active'));
        b.classList.add('active');
        const m = b.dataset.cmode;
        document.getElementById('optCreateMode').value = m;
        document.getElementById('createTemplateBox').classList.toggle('hidden', m !== 'template');
        document.getElementById('createDocBox').classList.toggle('hidden', m !== 'document');
      }));
      break;

    case 'excel-to-pdf':
      form.innerHTML = `<div class="opt-row-item"><div class="opt-row-copy"><strong>Orientasi Tabel</strong></div><select id="optExcelOrient" class="inline-select"><option value="landscape">Landscape</option><option value="portrait">Portrait</option></select></div>`;
      break;

    case 'img-compress':
      form.innerHTML = `
        <div class="opt-list-section">Tingkat Kompresi Gambar (${state.toolFlow.pickedFiles.length} file)</div>
        <label class="opt-row-item"><div class="opt-row-copy"><strong>Ekstrem</strong><span>Ukuran paling kecil</span></div><input type="radio" name="imgCompLvl" value="extreme" /></label>
        <label class="opt-row-item"><div class="opt-row-copy"><strong>Direkomendasikan</strong><span>Kualitas optimal &amp; ringan</span></div><input type="radio" name="imgCompLvl" value="recommended" checked /></label>
        <label class="opt-row-item"><div class="opt-row-copy"><strong>Ringan</strong><span>Kualitas tertinggi</span></div><input type="radio" name="imgCompLvl" value="low" /></label>
      `;
      break;

    case 'img-resize':
      form.innerHTML = `
        <div class="opt-row-item"><div class="opt-row-copy"><strong>Mode Ubah Ukuran</strong></div>
          <select id="optResizeMode" class="inline-select"><option value="percent">Persentase (%)</option><option value="pixels">Piksel (px)</option></select>
        </div>
        <div id="resizePctBox" class="opt-row-item"><div class="opt-row-copy"><strong>Skala (%)</strong></div>
          <input type="number" id="optResizePct" value="50" min="5" max="400" class="inline-select" style="width:90px" />
        </div>
        <div id="resizePxBox" class="hidden">
          <div class="opt-row-item"><div class="opt-row-copy"><strong>Lebar (Width px)</strong></div><input type="number" id="optResizeW" value="1080" class="inline-select" style="width:100px" /></div>
          <div class="opt-row-item"><div class="opt-row-copy"><strong>Tinggi (Height px)</strong></div><input type="number" id="optResizeH" value="0" placeholder="0 = otomatis" class="inline-select" style="width:100px" /></div>
        </div>
      `;
      document.getElementById('optResizeMode').addEventListener('change', (e) => {
        const isPct = e.target.value === 'percent';
        document.getElementById('resizePctBox').classList.toggle('hidden', !isPct);
        document.getElementById('resizePxBox').classList.toggle('hidden', isPct);
      });
      break;

    case 'img-to-jpg':
      form.innerHTML = `<div class="opt-row-item"><div class="opt-row-copy"><strong>Kualitas JPG</strong><span id="jpgQLbl">90%</span></div><input type="range" id="optJpgQ" min="40" max="100" value="90" /></div>`;
      document.getElementById('optJpgQ').addEventListener('input', (e) => { document.getElementById('jpgQLbl').textContent = `${e.target.value}%`; });
      break;

    case 'img-from-jpg':
      form.innerHTML = `<div class="opt-row-item"><div class="opt-row-copy"><strong>Format Tujuan</strong></div><select id="optFromJpgFmt" class="inline-select"><option value="png">PNG (Lossless)</option><option value="webp">WebP (Modern)</option><option value="bmp">BMP</option></select></div>`;
      break;

    default:
      form.innerHTML = `<p class="empty-muted">Siap diproses oleh mesin Rust.</p>`;
  }
}

/* ----------------- Organize PDF Workspace (Floating Rail) ----------------- */
function renderOrganizeWorkspace() {
  const visual = document.getElementById('toolVisualArea');
  const pages = state.toolFlow.organizePages;
  const sel = state.toolFlow.selectedPages;

  visual.innerHTML = `
    <div class="organize-shell">
      <div class="organize-pill-rail">
        <button type="button" class="org-rail-btn" data-org="del" title="Hapus Terpilih"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14H6L5 6"/></svg></button>
        <button type="button" class="org-rail-btn" data-org="dup" title="Duplikat"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg></button>
        <button type="button" class="org-rail-btn" data-org="rot" title="Putar 90°"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/></svg></button>
        <button type="button" class="org-rail-btn" data-org="blank" title="Tambah Halaman Kosong"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z"/><path d="M12 11v6M9 14h6"/></svg></button>
        <button type="button" class="org-rail-btn" data-org="left" title="Geser Kiri">&larr;</button>
        <button type="button" class="org-rail-btn" data-org="right" title="Geser Kanan">&rarr;</button>
        <button type="button" class="org-rail-btn" data-org="all" title="Pilih Semua">&#10003;</button>
        <button type="button" class="org-rail-btn" data-org="none" title="Batal Pilih">&times;</button>
      </div>
      <div class="organize-pages-grid">
        ${pages.map((p, idx) => `
          <div class="org-page-card ${sel.has(idx) ? 'selected' : ''}" data-oidx="${idx}">
            ${p.page === 0
              ? `<div style="height:155px;display:grid;place-items:center;color:var(--text-muted);font-size:0.78rem;border:1px dashed var(--border)">Halaman Kosong</div>`
              : `<img id="orgImg-${idx}" src="${p.thumbUrl || ''}" style="transform:rotate(${p.rotation}deg)" alt="Hal ${p.page}" />`}
            <div style="font-size:0.74rem;color:#475569;margin-top:4px;margin-bottom:24px">${p.page === 0 ? 'Kosong' : `Hal ${p.page}`}</div>
            <div class="org-check-dot">&#10003;</div>
          </div>
        `).join('')}
      </div>
    </div>
  `;

  visual.querySelectorAll('[data-oidx]').forEach((card) => {
    card.addEventListener('click', () => {
      const idx = Number(card.dataset.oidx);
      if (sel.has(idx)) sel.delete(idx); else sel.add(idx);
      renderOrganizeWorkspace();
    });
  });

  visual.querySelectorAll('[data-org]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const act = btn.dataset.org;
      const targets = Array.from(sel).sort((a, b) => a - b);
      if (act === 'all') { pages.forEach((_, i) => sel.add(i)); }
      else if (act === 'none') { sel.clear(); }
      else if (act === 'blank') {
        pages.push({ page: 0, rotation: 0, thumbUrl: null });
      } else if (targets.length === 0) {
        return showToolError('Pilih minimal 1 halaman terlebih dahulu.');
      } else if (act === 'rot') {
        targets.forEach((i) => { pages[i].rotation = (pages[i].rotation + 90) % 360; });
      } else if (act === 'dup') {
        const idx = targets[targets.length - 1];
        pages.splice(idx + 1, 0, { ...pages[idx] });
      } else if (act === 'del') {
        if (pages.length - targets.length < 1) return showToolError('Minimal harus tersisa 1 halaman.');
        for (let k = targets.length - 1; k >= 0; k--) pages.splice(targets[k], 1);
        sel.clear();
      } else if (act === 'left' && targets[0] > 0) {
        const i = targets[0];
        [pages[i - 1], pages[i]] = [pages[i], pages[i - 1]];
        sel.clear(); sel.add(i - 1);
      } else if (act === 'right' && targets[0] < pages.length - 1) {
        const i = targets[0];
        [pages[i + 1], pages[i]] = [pages[i], pages[i + 1]];
        sel.clear(); sel.add(i + 1);
      }
      renderOrganizeWorkspace();
    });
  });
}

/* ----------------- Crop PDF Workspace ----------------- */
async function renderCropWorkspace() {
  const visual = document.getElementById('toolVisualArea');
  const c = state.toolFlow.crop;
  const f = state.toolFlow.pickedFiles[0];
  visual.innerHTML = `
    <div style="display:flex;flex-direction:column;align-items:center;gap:10px;margin-bottom:14px">
      <div style="display:flex;align-items:center;gap:12px;font-size:0.86rem;font-weight:700">
        <button type="button" class="mini-btn" id="cropPrevPg">&larr;</button>
        <span>Halaman ${c.page} dari ${c.total}</span>
        <button type="button" class="mini-btn" id="cropNextPg">&rarr;</button>
      </div>
      <div class="stage-canvas-frame" id="cropStageFrame">
        <img id="cropStageImg" alt="Crop preview" style="display:none" />
        <div class="crop-overlay-box" id="cropOverlayBox">
          <div class="crop-handle nw" data-ch="nw"></div>
          <div class="crop-handle ne" data-ch="ne"></div>
          <div class="crop-handle sw" data-ch="sw"></div>
          <div class="crop-handle se" data-ch="se"></div>
        </div>
      </div>
    </div>
  `;
  document.getElementById('cropPrevPg').addEventListener('click', () => { if (c.page > 1) { c.page--; renderCropWorkspace(); } });
  document.getElementById('cropNextPg').addEventListener('click', () => { if (c.page < c.total) { c.page++; renderCropWorkspace(); } });

  const blob = await fetchPdfPreviewBlob(f.file, c.page, 640);
  const img = document.getElementById('cropStageImg');
  if (img && blob) {
    img.style.display = '';
    img.src = await blobToDataUrl(blob);
    img.onload = () => updateCropBoxDom();
  } else {
    showToolError('Pratinjau halaman tidak tersedia. Jika PDF terproteksi kata sandi, buka kunci dengan Unlock PDF terlebih dahulu.');
  }
  bindCropBoxEvents();
}

function updateCropBoxDom() {
  const box = document.getElementById('cropOverlayBox');
  const c = state.toolFlow.crop;
  if (!box) return;
  box.style.left = `${c.left * 100}%`;
  box.style.top = `${c.top * 100}%`;
  box.style.width = `${(c.right - c.left) * 100}%`;
  box.style.height = `${(c.bottom - c.top) * 100}%`;
}

function bindCropBoxEvents() {
  const frame = document.getElementById('cropStageFrame');
  const box = document.getElementById('cropOverlayBox');
  if (!frame || !box) return;
  let dragType = null, sx = 0, sy = 0, snap = null;

  box.addEventListener('pointerdown', (e) => {
    dragType = e.target.dataset.ch || 'move';
    sx = e.clientX; sy = e.clientY;
    snap = { ...state.toolFlow.crop };
    box.setPointerCapture(e.pointerId);
  });
  box.addEventListener('pointermove', (e) => {
    if (!dragType) return;
    const r = frame.getBoundingClientRect();
    const dx = (e.clientX - sx) / r.width;
    const dy = (e.clientY - sy) / r.height;
    const c = state.toolFlow.crop;
    if (dragType === 'move') {
      const w = snap.right - snap.left, h = snap.bottom - snap.top;
      c.left = Math.max(0, Math.min(1 - w, snap.left + dx));
      c.top = Math.max(0, Math.min(1 - h, snap.top + dy));
      c.right = c.left + w; c.bottom = c.top + h;
    } else {
      if (dragType.includes('w')) c.left = Math.max(0, Math.min(snap.right - 0.1, snap.left + dx));
      if (dragType.includes('e')) c.right = Math.min(1, Math.max(snap.left + 0.1, snap.right + dx));
      if (dragType.includes('n')) c.top = Math.max(0, Math.min(snap.bottom - 0.1, snap.top + dy));
      if (dragType.includes('s')) c.bottom = Math.min(1, Math.max(snap.top + 0.1, snap.bottom + dy));
    }
    updateCropBoxDom();
  });
  box.addEventListener('pointerup', () => { dragType = null; });
}

/* ----------------- Edit PDF Workspace ----------------- */
async function renderEditPdfWorkspace() {
  const visual = document.getElementById('toolVisualArea');
  const ed = state.toolFlow.edit;
  const f = state.toolFlow.pickedFiles[0];
  visual.innerHTML = `
    <div style="display:flex;flex-direction:column;align-items:center;gap:10px;margin-bottom:14px">
      <div style="display:flex;flex-wrap:wrap;gap:6px;justify-content:center;align-items:center">
        <button type="button" class="filter-chip ${ed.mode === 'text' ? 'active' : ''}" data-emode="text">T+ Teks</button>
        <button type="button" class="filter-chip ${ed.mode === 'highlight' ? 'active' : ''}" data-emode="highlight">Sorot</button>
        <button type="button" class="filter-chip ${ed.mode === 'redact' ? 'active' : ''}" data-emode="redact">Sensor Hitam</button>
        <button type="button" class="filter-chip ${ed.mode === 'ink' ? 'active' : ''}" data-emode="ink">Pena</button>
        <input type="color" id="editColorInput" value="${ed.color}" style="width:32px;height:28px;border:none;border-radius:6px" />
        <button type="button" class="mini-btn" id="editUndoBtn">Undo (${ed.ops.length})</button>
      </div>
      <div style="display:flex;align-items:center;gap:12px;font-size:0.84rem;font-weight:700">
        <button type="button" class="mini-btn" id="editPrevPg">&larr;</button>
        <span>Halaman ${ed.page} dari ${ed.total}</span>
        <button type="button" class="mini-btn" id="editNextPg">&rarr;</button>
      </div>
      <div class="stage-canvas-frame" id="editStageFrame">
        <img id="editStageImg" alt="Edit PDF" />
        <canvas id="editOverlayCanvas" class="edit-overlay-canvas"></canvas>
      </div>
    </div>
  `;

  visual.querySelectorAll('[data-emode]').forEach((b) => b.addEventListener('click', () => {
    ed.mode = b.dataset.emode;
    renderEditPdfWorkspace();
  }));
  document.getElementById('editColorInput').addEventListener('input', (e) => { ed.color = e.target.value; });
  document.getElementById('editUndoBtn').addEventListener('click', () => { ed.ops.pop(); renderEditPdfWorkspace(); });
  document.getElementById('editPrevPg').addEventListener('click', () => { if (ed.page > 1) { ed.page--; renderEditPdfWorkspace(); } });
  document.getElementById('editNextPg').addEventListener('click', () => { if (ed.page < ed.total) { ed.page++; renderEditPdfWorkspace(); } });

  const blob = await fetchPdfPreviewBlob(f.file, ed.page, 640);
  const img = document.getElementById('editStageImg');
  if (img && blob) {
    img.style.display = '';
    img.src = await blobToDataUrl(blob);
    img.onload = () => initEditCanvasOverlay();
  } else {
    if (img) img.style.display = 'none';
    showToolError('Pratinjau PDF tidak dapat dimuat. Jika file ini terproteksi kata sandi, gunakan Unlock PDF terlebih dahulu.');
  }
}

function initEditCanvasOverlay() {
  const img = document.getElementById('editStageImg');
  const canvas = document.getElementById('editOverlayCanvas');
  if (!img || !canvas) return;
  canvas.width = img.clientWidth || 400;
  canvas.height = img.clientHeight || 560;
  redrawEditCanvas();

  let activeInk = null, rectStart = null;
  const normPt = (e) => {
    const r = canvas.getBoundingClientRect();
    return [(e.clientX - r.left) / r.width, (e.clientY - r.top) / r.height];
  };

  canvas.onpointerdown = (e) => {
    const ed = state.toolFlow.edit;
    const [nx, ny] = normPt(e);
    if (ed.mode === 'text') {
      const txt = prompt('Masukkan teks yang ingin ditambahkan:', 'Catatan Pdfin');
      if (txt && txt.trim()) {
        ed.ops.push({ type: 'text', page: ed.page, x_norm: nx, y_norm: ny, text: txt.trim(), font_size: ed.fontSize, color: ed.color, bold: ed.bold });
        document.getElementById('editUndoBtn').textContent = `Undo (${ed.ops.length})`;
        redrawEditCanvas();
      }
      return;
    }
    canvas.setPointerCapture(e.pointerId);
    if (ed.mode === 'ink') {
      activeInk = { type: 'ink', page: ed.page, points: [[nx, ny]], color: ed.color, stroke_width: 2.8 };
      ed.ops.push(activeInk);
    } else {
      rectStart = [nx, ny];
    }
  };
  canvas.onpointermove = (e) => {
    const ed = state.toolFlow.edit;
    const [nx, ny] = normPt(e);
    if (activeInk) {
      activeInk.points.push([nx, ny]);
      redrawEditCanvas();
    } else if (rectStart) {
      redrawEditCanvas();
      const ctx = canvas.getContext('2d');
      ctx.save();
      ctx.fillStyle = ed.mode === 'redact' ? 'rgba(17,24,39,0.85)' : 'rgba(253,224,71,0.5)';
      const x = Math.min(rectStart[0], nx) * canvas.width;
      const y = Math.min(rectStart[1], ny) * canvas.height;
      const w = Math.abs(nx - rectStart[0]) * canvas.width;
      const h = Math.abs(ny - rectStart[1]) * canvas.height;
      ctx.fillRect(x, y, w, h);
      ctx.restore();
    }
  };
  canvas.onpointerup = (e) => {
    const ed = state.toolFlow.edit;
    if (activeInk) {
      activeInk = null;
      document.getElementById('editUndoBtn').textContent = `Undo (${ed.ops.length})`;
      redrawEditCanvas();
    } else if (rectStart) {
      const [nx, ny] = normPt(e);
      const x = Math.min(rectStart[0], nx), y = Math.min(rectStart[1], ny);
      const w = Math.abs(nx - rectStart[0]), h = Math.abs(ny - rectStart[1]);
      if (w > 0.02 && h > 0.01) {
        ed.ops.push({
          type: 'rect',
          page: ed.page,
          x_norm: x,
          y_norm: y,
          w_norm: w,
          h_norm: h,
          fill_color: ed.mode === 'redact' ? '#111827' : '#fde047',
          opacity: ed.mode === 'redact' ? 1.0 : 0.45,
          stroke_only: false
        });
        document.getElementById('editUndoBtn').textContent = `Undo (${ed.ops.length})`;
      }
      rectStart = null;
      redrawEditCanvas();
    }
  };
}

function redrawEditCanvas() {
  const canvas = document.getElementById('editOverlayCanvas');
  if (!canvas) return;
  const ctx = canvas.getContext('2d');
  ctx.clearRect(0, 0, canvas.width, canvas.height);
  const ed = state.toolFlow.edit;
  for (const op of ed.ops) {
    if (op.page !== ed.page) continue;
    if (op.type === 'rect') {
      ctx.save();
      ctx.globalAlpha = op.opacity;
      ctx.fillStyle = op.fill_color;
      ctx.fillRect(op.x_norm * canvas.width, op.y_norm * canvas.height, op.w_norm * canvas.width, op.h_norm * canvas.height);
      ctx.restore();
    } else if (op.type === 'ink' && op.points.length > 1) {
      ctx.save();
      ctx.strokeStyle = op.color;
      ctx.lineWidth = op.stroke_width;
      ctx.lineCap = 'round';
      ctx.beginPath();
      op.points.forEach((pt, idx) => {
        if (idx === 0) ctx.moveTo(pt[0] * canvas.width, pt[1] * canvas.height);
        else ctx.lineTo(pt[0] * canvas.width, pt[1] * canvas.height);
      });
      ctx.stroke();
      ctx.restore();
    } else if (op.type === 'text') {
      ctx.save();
      ctx.fillStyle = op.color;
      ctx.font = `bold ${Math.round(op.font_size * 0.9)}px sans-serif`;
      ctx.fillText(op.text, op.x_norm * canvas.width, op.y_norm * canvas.height + op.font_size * 0.8);
      ctx.restore();
    }
  }
}

/* ----------------- Sign PDF Workspace & Signature Pad Modal ----------------- */
async function renderSignWorkspace() {
  const visual = document.getElementById('toolVisualArea');
  const s = state.toolFlow.sign;
  const f = state.toolFlow.pickedFiles[0];
  visual.innerHTML = `
    <div style="display:flex;flex-direction:column;align-items:center;gap:10px;margin-bottom:12px">
      <div style="display:flex;align-items:center;gap:12px;font-size:0.84rem;font-weight:700">
        <button type="button" class="mini-btn" id="signPrevPg">&larr;</button>
        <span>Halaman ${s.page} dari ${s.total}</span>
        <button type="button" class="mini-btn" id="signNextPg">&rarr;</button>
      </div>
      <div class="stage-canvas-frame" id="signStageFrame">
        <img id="signStageImg" alt="Sign preview" />
        <div class="sign-box-overlay" id="signDragBox" style="left:${s.xNorm * 100}%;top:${s.yNorm * 100}%;width:${s.wNorm * 100}%;height:${s.hNorm * 100}%">
          ${s.dataUrl ? `<img src="${s.dataUrl}" alt="TTD" />` : `<span style="font-size:11px;font-weight:800;color:var(--primary);padding:4px;text-align:center">Ketuk tombol di bawah untuk tanda tangan</span>`}
          <div class="sign-resize-dot" id="signResizeDot"></div>
        </div>
      </div>
    </div>
  `;
  document.getElementById('signPrevPg').addEventListener('click', () => { if (s.page > 1) { s.page--; renderSignWorkspace(); } });
  document.getElementById('signNextPg').addEventListener('click', () => { if (s.page < s.total) { s.page++; renderSignWorkspace(); } });

  const blob = await fetchPdfPreviewBlob(f.file, s.page, 640);
  const img = document.getElementById('signStageImg');
  if (img && blob) {
    img.style.display = '';
    img.src = await blobToDataUrl(blob);
  } else {
    if (img) img.style.display = 'none';
    showToolError('Pratinjau PDF tidak dapat dimuat. Jika file ini terproteksi kata sandi, gunakan Unlock PDF terlebih dahulu.');
  }

  const frame = document.getElementById('signStageFrame');
  const box = document.getElementById('signDragBox');
  const dot = document.getElementById('signResizeDot');
  let mode = null, sx = 0, sy = 0, init = null;
  box.addEventListener('pointerdown', (e) => {
    mode = e.target === dot ? 'resize' : 'drag';
    sx = e.clientX; sy = e.clientY;
    init = { ...s };
    box.setPointerCapture(e.pointerId);
  });
  box.addEventListener('pointermove', (e) => {
    if (!mode) return;
    const r = frame.getBoundingClientRect();
    const dx = (e.clientX - sx) / r.width, dy = (e.clientY - sy) / r.height;
    if (mode === 'drag') {
      s.xNorm = Math.max(0, Math.min(1 - s.wNorm, init.xNorm + dx));
      s.yNorm = Math.max(0, Math.min(1 - s.hNorm, init.yNorm + dy));
      box.style.left = `${s.xNorm * 100}%`; box.style.top = `${s.yNorm * 100}%`;
    } else {
      s.wNorm = Math.max(0.08, Math.min(1 - s.xNorm, init.wNorm + dx));
      s.hNorm = Math.max(0.04, Math.min(1 - s.yNorm, init.hNorm + dy));
      box.style.width = `${s.wNorm * 100}%`; box.style.height = `${s.hNorm * 100}%`;
    }
  });
  box.addEventListener('pointerup', () => { mode = null; });
}

const signPadModal = document.getElementById('signPadModal');
let sigPenColor = '#111827';
let sigHasStroke = false;

function openSignaturePadModal() {
  signPadModal.classList.remove('hidden');
  const canvas = document.getElementById('sigPadCanvas');
  const ctx = canvas.getContext('2d');
  ctx.clearRect(0, 0, canvas.width, canvas.height);
  sigHasStroke = false;
}

document.getElementById('closeSignPadBtn').addEventListener('click', () => signPadModal.classList.add('hidden'));
document.getElementById('signPadBackdrop').addEventListener('click', () => signPadModal.classList.add('hidden'));

(() => {
  const canvas = document.getElementById('sigPadCanvas');
  const ctx = canvas.getContext('2d');
  ctx.lineCap = 'round'; ctx.lineJoin = 'round'; ctx.lineWidth = 4;
  let drawing = false;
  const pt = (e) => {
    const r = canvas.getBoundingClientRect();
    return { x: ((e.clientX - r.left) / r.width) * canvas.width, y: ((e.clientY - r.top) / r.height) * canvas.height };
  };
  canvas.addEventListener('pointerdown', (e) => {
    drawing = true;
    ctx.strokeStyle = sigPenColor;
    const p = pt(e); ctx.beginPath(); ctx.moveTo(p.x, p.y);
    canvas.setPointerCapture(e.pointerId);
  });
  canvas.addEventListener('pointermove', (e) => {
    if (!drawing) return;
    const p = pt(e); ctx.lineTo(p.x, p.y); ctx.stroke();
    sigHasStroke = true;
  });
  canvas.addEventListener('pointerup', () => { drawing = false; });

  document.querySelectorAll('.ink-dot').forEach((d) => d.addEventListener('click', () => {
    document.querySelectorAll('.ink-dot').forEach((x) => x.classList.remove('active'));
    d.classList.add('active');
    sigPenColor = d.dataset.color;
  }));
  document.getElementById('clearSigPadBtn').addEventListener('click', () => {
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    sigHasStroke = false;
  });
  document.getElementById('sigImgUpload').addEventListener('change', async (e) => {
    const f = e.target.files?.[0];
    if (!f) return;
    state.toolFlow.sign.dataUrl = await blobToDataUrl(f);
    signPadModal.classList.add('hidden');
    renderSignWorkspace();
  });
  document.getElementById('confirmSigPadBtn').addEventListener('click', () => {
    if (!sigHasStroke) return;
    const url = canvas.toDataURL('image/png');
    state.toolFlow.sign.dataUrl = url;
    if (document.getElementById('sigArchiveCheck').checked) {
      localStorage.setItem('pdfin_saved_sig', url);
    }
    signPadModal.classList.add('hidden');
    renderSignWorkspace();
  });
})();

/* ----------------- Execute Tool ----------------- */
document.getElementById('toolRunBtn').addEventListener('click', executeToolFlow);

async function executeToolFlow() {
  const tool = state.toolFlow.tool;
  if (!tool) return;
  showToolError('');

  const fd = new FormData();
  try {
    if (['merge', 'jpg-to-pdf', 'img-compress', 'img-resize', 'img-to-jpg', 'img-from-jpg'].includes(tool.id)) {
      if (tool.id === 'merge' && state.toolFlow.pickedFiles.length < 2) {
        return showToolError('Pilih minimal 2 file PDF untuk digabungkan.');
      }
      state.toolFlow.pickedFiles.forEach((p) => fd.append('files', p.file));
    } else if (tool.kind !== 'none') {
      if (state.toolFlow.pickedFiles.length === 0) return showToolError('Silakan pilih file terlebih dahulu.');
      fd.append('file', state.toolFlow.pickedFiles[0].file);
    }

    if (tool.id === 'split') {
      const m = document.querySelector('input[name="splitMode"]:checked')?.value || 'ranges';
      fd.append('mode', m);
      fd.append('ranges', document.getElementById('optSplitRanges')?.value || '1');
      fd.append('every_n', document.getElementById('optSplitEveryN')?.value || '1');
      fd.append('merge_ranges', String(document.getElementById('optSplitMerge')?.checked ?? true));
    } else if (tool.id === 'organize') {
      fd.append('pages_json', JSON.stringify(state.toolFlow.organizePages.map((p) => ({ page: p.page, rotation: p.rotation }))));
    } else if (tool.id === 'compress') {
      fd.append('level', document.querySelector('input[name="compLevel"]:checked')?.value || 'recommended');
    } else if (tool.id === 'rotate') {
      fd.append('angle', String(state.toolFlow.rotateAngle));
      fd.append('pages', document.getElementById('optRotatePages')?.value || 'all');
    } else if (tool.id === 'pdf-to-jpg') {
      fd.append('mode', document.querySelector('input[name="p2jMode"]:checked')?.value || 'pages');
      fd.append('dpi', document.querySelector('input[name="p2jDpi"]:checked')?.value || '150');
      fd.append('format', document.getElementById('optP2jFmt')?.value || 'jpg');
    } else if (tool.id === 'jpg-to-pdf') {
      fd.append('orientation', document.getElementById('optI2pOrient')?.value || 'auto');
      fd.append('page_size', document.getElementById('optI2pSize')?.value || 'a4');
      fd.append('margin', document.getElementById('optI2pMargin')?.checked ? 'small' : 'none');
      fd.append('merge_to_pdf', String(document.getElementById('optI2pMerge')?.checked ?? true));
    } else if (tool.id === 'page-numbers') {
      fd.append('position', document.getElementById('pnPosition').value);
      fd.append('format', document.getElementById('pnFormat').value);
      fd.append('font_style', document.getElementById('pnFontStyle').value);
      fd.append('font_size', document.getElementById('pnSize').value);
      fd.append('color', document.getElementById('pnColor').value);
      fd.append('start_number', document.getElementById('pnStart').value);
      fd.append('skip_first', String(document.getElementById('pnSkipFirst').checked));
    } else if (tool.id === 'watermark') {
      const k = document.getElementById('wmKind').value;
      fd.append('kind', k);
      fd.append('text', document.getElementById('wmText').value);
      fd.append('font_style', document.getElementById('wmFontStyle').value);
      fd.append('font_size', document.getElementById('wmFontSize').value);
      fd.append('color', document.getElementById('wmColor').value);
      fd.append('position', document.getElementById('wmPosition').value);
      fd.append('layer', document.getElementById('wmLayer').value);
      fd.append('opacity', document.getElementById('wmOpacity').value);
      fd.append('rotation', document.getElementById('wmRotation').value);
      if (k === 'image') {
        const wf = document.getElementById('wmImgInput').files?.[0];
        if (!wf) return showToolError('Pilih gambar watermark terlebih dahulu.');
        fd.append('watermark_image', wf);
      }
    } else if (tool.id === 'protect') {
      const p1 = document.getElementById('optProtectPw1').value;
      const p2 = document.getElementById('optProtectPw2').value;
      if (!p1) return showToolError('Password wajib diisi.');
      if (p1 !== p2) return showToolError('Konfirmasi password tidak cocok.');
      fd.append('user_password', p1);
    } else if (tool.id === 'unlock') {
      const pw = document.getElementById('optUnlockPw').value;
      if (!pw) return showToolError('Masukkan password PDF saat ini.');
      fd.append('password', pw);
    } else if (tool.id === 'ocr') {
      fd.append('languages', Array.from(state.toolFlow.ocrLangs).join(',') || 'English');
      fd.append('enhance_scan', String(document.getElementById('optOcrEnhance')?.checked ?? true));
    } else if (tool.id === 'pdfa') {
      fd.append('level', document.getElementById('optPdfaLevel').value);
      fd.append('allow_downgrade', String(document.getElementById('optPdfaDown').checked));
    } else if (tool.id === 'crop') {
      const c = state.toolFlow.crop;
      fd.append('left', String(c.left));
      fd.append('top', String(c.top));
      fd.append('right', String(c.right));
      fd.append('bottom', String(c.bottom));
      fd.append('page', String(c.page));
      fd.append('apply_all', String(c.applyAll));
    } else if (tool.id === 'edit-pdf') {
      if (state.toolFlow.edit.ops.length === 0) return showToolError('Tambahkan minimal 1 teks, sorotan, sensor, atau coretan pada halaman.');
      fd.append('edits_json', JSON.stringify(state.toolFlow.edit.ops));
    } else if (tool.id === 'sign') {
      const s = state.toolFlow.sign;
      if (!s.dataUrl) return showToolError('Silakan gambar atau unggah tanda tangan terlebih dahulu.');
      fd.append('signature_data', s.dataUrl);
      fd.append('page', String(s.page));
      fd.append('x_norm', String(s.xNorm));
      fd.append('y_norm', String(s.yNorm));
      fd.append('w_norm', String(s.wNorm));
      fd.append('h_norm', String(s.hNorm));
    } else if (tool.id === 'create-pdf' || tool.id === 'html-to-pdf') {
      const m = document.getElementById('optCreateMode').value;
      fd.append('mode', m);
      fd.append('page_size', document.getElementById('optCreateSize').value);
      if (m === 'template') {
        fd.append('template', document.getElementById('optTplType').value);
        fd.append('page_count', document.getElementById('optTplCount').value);
      } else {
        fd.append('format', document.getElementById('optDocFmt').value);
        fd.append('content', document.getElementById('optDocContent').value);
      }
    } else if (tool.id === 'excel-to-pdf') {
      fd.append('orientation', document.getElementById('optExcelOrient')?.value || 'landscape');
    } else if (tool.id === 'img-compress') {
      fd.append('level', document.querySelector('input[name="imgCompLvl"]:checked')?.value || 'recommended');
    } else if (tool.id === 'img-resize') {
      fd.append('mode', document.getElementById('optResizeMode').value);
      fd.append('percent', document.getElementById('optResizePct')?.value || '50');
      fd.append('width', document.getElementById('optResizeW')?.value || '1080');
      fd.append('height', document.getElementById('optResizeH')?.value || '0');
    } else if (tool.id === 'img-to-jpg') {
      fd.append('quality', document.getElementById('optJpgQ')?.value || '90');
    } else if (tool.id === 'img-from-jpg') {
      fd.append('format', document.getElementById('optFromJpgFmt')?.value || 'png');
    }

    setToolStage('progress');
    let pct = 14;
    const circle = document.getElementById('progressRingCircle');
    const pctEl = document.getElementById('progressPctText');
    const setPct = (v) => {
      pct = v;
      pctEl.textContent = `${Math.round(v)}%`;
      circle.style.strokeDashoffset = String(326.7 * (1 - v / 100));
    };
    setPct(16);
    const timer = setInterval(() => { if (pct < 88) setPct(pct + 8); }, 160);

    const t0 = performance.now();
    const res = await fetch(tool.endpoint, { method: 'POST', body: fd });
    clearInterval(timer);

    if (!res.ok) {
      let msg = `Gagal memproses (${res.status})`;
      try { const j = await res.json(); if (j.error) msg = j.error; } catch {}
      setToolStage('options');
      return showToolError(msg);
    }

    setPct(100);
    const blob = await res.blob();
    const elapsedMs = Math.round(performance.now() - t0);
    const cd = res.headers.get('Content-Disposition') || '';
    const match = cd.match(/filename="?([^"]+)"?/i);
    let outName = match ? match[1] : `pdfin-${tool.id}.pdf`;
    if (tool.id === 'merge') {
      const custom = document.getElementById('optMergeOutName')?.value?.trim();
      if (custom) outName = custom.endsWith('.pdf') ? custom : `${custom}.pdf`;
    }

    const origSize = Number(res.headers.get('X-Original-Size') || 0);
    const compSize = Number(res.headers.get('X-Compressed-Size') || 0);

    let savedItem = null;
    if (localStorage.getItem('pdfin_autosave') !== 'false') {
      savedItem = await saveToVault(blob, outName, 'processed', tool.name.split(' ')[0]);
    }

    showToolFinished({ blob, filename: outName, tool, elapsedMs, origSize, compSize, savedItem });
  } catch (err) {
    setToolStage('options');
    showToolError(`Kesalahan: ${err.message}`);
  }
}

function showToolFinished({ blob, filename, tool, elapsedMs, origSize, compSize, savedItem }) {
  setToolStage('result');
  state.toolFlow.lastOutput = { blob, filename, vaultItem: savedItem };
  document.getElementById('finishedMeta').textContent = `${filename} • ${formatBytes(blob.size)} • ${elapsedMs} ms`;

  const statsEl = document.getElementById('finishedStatsRow');
  if (origSize > 0 && compSize > 0) {
    const saved = Math.max(0, Math.round(((origSize - compSize) / origSize) * 100));
    statsEl.innerHTML = `
      <div class="stat-chip">Awal<strong>${formatBytes(origSize)}</strong></div>
      <div class="stat-chip">Baru<strong>${formatBytes(compSize)}</strong></div>
      <div class="stat-chip">Hemat<strong>${saved}%</strong></div>
    `;
    statsEl.classList.remove('hidden');
  } else {
    statsEl.classList.add('hidden');
  }

  const dlBtn = document.getElementById('downloadOutBtn');
  dlBtn.href = URL.createObjectURL(blob);
  dlBtn.download = filename;
  dlBtn.onclick = (e) => {
    if (downloadOrBridgeBlob(blob, filename)) e.preventDefault();
  };

  document.getElementById('shareOutBtn').onclick = () => shareOrDownloadBlob(blob, filename);
  document.getElementById('goToFileBtn').onclick = () => {
    closeToolFlow();
    if (filename.toLowerCase().endsWith('.pdf')) {
      openPdfViewer(savedItem || { id: uid(), name: filename, blob, mime: 'application/pdf', size: blob.size, createdAt: Date.now() });
    } else {
      switchTab('files');
      openFolder('processed');
    }
  };

  const chainRow = document.getElementById('chainToolsRow');
  const chainChips = document.getElementById('chainChips');
  if (filename.toLowerCase().endsWith('.pdf')) {
    const ids = ['compress', 'edit-pdf', 'sign', 'watermark', 'protect', 'split', 'pdf-to-jpg'].filter((x) => x !== tool.id);
    chainChips.innerHTML = ids.map((id) => {
      const t = TOOLS.find((x) => x.id === id);
      return `<button type="button" class="filter-chip" data-chain="${id}">${escapeHtml(t.name)}</button>`;
    }).join('');
    chainRow.classList.remove('hidden');
    chainChips.querySelectorAll('[data-chain]').forEach((b) => b.addEventListener('click', () => {
      const next = TOOLS.find((t) => t.id === b.dataset.chain);
      if (!next) return;
      openToolFlow(next, [new File([blob], filename, { type: 'application/pdf' })], { skipSave: true });
    }));
  } else {
    chainRow.classList.add('hidden');
  }
}

function downloadOrBridgeBlob(blob, filename) {
  if (window.PdfinAndroid && typeof window.PdfinAndroid.saveFile === 'function') {
    blobToDataUrl(blob).then((url) => {
      const b64 = url.includes(',') ? url.split(',')[1] : url;
      window.PdfinAndroid.saveFile(filename, blob.type || 'application/octet-stream', b64);
    });
    return true;
  }
  const a = document.createElement('a');
  a.href = URL.createObjectURL(blob);
  a.download = filename;
  a.click();
  return false;
}

function shareOrDownloadBlob(blob, filename) {
  if (window.PdfinAndroid && typeof window.PdfinAndroid.shareFile === 'function') {
    blobToDataUrl(blob).then((url) => {
      const b64 = url.includes(',') ? url.split(',')[1] : url;
      window.PdfinAndroid.shareFile(filename, blob.type || 'application/octet-stream', b64);
    });
    return;
  }
  if (navigator.share && navigator.canShare) {
    const f = new File([blob], filename, { type: blob.type || 'application/pdf' });
    if (navigator.canShare({ files: [f] })) {
      navigator.share({ files: [f], title: filename }).catch(() => {});
      return;
    }
  }
  downloadOrBridgeBlob(blob, filename);
}

/* ----------------- Built-in PDF Viewer ----------------- */
const pdfViewerOverlay = document.getElementById('pdfViewerOverlay');

function setViewerStatusError(msg) {
  const area = document.getElementById('viewerCanvasArea');
  let el = document.getElementById('viewerErrorBanner');
  if (!msg) { if (el) el.remove(); return; }
  if (!el) {
    el = document.createElement('div');
    el.id = 'viewerErrorBanner';
    el.style.cssText = 'max-width:340px;margin:24px auto;padding:14px 16px;border-radius:12px;background:#fef2f2;color:#b91c1c;border:1px solid #fecaca;font-size:0.88rem;font-weight:600;text-align:center;';
    area.appendChild(el);
  }
  el.textContent = msg;
}

async function openPdfViewer(item) {
  state.viewer.open = true;
  state.viewer.item = item;
  state.viewer.page = 1;
  state.viewer.zoom = 1;
  document.getElementById('viewerTitle').textContent = item.name;
  document.getElementById('viewerSearchBar').classList.add('hidden');
  document.getElementById('viewerSearchStatus').textContent = '';
  document.getElementById('viewerThumbStrip').innerHTML = '';
  setViewerStatusError('');
  const vImg = document.getElementById('viewerPageImg');
  if (vImg) { vImg.removeAttribute('src'); vImg.style.display = 'none'; }
  pdfViewerOverlay.classList.remove('hidden');

  const f = new File([item.blob], item.name, { type: 'application/pdf' });
  const info = await inspectPdf(f);
  if (!info) {
    state.viewer.total = 1;
    document.getElementById('viewerPagePill').textContent = 'Terkunci / Tidak terbaca';
    setViewerStatusError('Pratinjau PDF tidak tersedia. Jika file terproteksi kata sandi, buka kunci terlebih dahulu dengan alat Unlock PDF.');
    return;
  }
  state.viewer.total = info.page_count || 1;
  await renderViewerPage();
  renderViewerThumbStrip();
}

function closePdfViewer() {
  state.viewer.open = false;
  pdfViewerOverlay.classList.add('hidden');
}

document.getElementById('viewerCloseBtn').addEventListener('click', closePdfViewer);

async function renderViewerPage() {
  const v = state.viewer;
  document.getElementById('viewerPagePill').textContent = `${v.page} dari ${v.total}`;
  document.getElementById('viewerZoomLbl').textContent = `${Math.round(v.zoom * 100)}%`;
  const f = new File([v.item.blob], v.item.name, { type: 'application/pdf' });
  const pb = await fetchPdfPreviewBlob(f, v.page, Math.round(760 * v.zoom));
  const img = document.getElementById('viewerPageImg');
  if (pb && img) {
    setViewerStatusError('');
    img.style.display = '';
    img.src = await blobToDataUrl(pb);
    img.style.width = `${Math.round(v.zoom * 100)}%`;
  } else {
    if (img) { img.removeAttribute('src'); img.style.display = 'none'; }
    setViewerStatusError('Pratinjau halaman gagal dimuat. Jika PDF terproteksi kata sandi, buka kunci dengan Unlock PDF.');
  }
  document.querySelectorAll('.v-thumb-btn').forEach((b, i) => b.classList.toggle('active', i + 1 === v.page));
}

async function renderViewerThumbStrip() {
  const v = state.viewer;
  const strip = document.getElementById('viewerThumbStrip');
  const max = Math.min(v.total, 20);
  strip.innerHTML = Array.from({ length: max }, (_, i) => `
    <button type="button" class="v-thumb-btn ${i + 1 === v.page ? 'active' : ''}" data-vpg="${i + 1}">
      <img id="vThumbImg-${i + 1}" alt="${i + 1}" />
    </button>
  `).join('');
  strip.querySelectorAll('[data-vpg]').forEach((b) => b.addEventListener('click', () => {
    v.page = Number(b.dataset.vpg);
    renderViewerPage();
  }));
  const f = new File([v.item.blob], v.item.name, { type: 'application/pdf' });
  for (let p = 1; p <= max; p++) {
    fetchPdfPreviewBlob(f, p, 90).then(async (b) => {
      const el = document.getElementById(`vThumbImg-${p}`);
      if (el && b) el.src = await blobToDataUrl(b);
    });
  }
}

document.getElementById('viewerZoomIn').addEventListener('click', () => {
  state.viewer.zoom = Math.min(2.0, state.viewer.zoom + 0.25);
  renderViewerPage();
});
document.getElementById('viewerZoomOut').addEventListener('click', () => {
  state.viewer.zoom = Math.max(0.5, state.viewer.zoom - 0.25);
  renderViewerPage();
});
document.getElementById('viewerReaderModeBtn').addEventListener('click', () => {
  state.viewer.night = !state.viewer.night;
  document.getElementById('viewerCanvasArea').classList.toggle('reader-night', state.viewer.night);
});
document.getElementById('viewerEditBtn').addEventListener('click', () => {
  const item = state.viewer.item;
  closePdfViewer();
  openToolFlow(TOOLS.find((t) => t.id === 'edit-pdf'), [new File([item.blob], item.name, { type: 'application/pdf' })], { skipSave: true });
});
document.getElementById('viewerMoreBtn').addEventListener('click', () => {
  if (state.viewer.item) openFileActionSheet(state.viewer.item.id);
});
document.getElementById('viewerSearchBtn').addEventListener('click', () => {
  document.getElementById('viewerSearchBar').classList.toggle('hidden');
  document.getElementById('viewerSearchInput').focus();
});
document.getElementById('viewerSearchGoBtn').addEventListener('click', async () => {
  const q = document.getElementById('viewerSearchInput').value.trim();
  if (!q || !state.viewer.item) return;
  const fd = new FormData();
  fd.append('file', new File([state.viewer.item.blob], state.viewer.item.name, { type: 'application/pdf' }));
  fd.append('query', q);
  const res = await fetch('/api/pdf/search-text', { method: 'POST', body: fd });
  if (res.ok) {
    const data = await res.json();
    const matches = data.matches || [];
    if (matches.length === 0) {
      document.getElementById('viewerSearchStatus').textContent = 'Tidak ditemukan';
    } else {
      document.getElementById('viewerSearchStatus').textContent = `${matches.length} hal cocok (hal ${matches[0].page})`;
      state.viewer.page = matches[0].page;
      renderViewerPage();
    }
  }
});

/* ----------------- Global Search Modal ----------------- */
const searchModal = document.getElementById('searchModal');
const modalSearchInput = document.getElementById('modalSearchInput');

function openSearchModal() {
  searchModal.classList.remove('hidden');
  modalSearchInput.value = '';
  renderGlobalSearch('');
  setTimeout(() => { modalSearchInput.click(); modalSearchInput.focus(); }, 60);
}
function closeSearchModal() { searchModal.classList.add('hidden'); }

function renderGlobalSearch(q) {
  const term = q.trim().toLowerCase();
  const matchedTools = TOOLS.filter((t) => !term || t.name.toLowerCase().includes(term) || t.desc.toLowerCase().includes(term));
  const matchedFiles = state.vaultItems.filter((f) => f.folder !== 'bin' && (!term || f.name.toLowerCase().includes(term)));
  const body = document.getElementById('modalSearchResults');

  body.innerHTML = `
    <div class="opt-list-section">Alat Pdfin (${matchedTools.length})</div>
    ${matchedTools.slice(0, 12).map((t) => `
      <button type="button" class="tool-list-row" data-stid="${t.id}">
        <div class="tool-sq-icon" style="background:${t.color};width:34px;height:34px">${t.icon}</div>
        <span class="tool-list-row-name">${escapeHtml(t.name)}</span>
        <span class="row-chev">&rsaquo;</span>
      </button>
    `).join('')}
    ${matchedFiles.length > 0 ? `<div class="opt-list-section" style="margin-top:16px">File Tersimpan (${matchedFiles.length})</div>` : ''}
    ${matchedFiles.slice(0, 8).map((f) => `
      <button type="button" class="tool-list-row" data-sfid="${f.id}">
        <span class="file-tag-pill">${escapeHtml((f.name.split('.').pop() || 'FILE').toUpperCase())}</span>
        <span class="tool-list-row-name">${escapeHtml(f.name)}</span>
        <span class="row-chev">&rsaquo;</span>
      </button>
    `).join('')}
  `;

  body.querySelectorAll('[data-stid]').forEach((b) => b.addEventListener('click', () => {
    closeSearchModal();
    openToolFlow(TOOLS.find((t) => t.id === b.dataset.stid));
  }));
  body.querySelectorAll('[data-sfid]').forEach((b) => b.addEventListener('click', () => {
    closeSearchModal();
    openVaultItem(b.dataset.sfid);
  }));
}

document.getElementById('openSearchBtn').addEventListener('click', openSearchModal);
document.getElementById('closeSearchModalBtn').addEventListener('click', closeSearchModal);
document.getElementById('searchModalBackdrop').addEventListener('click', closeSearchModal);
modalSearchInput.addEventListener('input', (e) => renderGlobalSearch(e.target.value));

/* ----------------- Android Hardware Back Hook ----------------- */
window.__pdfinHandleBack = () => {
  if (!signPadModal.classList.contains('hidden')) { signPadModal.classList.add('hidden'); return true; }
  if (!fileActionSheet.classList.contains('hidden')) { closeFileActionSheet(); return true; }
  if (!searchModal.classList.contains('hidden')) { closeSearchModal(); return true; }
  if (!navDrawer.classList.contains('hidden')) { closeDrawer(); return true; }
  if (state.viewer.open) { closePdfViewer(); return true; }
  if (state.toolFlow.active) {
    if (state.toolFlow.stage === 'options' && state.toolFlow.tool?.kind !== 'none') {
      setToolStage('picker'); renderPickerVaultList();
    } else {
      closeToolFlow();
    }
    return true;
  }
  if (state.activeTab === 'files' && state.currentFolder) {
    state.currentFolder = null; renderFilesTab(); return true;
  }
  return false;
};

/* ----------------- Boot ----------------- */
(async () => {
  renderToolsTab();
  switchTab('tools');
  await PdfinVault.open();
  await seedWelcomeGuideIfNeeded();
  await refreshVault();
})();
