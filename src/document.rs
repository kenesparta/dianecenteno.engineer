//! The two HTML documents of the site, rendered to strings.

use leptos::html::meta;
use leptos::prelude::*;

use crate::app::pages::{HomePage, NotFoundPage};
use crate::content::{PROFILE, SEO};
use crate::seo;

/// `index.html`: the whole page. `css` is the URL of the stylesheet.
pub fn index(css: &str) -> String {
    let canonical = format!("{}/", SEO.site_url);
    let social_title = format!("{} — {}", PROFILE.name, PROFILE.profession);
    let social_image = format!("{}{}", SEO.site_url, PROFILE.portrait.src);

    let open_graph = [
        ("og:locale", "es_PE".to_owned()),
        ("og:type", "profile".to_owned()),
        ("og:url", canonical.clone()),
        ("og:site_name", PROFILE.name.to_owned()),
        ("og:title", social_title.clone()),
        ("og:description", SEO.social_description.to_owned()),
        ("og:image", social_image.clone()),
        ("og:image:width", PROFILE.portrait.width.to_string()),
        ("og:image:height", PROFILE.portrait.height.to_string()),
        ("og:image:alt", PROFILE.portrait_alt.to_owned()),
    ];

    render(|| {
        view! {
            <!DOCTYPE html>
            <html lang="es-PE">
                <head>
                    <meta charset="UTF-8"/>
                    <meta name="viewport" content="width=device-width, initial-scale=1.0"/>
                    <title>{SEO.title}</title>
                    <meta name="description" content=SEO.description/>
                    <meta name="keywords" content=SEO.keywords.join(", ")/>
                    <meta name="author" content=PROFILE.name/>
                    <meta
                        name="robots"
                        content="index,follow,max-image-preview:large,max-snippet:-1"
                    />
                    <meta name="theme-color" content=THEME_COLOR/>
                    <link rel="canonical" href=canonical/>

                    {open_graph
                        .map(|(property, content)| meta().attr("property", property).content(content))
                        .collect_view()}

                    <meta name="twitter:card" content="summary_large_image"/>
                    <meta name="twitter:title" content=social_title/>
                    <meta name="twitter:description" content=SEO.social_description/>
                    <meta name="twitter:image" content=social_image/>
                    <meta name="twitter:image:alt" content=PROFILE.portrait_alt/>

                    <link rel="stylesheet" href=css/>
                    <script type="application/ld+json" inner_html=seo::person_json_ld()></script>
                </head>
                <body>
                    <HomePage/>
                </body>
            </html>
        }
    })
}

/// `404.html`.
pub fn not_found(css: &str) -> String {
    render(|| {
        view! {
            <!DOCTYPE html>
            <html lang="es-PE">
                <head>
                    <meta charset="UTF-8"/>
                    <meta name="viewport" content="width=device-width, initial-scale=1.0"/>
                    <title>{format!("Página no encontrada — {}", PROFILE.name)}</title>
                    <meta name="robots" content="noindex,nofollow"/>
                    <meta name="theme-color" content=THEME_COLOR/>
                    <link rel="stylesheet" href=css/>
                </head>
                <body>
                    <NotFoundPage/>
                </body>
            </html>
        }
    })
}

/// `--color-primary` of `style/main.css`.
const THEME_COLOR: &str = "#126a36";

/// Leptos marks some places in the HTML with an empty comment, `<!>`, for the
/// script that hydrates it. This site has none, so they go. Text cannot hold
/// one: Leptos escapes it, and so does the JSON-LD.
fn render<V: IntoView>(document: impl FnOnce() -> V) -> String {
    Owner::new()
        .with(|| document().to_html())
        .replace("<!>", "")
}

#[cfg(test)]
mod tests {
    use super::*;

    const CSS: &str = "/assets/site.css";

    #[test]
    fn index_is_complete() {
        let html = index(CSS);
        for expected in [
            r#"<html lang="es-PE">"#,
            r#"<link rel="canonical" href="https://dianecenteno.engineer/">"#,
            r#"<meta property="og:image" content="https://dianecenteno.engineer/img/susan.jpg">"#,
            r#"<h1 class="hero-profession">Ingeniera Agrónoma</h1>"#,
            "Maestría en Ciencias Económicas",
            "Municipalidad Distrital de Llochegua",
            "Vivero Frutícola Topara",
        ] {
            assert!(html.contains(expected), "missing {expected}");
        }
        assert_eq!(
            html.matches(r#"<article class="experience-card">"#).count(),
            23
        );
        assert_eq!(
            html.matches(r#"<article class="education-card">"#).count(),
            2
        );
        assert_eq!(html.matches(r#"<div class="skill-tile">"#).count(), 10);
    }

    #[test]
    fn documents_hold_nothing_a_strict_csp_blocks() {
        for html in [index(CSS), not_found(CSS)] {
            assert!(html.contains(r#"<link rel="stylesheet" href="/assets/site.css">"#));
            assert!(!html.contains(" style="));
            assert!(!html.contains("<style"));
        }
    }

    #[test]
    fn documents_are_plain_html() {
        let (index, not_found) = (index(CSS), not_found(CSS));
        for html in [&index, &not_found] {
            // `<!DOCTYPE html>` and no comment of any form.
            assert_eq!(html.matches("<!").count(), 1);
            for script in [".js", ".mjs", ".wasm", "modulepreload", "javascript:"] {
                assert!(!html.contains(script), "found {script}");
            }
        }
        // The JSON-LD is data, not code.
        assert_eq!(index.matches("<script").count(), 1);
        assert!(index.contains(r#"<script type="application/ld+json">"#));
        assert!(!not_found.contains("<script"));
        assert!(not_found.contains(r#"<meta name="robots" content="noindex,nofollow">"#));
    }
}
