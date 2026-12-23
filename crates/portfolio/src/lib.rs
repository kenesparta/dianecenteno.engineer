//! The content of the portfolio: `data/*.json`, parsed and validated.
//!
//! Native only. The site's `build.rs` loads it and compiles the result in, so
//! an invalid entry stops the build and the wasm carries no JSON parser. The
//! Typst CV (`cv/`) reads the same files, which is why the fields only the CV
//! uses are validated here too.

mod date;
mod metadata;
mod model;

use std::collections::HashSet;
use std::hash::Hash;
use std::path::{Path, PathBuf};
use std::{fs, io};

use serde::de::DeserializeOwned;

pub use date::{Date, DateError, period};
pub use model::{AssetPath, Education, Experience, Profile, SiteUrl, Skill, Text};

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("{}: {source}", path.display())]
    Read { path: PathBuf, source: io::Error },
    #[error("{}: {source}", path.display())]
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("{}: {source}", path.display())]
    Image {
        path: PathBuf,
        source: imagesize::ImageError,
    },
    #[error(
        "{}: has EXIF, XMP or IPTC metadata, which can hold a location: remove it",
        path.display()
    )]
    Metadata { path: PathBuf },
    #[error("{file}: {reason}")]
    Invalid { file: &'static str, reason: String },
}

#[derive(Debug)]
pub struct Portfolio {
    pub profile: Profile,
    pub experiences: Vec<Experience>,
    pub education: Vec<Education>,
    pub skills: Vec<Skill>,
}

impl Portfolio {
    /// Reads `data/*.json` under the repository `root`.
    pub fn load(root: &Path) -> Result<Self, LoadError> {
        let portfolio = Self {
            profile: read_json(root, "data/profile.json")?,
            experiences: read_json(root, "data/experience.json")?,
            education: read_json(root, "data/education.json")?,
            skills: read_json(root, "data/skills.json")?,
        };
        portfolio.validate()?;
        Ok(portfolio)
    }

    /// The rules that span more than one field; each field's own are in its type.
    fn validate(&self) -> Result<(), LoadError> {
        check(
            "data/profile.json",
            !self.profile.keywords.is_empty(),
            || "no keywords".into(),
        )?;

        let file = "data/experience.json";
        check(file, !self.experiences.is_empty(), || "no entries".into())?;
        check(file, unique(self.experiences.iter().map(|e| e.id)), || {
            "duplicate id".into()
        })?;
        for entry in &self.experiences {
            let id = entry.id;
            check(file, entry.fecha_inicio <= entry.fecha_fin, || {
                format!("id {id}: fechaFin precedes fechaInicio")
            })?;
            check(file, !entry.software.is_empty(), || {
                format!("id {id}: no software")
            })?;
        }

        let file = "data/education.json";
        check(file, !self.education.is_empty(), || "no entries".into())?;
        check(file, unique(self.education.iter().map(|e| e.id)), || {
            "duplicate id".into()
        })?;
        for entry in &self.education {
            let is_year = entry.anio.len() == 4 && entry.anio.bytes().all(|b| b.is_ascii_digit());
            check(file, is_year, || {
                format!("id {}: anio is not a four-digit year", entry.id)
            })?;
        }

        check("data/skills.json", !self.skills.is_empty(), || {
            "no entries".into()
        })
    }
}

/// Width and height in pixels of an image of `public/img/`, from its header.
/// Only that directory is published, so an image anywhere else is an error, and
/// so is one with metadata, which would be published with it.
pub fn image_size(root: &Path, asset: &AssetPath) -> Result<(usize, usize), LoadError> {
    check("data", asset.starts_with("/img/"), || {
        format!("`{}` is not under /img/", &**asset)
    })?;
    let path = root.join("public").join(asset.trim_start_matches('/'));
    match fs::read(&path) {
        Ok(image) => measure(path, &image),
        Err(source) => Err(LoadError::Read { path, source }),
    }
}

fn measure(path: PathBuf, image: &[u8]) -> Result<(usize, usize), LoadError> {
    if metadata::has_metadata(image) {
        return Err(LoadError::Metadata { path });
    }
    match imagesize::blob_size(image) {
        Ok(size) => Ok((size.width, size.height)),
        Err(source) => Err(LoadError::Image { path, source }),
    }
}

