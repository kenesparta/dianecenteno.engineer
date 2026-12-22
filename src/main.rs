//! Native entry point: `export` writes `dist/`, `preview` serves it, and with
//! no argument it is the development server `cargo leptos watch` runs.

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    use dianecenteno::{export, server};

    let options = leptos::prelude::get_configuration(Some("Cargo.toml"))?.leptos_options;
    match std::env::args().nth(1).as_deref() {
        None => server::develop(options).await,
        Some("export") => export::run(&options),
        Some("preview") => server::preview(options.site_addr).await,
        Some(other) => anyhow::bail!("unknown command `{other}`: expected `export` or `preview`"),
    }
}

/// The binary only exists with the `ssr` feature (cargo-leptos builds it); this
/// lets `cargo check` pass with the default features.
#[cfg(not(feature = "ssr"))]
fn main() {}
