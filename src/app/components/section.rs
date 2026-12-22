use leptos::prelude::*;

/// A titled block of the page whose children are laid out by the `grid` class.
#[component]
pub fn Section(
    id: &'static str,
    title: &'static str,
    grid: &'static str,
    children: Children,
) -> impl IntoView {
    let heading = format!("heading-{id}");
    view! {
        <section class="section" id=id aria-labelledby=heading>
            <div class="container">
                <div class="section-header">
                    <h2 class="section-title" id=heading.clone()>{title}</h2>
                    <div class="section-rule" aria-hidden="true"></div>
                </div>
                <div class=grid>{children()}</div>
            </div>
        </section>
    }
}
