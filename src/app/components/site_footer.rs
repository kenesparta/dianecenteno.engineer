use leptos::prelude::*;

use crate::content::{BUILD_YEAR, PROFILE};

#[component]
pub fn SiteFooter() -> impl IntoView {
    view! {
        <footer class="site-footer">
            <div class="container">
                {format!("© {BUILD_YEAR} — {}", PROFILE.honorific_name)}
            </div>
        </footer>
    }
}
