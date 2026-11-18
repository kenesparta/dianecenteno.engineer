# dianecenteno.engineer

Static SEO portfolio website and automated Typst CV generator for **Ing. Diane Centeno** (`https://dianecenteno.engineer`).

## Architecture

- **Single source of truth (`data/`):** `profile.json`, `experience.json`, `education.json`, and `skills.json` drive **both** the website and the downloadable PDF CV.
- **Zero-JS pre-rendered static SEO HTML:** Built at compile time with **TypeScript** + **Vite** (`src/seo-plugin.ts`), outputting semantic HTML5, `schema.org/Person` JSON-LD, OpenGraph/Twitter metadata, `sitemap.xml`, `robots.txt`, and `404.html` with `0 KB` of client-side JavaScript.
- **Custom CSS theme (`src/styles/theme.css`):** Zero UI libraries or third-party CDNs; fonts (`DM Serif Display` and `Roboto`) are self-hosted in `fonts/`, enabling a strict `script-src 'none'; style-src 'self'` Content-Security-Policy at CloudFront.
- **Deterministic Typst CV (`cv/`):** Compiled from `cv/main.typ` with `--font-path fonts --ignore-system-fonts` into `dist/cv/cv.pdf` (never committed as a binary blob).
- **Minimal, hardened `pnpm` setup:** Zero runtime `dependencies`; `devDependencies` limited strictly to `typescript`, `@types/node`, and `vite`, guarded by `ignore-scripts=true`, `minimumReleaseAge: 10080`, and `trustPolicy: no-downgrade`.

## Prerequisites

- Node.js `>= 22.12`
- `pnpm` `12.x`
- [Typst](https://typst.app/open-source) (`brew install typst`)

## Commands

```bash
make dev        # Local Vite dev server (compiles /cv/cv.pdf on demand)
make check      # Full check: tsc --noEmit + node:test + Vite build + Typst CV
make build      # Build dist/ (static website + dist/cv/cv.pdf)
make build/cv   # Compile dist/cv/cv.pdf alone
make test       # Run unit, schema, and SEO tests
make clean      # Remove dist/
```

## Deployment

Infrastructure (Route 53 + DNSSEC, ACM, OAC-locked S3 bucket `dianecenteno-site`, CloudFront HTTP/2+3, and GitHub OIDC role) is managed in `personal-infra`.

- Pushing to `main` runs `.github/workflows/ci.yml` (audit, typecheck, tests, Vite + Typst build, CV artifact upload).
- Pushing a `vX.Y.Z` tag runs `.github/workflows/release.yml`, publishing `dist/` + `dist/cv/cv.pdf` to S3 via OIDC (`AWS_ROLE_ARN` secret + `CLOUDFRONT_DISTRIBUTION_ID` repository variable) and invalidating CloudFront.
