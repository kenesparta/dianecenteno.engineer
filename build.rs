//! Compiles `data/*.json` into the statics of `src/content.rs`.
//!
//! The data is validated here, so a bad entry or a missing image fails the
//! build, and the wasm gets plain `&'static str`s instead of a JSON parser.

use std::cmp::Reverse;
use std::error::Error;
use std::fmt::Write;
use std::path::Path;
use std::{env, fs};

use portfolio::{AssetPath, Date, LoadError, Portfolio, image_size, period};

fn main() {
    if let Err(error) = generate() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn generate() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=data");
    println!("cargo::rerun-if-changed=public/img");
    println!("cargo::rerun-if-env-changed=BUILD_DATE");

    let root = env::var("CARGO_MANIFEST_DIR")?;
    let mut portfolio = Portfolio::load(Path::new(&root))?;
    let image = |asset: &AssetPath| -> Result<String, LoadError> {
        let (width, height) = image_size(Path::new(&root), asset)?;
        let src = &**asset;
        Ok(format!(
            "Image {{ src: {src:?}, width: {width}, height: {height} }}"
        ))
    };

    // The Makefile sets it, so the server and the wasm agree on the date and a
    // cached build script cannot keep an old one.
    let today = match env::var("BUILD_DATE") {
        Ok(date) if !date.is_empty() => Date::from_iso(&date)?,
        _ => Date::today(),
    };

    // `{:?}` of a str is a Rust string literal.
    let mut code = String::new();
    writeln!(code, "pub static BUILD_DATE: &str = \"{today}\";")?;
    writeln!(code, "pub static BUILD_YEAR: &str = \"{}\";", today.year())?;

    let profile = &portfolio.profile;
    writeln!(
        code,
        "pub static PROFILE: Profile = Profile {{ name: {:?}, honorific_name: {:?}, \
         greeting: {:?}, profession: {:?}, summary: {:?}, portrait: {}, portrait_alt: {:?}, \
         cv_path: {:?}, cv_label: {:?} }};",
        &*profile.name,
        &*profile.honorific_name,
        &*profile.greeting,
        &*profile.profession,
        &*profile.summary_web,
        image(&profile.hero_image)?,
        &*profile.hero_image_alt,
        &*profile.cv_path,
        &*profile.cv_download_label,
    )?;
    let keywords: Vec<&str> = profile.keywords.iter().map(|keyword| &**keyword).collect();
    writeln!(
        code,
        "pub static SEO: Seo = Seo {{ site_url: {:?}, title: {:?}, description: {:?}, \
         social_description: {:?}, keywords: &{keywords:?} }};",
        &*profile.site_url,
        &*profile.seo_title,
        &*profile.seo_description,
        &*profile.og_description,
    )?;

    portfolio.experiences.sort_by_key(|entry| Reverse(entry.id));
    writeln!(code, "pub static EXPERIENCES: &[Experience] = &[")?;
    for entry in &portfolio.experiences {
        let location = entry.location();
        let photo_alt = format!("{} en {} ({location})", &*entry.cargo, &*entry.institucion);
        writeln!(
            code,
            "Experience {{ role: {:?}, institution: {:?}, description: {:?}, photo: {}, \
             photo_alt: {photo_alt:?}, start: \"{}\", period: {:?}, location: {location:?} }},",
            &*entry.cargo,
            &*entry.institucion,
            &*entry.descripcion_web,
            image(&entry.foto)?,
            entry.fecha_inicio,
            period(entry.fecha_inicio, entry.fecha_fin),
        )?;
    }
    writeln!(code, "];")?;

    portfolio.education.sort_by_key(|entry| Reverse(entry.id));
    writeln!(code, "pub static DEGREES: &[Degree] = &[")?;
    for entry in &portfolio.education {
        writeln!(
            code,
            "Degree {{ title: {:?}, institution: {:?}, acronym: {:?}, location: {:?}, \
             year: {:?} }},",
            &*entry.grado, &*entry.institucion, &*entry.siglas, &*entry.ubicacion, &*entry.anio,
        )?;
    }
    writeln!(code, "];")?;

    writeln!(code, "pub static SKILLS: &[Skill] = &[")?;
    for skill in &portfolio.skills {
        let (name, logo) = (&*skill.name, image(&skill.image)?);
        writeln!(code, "Skill {{ name: {name:?}, logo: {logo} }},")?;
    }
    writeln!(code, "];")?;

    fs::write(Path::new(&env::var("OUT_DIR")?).join("content.rs"), code)?;
    Ok(())
}
