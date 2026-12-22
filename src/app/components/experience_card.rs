use leptos::prelude::*;

use crate::app::components::{Icon, icons};
use crate::content::Experience;

#[component]
pub fn ExperienceCard(experience: &'static Experience) -> impl IntoView {
    view! {
        <article class="experience-card">
            <img
                src=experience.photo.src
                width=experience.photo.width
                height=experience.photo.height
                class="experience-card-image"
                alt=experience.photo_alt
                loading="lazy"
                decoding="async"
            />
            <div class="experience-card-body">
                <h3 class="experience-card-title">{experience.role}</h3>
                <p class="experience-card-institution">
                    <Icon paths=icons::BUILDING size=15/>
                    <span>{experience.institution}</span>
                </p>
                <p class="experience-card-text">{experience.description}</p>
            </div>
            <footer class="experience-card-footer">
                <div class="meta-line">
                    <Icon paths=icons::CALENDAR size=14/>
                    <span>
                        <time datetime=experience.start>{experience.period}</time>
                    </span>
                </div>
                <div class="meta-line">
                    <Icon paths=icons::MAP_PIN size=14/>
                    <span>{experience.location}</span>
                </div>
            </footer>
        </article>
    }
}
