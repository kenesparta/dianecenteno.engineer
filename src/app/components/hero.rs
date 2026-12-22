use leptos::prelude::*;

use crate::app::components::{Icon, icons};
use crate::content::PROFILE;

#[component]
pub fn Hero() -> impl IntoView {
    view! {
        <header class="hero">
            <div class="container hero-grid">
                <div>
                    <p class="hero-greeting">{PROFILE.greeting}</p>
                    <h1 class="hero-profession">{PROFILE.profession}</h1>
                    <p class="hero-description">{PROFILE.summary}</p>
                    <div class="hero-actions">
                        <a
                            class="button-cv"
                            href=PROFILE.cv_path
                            target="_blank"
                            rel="noopener noreferrer"
                        >
                            <Icon paths=icons::CLOUD_DOWNLOAD size=18/>
                            <span>{PROFILE.cv_label}</span>
                        </a>
                    </div>
                </div>
                <div class="hero-portrait-wrap">
                    <img
                        src=PROFILE.portrait.src
                        width=PROFILE.portrait.width
                        height=PROFILE.portrait.height
                        alt=PROFILE.portrait_alt
                        class="hero-portrait"
                        fetchpriority="high"
                        decoding="async"
                    />
                </div>
            </div>
        </header>
    }
}
