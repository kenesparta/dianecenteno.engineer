pub mod components;
pub mod pages;

use leptos::prelude::*;

use crate::app::pages::HomePage;

/// Everything inside `<body>` on the home page: what the wasm hydrates.
///
/// The 404 page is not part of it. It has nothing to hydrate, so it is
/// prerendered without the wasm.
#[component]
pub fn App() -> impl IntoView {
    view! { <HomePage/> }
}
