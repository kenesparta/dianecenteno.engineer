//! Writes the static site to `dist/`, ready for S3.

use std::fs;
use std::hash::{DefaultHasher, Hasher};
use std::path::Path;

use anyhow::{Context, Result, ensure};

use crate::content::{EXPERIENCES, PROFILE, SKILLS};
use crate::{document, seo};

pub const DIST: &str = "dist";
const PUBLIC: &str = "public";

/// Replaces the directory `dist` with the site.
pub fn run(dist: &Path) -> Result<()> {
    if dist.exists() {
        fs::remove_dir_all(dist).with_context(|| format!("cannot clear {}", dist.display()))?;
    }
    for image in images() {
        let file = image.trim_start_matches('/');
        write(&dist.join(file), read(&Path::new(PUBLIC).join(file))?)?;
    }

    // A file is named after its content, so the fonts come before the CSS that
    // names them, and the CSS before the HTML.
    let mut css = read_text(Path::new("style/main.css"))?;
    for font in files(&Path::new(PUBLIC).join("fonts"))? {
        let (stem, extension) = font.rsplit_once('.').context("font without extension")?;
        let bytes = read(&Path::new(PUBLIC).join("fonts").join(&font))?;
        let hashed = write_hashed(dist, stem, extension, &bytes)?;
        css = css.replace(&format!("/fonts/{font}"), &format!("/assets/{hashed}"));
    }
    ensure!(
        !css.contains("/fonts/"),
        "style/main.css links a font missing from public/fonts/"
    );
    let css = write_hashed(dist, "dianecenteno", "css", css.as_bytes())?;

    let css = format!("/assets/{css}");
    write(&dist.join("index.html"), document::index(&css))?;
    write(&dist.join("404.html"), document::not_found(&css))?;
    write(&dist.join("sitemap.xml"), seo::sitemap_xml())?;
    write(&dist.join("robots.txt"), seo::robots_txt())
}

/// The images the page shows. The others in `public/img/` are not published, so
/// removing one from `data/*.json` takes it off the site.
fn images() -> impl Iterator<Item = &'static str> {
    let photos = EXPERIENCES.iter().map(|entry| entry.photo.src);
    let logos = SKILLS.iter().map(|skill| skill.logo.src);
    [PROFILE.portrait.src]
        .into_iter()
        .chain(photos)
        .chain(logos)
}

/// Writes `dist/assets/<stem>-<hash>.<extension>` and returns its file name.
fn write_hashed(dist: &Path, stem: &str, extension: &str, bytes: &[u8]) -> Result<String> {
    let mut hasher = DefaultHasher::new();
    hasher.write(bytes);
    let file = format!("{stem}-{:016x}.{extension}", hasher.finish());
    write(&dist.join("assets").join(&file), bytes)?;
    Ok(file)
}

fn files(dir: &Path) -> Result<Vec<String>> {
    fs::read_dir(dir)
        .with_context(|| format!("cannot list {}", dir.display()))?
        .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
        .collect()
}

fn read(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).with_context(|| format!("cannot read {}", path.display()))
}

fn read_text(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))
}

fn write(path: &Path, content: impl AsRef<[u8]>) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("cannot create {}", parent.display()))?;
    }
    fs::write(path, content).with_context(|| format!("cannot write {}", path.display()))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn exactly_the_images_the_pages_link_are_published() {
        let css = "/assets/site.css";
        let html = document::index(css) + &document::not_found(css);
        let linked: BTreeSet<&str> = html
            .match_indices("/img/")
            .filter_map(|(start, _)| html[start..].split('"').next())
            .collect();
        assert_eq!(images().collect::<BTreeSet<_>>(), linked);
    }

    /// No pull request runs release.yml. Its upload stops halfway on a kind of
    /// file that `assets/` lacks, and would leave out one that it does not name.
    #[test]
    fn the_release_uploads_the_kinds_of_asset_that_exist() -> Result<()> {
        let dist = Path::new(env!("OUT_DIR")).join("dist");
        run(&dist)?;
        let assets = files(&dist.join("assets"))?;
        let exported: BTreeSet<&str> = assets
            .iter()
            .filter_map(|file| Some(file.rsplit_once('.')?.1))
            .collect();
        assert_eq!(exported, BTreeSet::from(["css", "woff2"]));

        let workflow = read_text(Path::new(".github/workflows/release.yml"))?;
        let uploaded: BTreeSet<&str> = workflow
            .lines()
            .filter_map(|line| line.trim().strip_prefix("publish_hashed "))
            .filter_map(|arguments| arguments.split(' ').next())
            .collect();
        assert_eq!(uploaded, exported);
        Ok(())
    }
}
