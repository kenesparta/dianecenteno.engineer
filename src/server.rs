//! Local servers. Production has none: CloudFront serves `dist/` from S3.

use std::env;
use std::net::Ipv4Addr;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use axum::Router;
use axum::http::{HeaderName, HeaderValue, StatusCode, Uri, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{MethodRouter, any, get};
use tokio::process::Command;
use tokio::sync::Mutex;
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::export::DIST;

/// The policy for CloudFront to send. Both servers enforce it.
///
/// The pages have no script: their JSON-LD is data, which `script-src` does not
/// concern. `object-src` is for the viewers that browsers open the CV in.
/// CloudFront's also has `upgrade-insecure-requests`, left out here because
/// Safari would upgrade this plain HTTP server's assets too.
pub const CONTENT_SECURITY_POLICY: &str = "default-src 'none'; script-src 'none'; \
     style-src 'self'; img-src 'self'; font-src 'self'; object-src 'self'; base-uri 'none'; \
     form-action 'none'; frame-ancestors 'self'";

/// Serves the site while it is being edited: loading a page, the 404 page too,
/// exports it again, and loading the CV compiles it again, so a reload shows the
/// change.
pub async fn develop() -> Result<()> {
    let app = site(
        Router::new()
            .route("/", get(|| export("index.html")))
            .route("/cv/cv.pdf", get(cv)),
        any(|uri: Uri| missing(uri, export)),
    );
    serve(app.layer(with_header(header::CACHE_CONTROL, "no-cache"))).await
}

/// Serves `dist/` as CloudFront does: same policy, same 404.
pub async fn preview() -> Result<()> {
    let not_found = async || page("404.html").map(|html| (StatusCode::NOT_FOUND, html));
    serve(site(Router::new(), any(not_found))).await
}

/// `routes`, `dist/` for every other path, and `missing` for what it lacks.
fn site(routes: Router, missing: MethodRouter) -> Router {
    routes
        .fallback_service(ServeDir::new(DIST).fallback(missing))
        .layer(with_header(
            header::CONTENT_SECURITY_POLICY,
            CONTENT_SECURITY_POLICY,
        ))
}

/// Listens on port 3000, or on `PORT`.
async fn serve(app: Router) -> Result<()> {
    let port = match env::var("PORT") {
        Ok(port) => port.parse().context("PORT is not a port number")?,
        Err(_) => 3000,
    };
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, port))
        .await
        .with_context(|| format!("cannot listen on port {port}"))?;
    println!("listening on http://{}", listener.local_addr()?);
    Ok(axum::serve(listener, app).await?)
}

fn with_header(name: HeaderName, value: &'static str) -> SetResponseHeaderLayer<HeaderValue> {
    SetResponseHeaderLayer::overriding(name, HeaderValue::from_static(value))
}

/// The page `file` as the code and the data are now. Cargo compiles what
/// changed, and its errors reach the browser.
async fn export(file: &'static str) -> Result<Html<String>, ServerError> {
    // Two exports at once would clear each other's files.
    static EXPORT: Mutex<()> = Mutex::const_new(());
    let _guard = EXPORT.lock().await;
    output(Command::new("cargo").args(["run", "--quiet", "--", "export"])).await?;
    page(file)
}

/// The answer in development for what `dist/` lacks: the 404 page, exported
/// again, for a page, and an empty 404 for a file. Browsers ask for files by
/// themselves, `/favicon.ico` on every load, and an export for each would clear
/// `dist/` under the page that is loading.
async fn missing<F>(uri: Uri, export: fn(&'static str) -> F) -> Result<Response, ServerError>
where
    F: Future<Output = Result<Html<String>, ServerError>>,
{
    let extension = Path::new(uri.path()).extension();
    if extension.is_some_and(|extension| extension != "html") {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }
    Ok((StatusCode::NOT_FOUND, export("404.html").await?).into_response())
}

fn page(file: &str) -> Result<Html<String>, ServerError> {
    let html = std::fs::read_to_string(Path::new(DIST).join(file))
        .with_context(|| format!("cannot read {DIST}/{file}: run `make build` first"))?;
    Ok(Html(html))
}

/// The CV, compiled by Typst on each request.
async fn cv() -> Result<Response, ServerError> {
    let pdf = output(
        Command::new("typst")
            .args(["compile", "--root", ".", "--font-path", "fonts"])
            .args([
                "--ignore-system-fonts",
                "--format",
                "pdf",
                "cv/main.typ",
                "-",
            ]),
    )
    .await?;
    let headers = [(header::CONTENT_TYPE, "application/pdf")];
    Ok((headers, pdf).into_response())
}

/// What `command` prints. It dies with the request that ran it.
async fn output(command: &mut Command) -> Result<Vec<u8>> {
    let program = command.as_std().get_program().to_owned();
    let program = program.display();
    let output = command
        .kill_on_drop(true)
        .output()
        .await
        .with_context(|| format!("cannot run {program}"))?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    ensure!(output.status.success(), "{program} failed:\n{stderr}");
    Ok(output.stdout)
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

#[cfg(test)]
mod tests {
    use axum::body::to_bytes;

    use super::*;

    #[tokio::test]
    async fn a_missing_page_is_exported_again_and_a_missing_file_is_not() -> Result<()> {
        for (path, expected) in [
            ("/nope", "exported 404.html"),
            ("/no/existe/", "exported 404.html"),
            ("/nope.html?a=b.png", "exported 404.html"),
            ("/favicon.ico", ""),
            ("/img/none.webp", ""),
            ("/assets/dianecenteno-0.css?a=b", ""),
        ] {
            let export = |file| async move { Ok(Html(format!("exported {file}"))) };
            let response = missing(Uri::from_static(path), export)
                .await
                .map_err(|error| error.0)?;
            assert_eq!(response.status(), StatusCode::NOT_FOUND, "{path}");
            let body = to_bytes(response.into_body(), usize::MAX).await?;
            assert_eq!(body, expected, "{path}");
        }
        Ok(())
    }
}
