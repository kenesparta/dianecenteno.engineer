//! dianecenteno.engineer: a static Leptos site.
//!
//! One crate, built twice:
//! - As a **wasm library** (feature `hydrate`) it is only the UI (`app`), and
//!   takes over the prerendered page in the browser.
//! - As a **native binary** (feature `ssr`) it renders that page to static
//!   files (`export`) and serves the site locally (`server`). No server runs in
//!   production.

pub mod app;
pub mod content;

#[cfg(feature = "ssr")]
pub mod bundle;
#[cfg(feature = "ssr")]
pub mod document;
#[cfg(feature = "ssr")]
pub mod export;
#[cfg(feature = "ssr")]
pub mod seo;
#[cfg(feature = "ssr")]
pub mod server;

/// wasm entry point: hydrate the HTML already on the page.
#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(app::App);
}
