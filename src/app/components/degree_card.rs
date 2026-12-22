use leptos::prelude::*;

use crate::app::components::{Icon, icons};
use crate::content::Degree;

#[component]
pub fn DegreeCard(degree: &'static Degree) -> impl IntoView {
    view! {
        <article class="education-card">
            <h3 class="education-degree">{degree.title}</h3>
            <p class="education-school">
                <Icon paths=icons::GRADUATION size=18/>
                <span>{format!("{} ({})", degree.institution, degree.acronym)}</span>
            </p>
            <p class="education-meta">
                {format!("{} · ", degree.location)} <time datetime=degree.year>{degree.year}</time>
            </p>
        </article>
    }
}
