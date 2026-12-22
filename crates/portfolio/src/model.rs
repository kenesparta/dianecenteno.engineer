//! The records of `data/*.json`, under their JSON names.

use std::num::NonZeroU32;
use std::ops::Deref;

use serde::Deserialize;

use crate::Date;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub name: Text,
    pub honorific_name: Text,
    pub greeting: Text,
    pub profession: Text,
    pub email: Text,
    pub domain: Text,
    pub site_url: SiteUrl,
    pub hero_image: AssetPath,
    pub hero_image_alt: Text,
    pub cv_path: AssetPath,
    pub cv_download_label: Text,
    pub summary_web: Text,
    pub summary_cv: Text,
    pub seo_title: Text,
    pub seo_description: Text,
    pub og_description: Text,
    pub keywords: Vec<Text>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Experience {
    pub id: NonZeroU32,
    pub foto: AssetPath,
    pub cargo: Text,
    pub descripcion_web: Text,
    pub descripcion_cv: Text,
    pub fecha_inicio: Date,
    pub fecha_fin: Date,
    pub institucion: Text,
    pub institucion_cv: Text,
    pub region: Text,
    pub provincia: Text,
    /// Empty when the job covered the whole province.
    pub distrito: String,
    pub ubicacion_cv: Text,
    pub software: Vec<Text>,
}

impl Experience {
    /// "Distrito - Provincia - Región", without the district when there is none.
    pub fn location(&self) -> String {
        let (distrito, provincia, region) = (&self.distrito, &*self.provincia, &*self.region);
        if distrito.is_empty() {
            format!("{provincia} - {region}")
        } else {
            format!("{distrito} - {provincia} - {region}")
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Education {
    pub id: NonZeroU32,
    pub institucion: Text,
    pub siglas: Text,
    pub ubicacion: Text,
    pub anio: Text,
    pub grado: Text,
}

#[derive(Debug, Deserialize)]
pub struct Skill {
    pub name: Text,
    pub image: AssetPath,
}

/// Text that is not blank.
#[derive(Debug, Deserialize)]
#[serde(try_from = "String")]
pub struct Text(String);

/// The path of a file of this site, as its URL: `/img/susan.jpg`.
#[derive(Debug, Deserialize)]
#[serde(try_from = "String")]
pub struct AssetPath(String);

/// The origin of the site, without a trailing slash: paths are appended to it.
#[derive(Debug, Deserialize)]
#[serde(try_from = "String")]
pub struct SiteUrl(String);

impl TryFrom<String> for Text {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        if text.trim().is_empty() {
            Err("blank text")
        } else {
            Ok(Self(text))
        }
    }
}

impl TryFrom<String> for AssetPath {
    type Error = String;

    fn try_from(path: String) -> Result<Self, Self::Error> {
        if path.starts_with('/') && !path.starts_with("//") && !path.contains("..") {
            Ok(Self(path))
        } else {
            Err(format!("`{path}` is not a path within this site"))
        }
    }
}

impl TryFrom<String> for SiteUrl {
    type Error = String;

    fn try_from(url: String) -> Result<Self, Self::Error> {
        if url.starts_with("https://") && !url.ends_with('/') {
            Ok(Self(url))
        } else {
            Err(format!("`{url}` is not https:// without a trailing slash"))
        }
    }
}

impl Deref for Text {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl Deref for AssetPath {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl Deref for SiteUrl {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_text_is_rejected() {
        assert!(serde_json::from_str::<Text>(r#"" ""#).is_err());
        assert_eq!(&*serde_json::from_str::<Text>(r#""Ica""#).unwrap(), "Ica");
    }

    #[test]
    fn asset_paths_stay_within_the_site() {
        let accepts = |path: &str| AssetPath::try_from(path.to_owned()).is_ok();
        assert!(accepts("/img/susan.jpg"));
        assert!(!accepts("img/susan.jpg"));
        assert!(!accepts("//evil.example/susan.jpg"));
        assert!(!accepts("/img/../../secret"));
    }

    #[test]
    fn the_site_url_is_an_https_origin() {
        let accepts = |url: &str| SiteUrl::try_from(url.to_owned()).is_ok();
        assert!(accepts("https://dianecenteno.engineer"));
        assert!(!accepts("https://dianecenteno.engineer/"));
        assert!(!accepts("http://dianecenteno.engineer"));
    }
}
