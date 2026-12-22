//! What crawlers read besides the HTML: JSON-LD, the sitemap and robots.txt.

use serde_json::json;

use crate::content::{BUILD_DATE, DEGREES, PROFILE, SEO, SKILLS};

/// schema.org `Person`, for a `<script type="application/ld+json">`.
///
/// `<` is written `\u003c`, the same inside a JSON string, so no text can close
/// the element early.
pub fn person_json_ld() -> String {
    // Chronological, unlike the page.
    let degrees = || DEGREES.iter().rev();
    let skills = SKILLS.iter().map(|skill| skill.name);
    json!({
        "@context": "https://schema.org",
        "@type": "Person",
        "name": PROFILE.name,
        "honorificPrefix": "Ing.",
        "jobTitle": PROFILE.profession,
        "description": SEO.description,
        "url": format!("{}/", SEO.site_url),
        "image": format!("{}{}", SEO.site_url, PROFILE.portrait.src),
        "alumniOf": degrees().take(1).map(|degree| json!({
            "@type": "CollegeOrUniversity",
            "name": degree.institution,
            "address": {
                "@type": "PostalAddress",
                "addressLocality": "Ayacucho",
                "addressCountry": "PE",
            },
        })).collect::<Vec<_>>(),
        "hasCredential": degrees().map(|degree| json!({
            "@type": "EducationalOccupationalCredential",
            "name": degree.title,
            "dateCreated": degree.year,
        })).collect::<Vec<_>>(),
        "knowsAbout": SEO.keywords.iter().copied().chain(skills).collect::<Vec<_>>(),
    })
    .to_string()
    .replace('<', "\\u003c")
}

pub fn sitemap_xml() -> String {
    let mut urls = String::new();
    for (path, priority) in [("/", "1.0"), (PROFILE.cv_path, "0.8")] {
        let path = path.replace('&', "&amp;").replace('<', "&lt;");
        urls.push_str(&format!(
            "  <url>
    <loc>{}{path}</loc>
    <lastmod>{BUILD_DATE}</lastmod>
    <changefreq>monthly</changefreq>
    <priority>{priority}</priority>
  </url>
",
            SEO.site_url
        ));
    }
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
{urls}</urlset>
"#
    )
}

pub fn robots_txt() -> String {
    format!(
        "User-agent: *\nAllow: /\n\nSitemap: {}/sitemap.xml\n",
        SEO.site_url
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_ld_describes_the_person() {
        let person: serde_json::Value = serde_json::from_str(&person_json_ld()).unwrap();
        assert_eq!(person["@type"], "Person");
        assert_eq!(person["name"], "Diane Centeno");
        assert_eq!(person["hasCredential"][0]["dateCreated"], "2017");
        assert_eq!(person["alumniOf"].as_array().unwrap().len(), 1);
        assert_eq!(person["knowsAbout"].as_array().unwrap().len(), 19);
    }

    #[test]
    fn crawler_files_point_at_the_site() {
        let sitemap = sitemap_xml();
        assert!(sitemap.contains("<loc>https://dianecenteno.engineer/</loc>"));
        assert!(sitemap.contains("<loc>https://dianecenteno.engineer/cv/cv.pdf</loc>"));
        assert!(robots_txt().contains("Sitemap: https://dianecenteno.engineer/sitemap.xml"));
    }
}
