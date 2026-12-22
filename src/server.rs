//! Local servers. Production has none: CloudFront serves `dist/` from S3.

use std::net::SocketAddr;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use axum::Router;
use axum::http::{HeaderName, HeaderValue, StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{any, get};
use leptos::prelude::LeptosOptions;
use tokio::process::Command;
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::bundle;
use crate::document::{self, Assets};
use crate::export::DIST;

/// The policy CloudFront must send for the wasm to run; `preview` enforces it.
///
/// `script-src` runs the wasm and its glue, and `connect-src` lets the glue
/// fetch it. Without them the page still reads whole, but never hydrates.
/// CloudFront's also has `upgrade-insecure-requests`, left out here because
/// Safari would upgrade this plain HTTP server's assets too.
pub const CONTENT_SECURITY_POLICY: &str = "default-src 'none'; \
     script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; style-src 'self'; \
     img-src 'self'; font-src 'self'; object-src 'self'; base-uri 'none'; form-action 'none'; \
     frame-ancestors 'self'";

/// Serves what cargo-leptos last built, with live reload. cargo-leptos restarts
/// it when the code or the data change.
pub async fn develop(options: LeptosOptions) -> Result<()> {
    let LeptosOptions {
        output_name: name,
        site_root,
        site_pkg_dir: pkg,
        site_addr,
        ..
    } = options.clone();
    let assets = || Assets {
        css: format!("/{pkg}/{name}.css"),
        js: format!("/{pkg}/{name}.js"),
    };
    let index = document::index(&assets(), Some(options));
    let not_found = document::not_found(&assets());
    let js = Path::new(&*site_root)
        .join(&*pkg)
        .join(format!("{name}.js"));
    let wasm = format!("{name}.wasm");

    let app = Router::new()
        .route("/", get(async || Html(index)))
        .route(&assets().js, get(async move || glue(&js, &wasm)))
        .route("/cv/cv.pdf", get(cv))
        .fallback_service(ServeDir::new(&*site_root).fallback(not_found_page(not_found)))
        // File names do not change between builds here, so a cached wasm could
        // hydrate newer HTML.
        .layer(with_header(header::CACHE_CONTROL, "no-cache"));
    serve(app, site_addr).await
}

/// Serves `dist/` as CloudFront does: same policy, same 404.
pub async fn preview(addr: SocketAddr) -> Result<()> {
    let not_found = std::fs::read_to_string(Path::new(DIST).join("404.html"))
        .context("no dist/404.html: run `make build` first")?;
    let app = Router::new()
        .fallback_service(ServeDir::new(DIST).fallback(not_found_page(not_found)))
        .layer(with_header(
            header::CONTENT_SECURITY_POLICY,
            CONTENT_SECURITY_POLICY,
        ));
    serve(app, addr).await
}

async fn serve(app: Router, addr: SocketAddr) -> Result<()> {
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .with_context(|| format!("cannot listen on {addr}"))?;
    println!("listening on http://{addr}");
    Ok(axum::serve(listener, app).await?)
}

fn with_header(name: HeaderName, value: &'static str) -> SetResponseHeaderLayer<HeaderValue> {
    SetResponseHeaderLayer::overriding(name, HeaderValue::from_static(value))
}

fn not_found_page(html: String) -> axum::routing::MethodRouter {
    any(async || (StatusCode::NOT_FOUND, Html(html)))
}

/// The glue as the export writes it, so development starts the wasm the same way.
fn glue(js: &Path, wasm: &str) -> Result<Response, ServerError> {
    let js = std::fs::read_to_string(js)?;
    let headers = [(header::CONTENT_TYPE, "text/javascript")];
    Ok((headers, bundle::self_starting(&js, wasm)).into_response())
}

/// The CV, compiled by Typst on each request.
async fn cv() -> Result<Response, ServerError> {
    let typst = Command::new("typst")
        .args(["compile", "--root", ".", "--font-path", "fonts"])
        .args([
            "--ignore-system-fonts",
            "--format",
            "pdf",
            "cv/main.typ",
            "-",
        ])
        .output()
        .await
        .context("cannot run typst")?;
    ensure_success(&typst)?;
    let headers = [(header::CONTENT_TYPE, "application/pdf")];
    Ok((headers, typst.stdout).into_response())
}

fn ensure_success(output: &std::process::Output) -> Result<()> {
    let stderr = String::from_utf8_lossy(&output.stderr);
    ensure!(output.status.success(), "typst failed:\n{stderr}");
    Ok(())
}

/// Any failure, as a 500 with its cause: only ever shown to the developer.
struct ServerError(anyhow::Error);

impl<E: Into<anyhow::Error>> From<E> for ServerError {
    fn from(error: E) -> Self {
        Self(error.into())
    }
}

impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
        (StatusCode::INTERNAL_SERVER_ERROR, format!("{:#}", self.0)).into_response()
    }
}