fn read_json<T: DeserializeOwned>(root: &Path, file: &str) -> Result<T, LoadError> {
    let path = root.join(file);
    let json = match fs::read_to_string(&path) {
        Ok(json) => json,
        Err(source) => return Err(LoadError::Read { path, source }),
    };
    serde_json::from_str(&json).map_err(|source| LoadError::Json { path, source })
}

fn check(
    file: &'static str,
    holds: bool,
    reason: impl FnOnce() -> String,
) -> Result<(), LoadError> {
    if holds {
        Ok(())
    } else {
        Err(LoadError::Invalid {
            file,
            reason: reason(),
        })
    }
}

fn unique<T: Eq + Hash>(items: impl IntoIterator<Item = T>) -> bool {
    let mut seen = HashSet::new();
    items.into_iter().all(|item| seen.insert(item))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repository() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn the_committed_data_is_valid_and_every_image_exists() {
        let root = repository();
        let portfolio = Portfolio::load(&root).unwrap();
        assert_eq!(portfolio.experiences.len(), 23);
        assert_eq!(portfolio.education.len(), 2);
        assert_eq!(portfolio.skills.len(), 10);

        let photos = portfolio.experiences.iter().map(|e| &e.foto);
        let logos = portfolio.skills.iter().map(|s| &s.image);
        for asset in photos.chain(logos) {
            let (width, height) = image_size(&root, asset).unwrap();
            assert!(width > 0 && height > 0, "{}", &**asset);
        }
        let portrait = image_size(&root, &portfolio.profile.hero_image).unwrap();
        assert_eq!(portrait, (1018, 1280));
    }

    #[test]
    fn only_published_images_are_accepted() {
        let size = |path: &str| {
            let asset = AssetPath::try_from(path.to_owned()).unwrap();
            image_size(&repository(), &asset)
        };
        assert!(size("/img/susan.jpg").is_ok());
        assert!(matches!(size("/susan.jpg"), Err(LoadError::Invalid { .. })));
        assert!(matches!(
            size("/img/none.webp"),
            Err(LoadError::Read { .. })
        ));
    }

    #[test]
    fn an_image_with_metadata_is_rejected() {
        // A 2x1 image: SOF0 holds its size.
        let size = b"\xff\xc0\x00\x0b\x08\x00\x01\x00\x02\x01\x01\x11\x00\xff\xd9";
        let measure = |image: &[u8]| measure("photo.jpg".into(), image);

        let clean = [b"\xff\xd8", &size[..]].concat();
        assert_eq!(measure(&clean).unwrap(), (2, 1));

        let photo = [b"\xff\xd8\xff\xe1\x00\x08Exif\0\0", &size[..]].concat();
        assert!(matches!(measure(&photo), Err(LoadError::Metadata { .. })));
    }

    /// The repository is public, so even an image no page uses must be clean.
    #[test]
    fn no_committed_image_has_metadata() {
        let mut folders = vec![repository().join("public/img")];
        let mut images = 0;
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                } else if path.file_name().is_some_and(|name| name != ".DS_Store") {
                    let image = fs::read(&path).unwrap();
                    measure(path, &image).unwrap();
                    images += 1;
                }
            }
        }
        assert!(images > 0);
    }

    #[test]
    fn rules_across_fields_are_enforced() {
        let broken = |change: fn(&mut Portfolio)| {
            let mut portfolio = Portfolio::load(&repository()).unwrap();
            change(&mut portfolio);
            portfolio.validate().unwrap_err().to_string()
        };

        assert_eq!(
            broken(|p| p.experiences[1].id = p.experiences[0].id),
            "data/experience.json: duplicate id"
        );
        assert_eq!(
            broken(|p| p.experiences[0].fecha_fin = Date::from_dmy("31-12-2012").unwrap()),
            "data/experience.json: id 1: fechaFin precedes fechaInicio"
        );
        assert_eq!(broken(|p| p.skills.clear()), "data/skills.json: no entries");
    }
}
