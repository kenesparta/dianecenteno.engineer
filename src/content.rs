//! What the page says. `build.rs` writes the statics from `data/*.json`; the
//! lists are already in display order, most recent first.

pub struct Image {
    pub src: &'static str,
    pub width: u32,
    pub height: u32,
}

pub struct Profile {
    pub name: &'static str,
    pub honorific_name: &'static str,
    pub greeting: &'static str,
    pub profession: &'static str,
    pub summary: &'static str,
    pub portrait: Image,
    pub portrait_alt: &'static str,
    pub cv_path: &'static str,
    pub cv_label: &'static str,
}

/// Only the prerendered `<head>`, sitemap and robots.txt use it.
pub struct Seo {
    pub site_url: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub social_description: &'static str,
    pub keywords: &'static [&'static str],
}

pub struct Experience {
    pub role: &'static str,
    pub institution: &'static str,
    pub description: &'static str,
    pub photo: Image,
    pub photo_alt: &'static str,
    /// ISO date.
    pub start: &'static str,
    pub period: &'static str,
    pub location: &'static str,
}

pub struct Degree {
    pub title: &'static str,
    pub institution: &'static str,
    pub acronym: &'static str,
    pub location: &'static str,
    pub year: &'static str,
}

pub struct Skill {
    pub name: &'static str,
    pub logo: Image,
}

include!(concat!(env!("OUT_DIR"), "/content.rs"));
