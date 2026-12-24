//! `export` writes `dist/`, `preview` serves it, and with no argument it is the
//! development server.

use dianecenteno::{export, server};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    match std::env::args().nth(1).as_deref() {
        None => server::develop().await,
        Some("export") => export::run(export::DIST.as_ref()),
        Some("preview") => server::preview().await,
        Some(other) => anyhow::bail!("unknown command `{other}`: expected `export` or `preview`"),
    }
}
