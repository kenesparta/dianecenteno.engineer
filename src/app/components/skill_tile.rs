use leptos::prelude::*;

use crate::content::Skill;

#[component]
pub fn SkillTile(skill: &'static Skill) -> impl IntoView {
    view! {
        <div class="skill-tile">
            <img
                src=skill.logo.src
                width=skill.logo.width
                height=skill.logo.height
                alt=skill.name
                title=skill.name
                loading="lazy"
                decoding="async"
            />
        </div>
    }
}
