pub mod error;
pub mod pdf;
pub mod routes;
#[cfg(test)]
mod tests;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::{HeaderValue, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use std::ffi::c_void;
use std::sync::OnceLock;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};

static INDEX_HTML: &str = include_str!("../static/index.html");
static STYLES_CSS: &str = include_str!("../static/styles.css");
static APP_JS: &str = include_str!("../static/app.js");
static ICON_PNG: &[u8] = include_bytes!("../static/icon.png");

async fn embedded_index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn embedded_css() -> Response {
    let mut resp = STYLES_CSS.into_response();
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/css; charset=utf-8"),
    );
    resp
}

async fn embedded_js() -> Response {
    let mut resp = APP_JS.into_response();
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/javascript; charset=utf-8"),
    );
    resp
}

async fn embedded_icon() -> Response {
    let mut resp = ICON_PNG.into_response();
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("image/png"),
    );
    resp
}

pub fn build_app(use_embedded_static: bool) -> Router {
    let router = Router::new()
        .route("/api/health", get(routes::health))
        .route("/api/inspect", post(routes::api_inspect))
        .route("/api/preview", post(routes::api_preview))
        .route("/api/pdf/merge", post(routes::api_merge))
        .route("/api/pdf/split", post(routes::api_split))
        .route("/api/pdf/compress", post(routes::api_compress))
        .route("/api/pdf/organize", post(routes::api_organize))
        .route("/api/pdf/rotate", post(routes::api_rotate))
        .route("/api/pdf/repair", post(routes::api_repair))
        .route("/api/pdf/watermark", post(routes::api_watermark))
        .route("/api/pdf/page-numbers", post(routes::api_page_numbers))
        .route("/api/pdf/sign", post(routes::api_sign))
        .route("/api/pdf/protect", post(routes::api_protect))
        .route("/api/pdf/unlock", post(routes::api_unlock))
        .route("/api/convert/jpg-to-pdf", post(routes::api_jpg_to_pdf))
        .route("/api/convert/pdf-to-jpg", post(routes::api_pdf_to_jpg))
        .route("/api/convert/pdf-to-word", post(routes::api_pdf_to_word))
        .route("/api/convert/word-to-pdf", post(routes::api_word_to_pdf))
        .route("/api/convert/pdf-to-excel", post(routes::api_pdf_to_excel))
        .route("/api/convert/excel-to-pdf", post(routes::api_excel_to_pdf))
        .route("/api/convert/pdf-to-pptx", post(routes::api_pdf_to_pptx))
        .route("/api/convert/pptx-to-pdf", post(routes::api_pptx_to_pdf))
        .route("/api/convert/html-to-pdf", post(routes::api_html_to_pdf))
        .route("/api/convert/pdf-to-text", post(routes::api_pdf_to_text))
        .route("/api/pdf/crop", post(routes::api_crop))
        .route("/api/pdf/edit", post(routes::api_edit_pdf))
        .route("/api/pdf/pdfa", post(routes::api_pdfa))
        .route("/api/pdf/ocr", post(routes::api_ocr))
        .route("/api/pdf/create", post(routes::api_create_pdf))
        .route("/api/pdf/search-text", post(routes::api_search_text))
        .route("/api/image/compress", post(routes::api_img_compress))
        .route("/api/image/resize", post(routes::api_img_resize))
        .route("/api/image/convert-to-jpg", post(routes::api_img_to_jpg))
        .route("/api/image/convert-from-jpg", post(routes::api_img_from_jpg));

    let router = if use_embedded_static {
        router
            .route("/", get(embedded_index))
            .route("/index.html", get(embedded_index))
            .route("/styles.css", get(embedded_css))
            .route("/app.js", get(embedded_js))
            .route("/icon.png", get(embedded_icon))
            .fallback(get(embedded_index))
    } else {
        let static_service = ServeDir::new("static").fallback(ServeFile::new("static/index.html"));
        router.fallback_service(static_service)
    };

    router
        .layer(DefaultBodyLimit::max(150 * 1024 * 1024))
        .layer(CorsLayer::permissive())
}

static ANDROID_PORT: OnceLock<u16> = OnceLock::new();

#[unsafe(no_mangle)]
pub extern "C" fn Java_com_pdfin_app_MainActivity_startServer(
    _env: *mut c_void,
    _thiz: *mut c_void,
) -> i32 {
    let port = *ANDROID_PORT.get_or_init(|| {
        let std_listener = std::net::TcpListener::bind("127.0.0.1:0")
            .expect("Failed to bind local Android TCP listener");
        std_listener
            .set_nonblocking(true)
            .expect("Failed to set nonblocking");
        let port = std_listener.local_addr().unwrap().port();

        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("Failed to build Tokio runtime");
            rt.block_on(async move {
                let listener = tokio::net::TcpListener::from_std(std_listener)
                    .expect("Failed to convert TcpListener");
                let _ = axum::serve(listener, build_app(true)).await;
            });
        });

        port
    });
    port as i32
}
