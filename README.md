# dianecenteno.engineer

Static portfolio website, plain HTML and CSS written by a **Rust** program, and automated Typst CV generator for **Ing. Diane Centeno** (`https://dianecenteno.engineer`).

## Architecture

- **Single source of truth (`data/`):** `profile.json`, `experience.json`, `education.json`, and `skills.json` drive **both** the website and the downloadable PDF CV.
- **Prerendered:** `make build` renders the Leptos components of `src/app/` once, to semantic HTML5 with `schema.org/Person` JSON-LD, OpenGraph/Twitter metadata, `sitemap.xml`, `robots.txt`, and `404.html`. There is no server and no database in production.
- **No JavaScript and no WebAssembly:** nothing on the page needs a script, so none is built and the Content-Security-Policy can block them all. Tests in `src/document.rs` and `src/export.rs` keep it so.
- **Content compiled in:** `build.rs` validates `data/*.json` and every image through `crates/portfolio` and turns them into Rust statics. A bad entry fails the build.
- **Custom CSS theme (`style/main.css`):** zero UI libraries or third-party CDNs; web fonts (`DM Serif Display` and `Roboto`) are self-hosted from `public/fonts/`.
- **Deterministic Typst CV (`cv/`):** compiled from `cv/main.typ` with `--font-path fonts --ignore-system-fonts` into `dist/cv/cv.pdf` (never committed as a binary blob).

```
data/               Content, shared by the website and the CV
crates/portfolio/   Parses and validates data/ (build time only)
build.rs            data/ → the statics of src/content.rs
src/app/            The Leptos UI: pages/ and components/
src/document.rs     The two HTML documents and their <head>
src/export.rs       Writes dist/, naming assets after their content
src/server.rs       Local servers: development and preview
style/ public/      CSS, images and web fonts
cv/ fonts/          Typst CV and its fonts
```

## Prerequisites

- [Rust](https://rustup.rs) (`rust-toolchain.toml` selects the version)
- [Typst](https://typst.app/open-source) (`brew install typst`)

## Commands

```bash
make dev        # Dev server on http://127.0.0.1:3000: reload the page to see a change
make check      # Full check: rustfmt + Clippy + tests + website + Typst CV
make build      # Build dist/ (static website + dist/cv/cv.pdf)
make build/cv   # Compile dist/cv/cv.pdf alone
make preview    # Build, then serve dist/ under the production Content-Security-Policy
make test       # Run unit, data, and SEO tests
make security   # Audit the dependencies (needs cargo-audit and the stable toolchain)
make clean      # Remove dist/ and target/
```

`make dev` builds the page, the 404 page and the CV again each time they are loaded, and shows a compile error in the browser. A missing file, such as an image, gets an empty 404. Restart it after a change to `src/server.rs`. `PORT=3001 make dev` uses another port, and `make preview` takes it too.

## Images

Images in `public/img/` must have no metadata, because a phone writes the location of a photo there. The build rejects them. Exporting with `cwebp photo.jpg -o public/img/galery/024.webp` leaves it out.

Run `make test` before pushing a new image: the repository is public, and so is its history.

Only the images named in `data/*.json` are published. To take one offline, remove it there and release: the release deletes it from S3 and from CloudFront's cache. Browsers that already loaded it can keep it for a day.

## Contributing

Every change reaches `main` through a pull request whose `verify` check passes. The branch is `type/short-description`, and the title and each commit are `type(scope): summary`; CI checks all three. [`.github/BRANCH_TEMPLATE.md`](.github/BRANCH_TEMPLATE.md) lists the types.

## Deployment

Infrastructure (Route 53 + DNSSEC, ACM, OAC-locked S3 bucket `dianecenteno-site`, CloudFront HTTP/2+3, and GitHub OIDC role) is managed in `personal-infra`.

- Pushing to `main` runs `.github/workflows/ci.yml` (audit, lints, tests, website + Typst build, CV artifact upload).
- Pushing a `vX.Y.Z` tag on a commit of `main` runs `.github/workflows/release.yml`. Its `build` job compiles the site without any AWS access; its `deploy` job, the only one that can assume the AWS role, waits for the owner's approval in the `release` environment, runs none of that code and only copies the result, publishing `dist/` + `dist/cv/cv.pdf` to S3 via OIDC (the environment's `AWS_ROLE_ARN` secret + `CLOUDFRONT_DISTRIBUTION_ID` repository variable) and invalidating CloudFront. The footer shows the release being served, as `v2.0.0 · 9b49e0b` (tag and commit); local builds show `dev`.
- Once the site serves the new version, the `publish` job adds it to [Releases](https://github.com/kenesparta/dianecenteno.engineer/releases), with notes made from the merged pull requests. The title and the notes can be edited there.

To release, raise the version in `Cargo.toml` and `Cargo.lock` in a pull request. After it merges, push a signed tag on that commit, then approve the deployment on the run's page. While one release waits, only the newest of the later ones is kept. A tag that is not annotated, signed and on `main` is refused, and a tag cannot be moved or deleted afterwards.

```bash
git fetch origin && git tag -s v2.0.3 -m v2.0.3 origin/main && git push origin v2.0.3
```

**Content-Security-Policy.** CloudFront sets it, in `personal-infra`'s `terraform/static-dianecenteno.tf`. The pages have no script, so the policy can block them all:

```
default-src 'none'; script-src 'none'
```

`make preview` and `make dev` enforce the whole policy locally, from `src/server.rs`, without `upgrade-insecure-requests`, which stays in CloudFront's.
