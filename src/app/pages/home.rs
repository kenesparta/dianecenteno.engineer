use leptos::prelude::*;

use crate::app::components::{DegreeCard, ExperienceCard, Hero, Section, SiteFooter, SkillTile};
use crate::content::{DEGREES, EXPERIENCES, SKILLS};

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <a class="skip-link" href="#contenido">"Saltar al contenido principal"</a>
        <Hero/>
        <main id="contenido">
            <Section id="experiencia" title="Mi Experiencia" grid="experience-grid">
                {EXPERIENCES
                    .iter()
                    .map(|experience| view! { <ExperienceCard experience/> })
                    .collect_view()}
            </Section>
            <Section id="educacion" title="Educación" grid="education-grid">
                {DEGREES.iter().map(|degree| view! { <DegreeCard degree/> }).collect_view()}
            </Section>
            <Section id="tecnologias" title="Tecnologías" grid="skills-grid">
                {SKILLS.iter().map(|skill| view! { <SkillTile skill/> }).collect_view()}
            </Section>
        </main>
        <SiteFooter/>
    }
}
