//! dianecenteno.engineer: a static site, plain HTML and CSS.
//!
//! A native program renders the pages to static files (`export`) and serves
//! them locally (`server`). No server runs in production, and the pages carry
//! no script.

pub mod app;
pub mod content;
pub mod document;
pub mod export;
pub mod seo;
pub mod server;
