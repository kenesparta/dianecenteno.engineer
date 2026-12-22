use leptos::prelude::*;

use crate::app::components::{Icon, SiteFooter, icons};

#[component]
pub fn NotFoundPage() -> impl IntoView {
    view! {
        <main class="not-found-wrap">
            <div class="not-found-card">
                <p class="not-found-code">"404"</p>
                <h1 class="not-found-title">"Página no encontrada"</h1>
                <p class="not-found-text">"La dirección que buscas no existe o fue movida."</p>
                <a class="button-cv" href="/">
                    <Icon paths=icons::ARROW_LEFT size=16/>
                    <span>"Volver al inicio"</span>
                </a>
            </div>
        </main>
        <SiteFooter/>
    }
}
