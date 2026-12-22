use leptos::prelude::*;

use crate::content::{BUILD_YEAR, PROFILE};

// release.yml sets both to the tag and commit it publishes. They are read at
// compile time, into the HTML and the wasm alike, so hydration finds the same
// text. Any other build has neither and shows "dev".
const APP_VERSION: Option<&str> = option_env!("APP_VERSION");
const APP_BUILD: Option<&str> = option_env!("APP_BUILD");

#[component]
pub fn SiteFooter() -> impl IntoView {
    view! {
        <footer class="site-footer">
            <div class="container">
                {format!("© {BUILD_YEAR} — {}", PROFILE.honorific_name)}
                <p class="site-version">{release_stamp(APP_VERSION, APP_BUILD)}</p>
            </div>
        </footer>
    }
}

/// "v2.0.0 · 9b49e0b": the release and its short commit.
fn release_stamp(version: Option<&str>, commit: Option<&str>) -> String {
    match (version, commit) {
        (None, _) => "dev".to_owned(),
        (Some(version), None) => version.to_owned(),
        (Some(version), Some(commit)) => {
            format!("{version} · {}", commit.get(..7).unwrap_or(commit))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::release_stamp;

    #[test]
    fn the_stamp_names_the_release_and_its_short_commit() {
        let commit = Some("9b49e0b21ee06a24bc976ae42bb63e3852dcc188");
        assert_eq!(release_stamp(Some("v2.0.0"), commit), "v2.0.0 · 9b49e0b");
        assert_eq!(release_stamp(Some("v2.0.0"), None), "v2.0.0");
        assert_eq!(release_stamp(None, commit), "dev");
    }
}
