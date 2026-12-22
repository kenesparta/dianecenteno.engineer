//! Writes the static site to `dist/`, ready for S3.

use std::fs;
use std::hash::{DefaultHasher, Hasher};
use std::path::Path;

use anyhow::{Context, Result, ensure};
use leptos::prelude::LeptosOptions;

use crate::document::{self, Assets};
use crate::{bundle, seo};

pub const DIST: &str = "dist";
const PUBLIC: &str = "public";

/// Expects the output of `cargo leptos build --release`. Replaces `dist/`.
pub fn run(options: &LeptosOptions) -> Result<()> {
    let dist = Path::new(DIST);
    if dist.exists() {
        fs::remove_dir_all(dist).context("cannot clear dist/")?;
    }
    copy_dir(&Path::new(PUBLIC).join("img"), &dist.join("img"))?;

    let name = &options.output_name;
    let pkg = Path::new(&*options.site_root).join(&*options.site_pkg_dir);
    let built = |extension: &str| pkg.join(format!("{name}.{extension}"));

    // A file is named after its content, so whatever names another one is
    // written after it: the fonts before the CSS, the wasm before the glue.
    let mut css = read_text(&built("css"))?;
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
    let css = write_hashed(dist, name, "css", css.as_bytes())?;

    let wasm = write_hashed(dist, name, "wasm", &read(&built("wasm"))?)?;
    let js = bundle::self_starting(&read_text(&built("js"))?, &wasm);
    let js = write_hashed(dist, name, "js", js.as_bytes())?;

    let assets = Assets {
        css: format!("/assets/{css}"),
        js: format!("/assets/{js}"),
    };
    write(&dist.join("index.html"), document::index(&assets, None))?;
    write(&dist.join("404.html"), document::not_found(&assets))?;
    write(&dist.join("sitemap.xml"), seo::sitemap_xml())?;
    write(&dist.join("robots.txt"), seo::robots_txt())
}

/// Writes `dist/assets/<stem>-<hash>.<extension>` and returns its file name.
fn write_hashed(dist: &Path, stem: &str, extension: &str, bytes: &[u8]) -> Result<String> {
    let mut hasher = DefaultHasher::new();
    hasher.write(bytes);
    let file = format!("{stem}-{:016x}.{extension}", hasher.finish());
    write(&dist.join("assets").join(&file), bytes)?;
    Ok(file)
}

fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    for entry in fs::read_dir(from).with_context(|| format!("cannot list {}", from.display()))? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            write(&target, read(&entry.path())?)?;
        }
    }
    Ok(())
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
