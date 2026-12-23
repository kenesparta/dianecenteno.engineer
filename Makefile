.PHONY: help dev build build/web build/cv preview lint lint/native lint/wasm test check security clean

# Read by build.rs: the footer year and the sitemap date, the same in both builds.
export BUILD_DATE ?= $(shell date -u +%F)

SITE := $(or $(CARGO_TARGET_DIR),target)/release/dianecenteno

help: ## Show available targets
	@awk 'BEGIN { FS = ":.*## ?" } /^[a-zA-Z0-9\/_-]+:.*##/ { printf "%-16s%s\n", $$1, $$2 }' $(MAKEFILE_LIST)

dev: ## Start the dev server with live reload (compiles /cv/cv.pdf on demand)
	@cargo leptos watch

build/web: ## Prerender the site and its WASM into dist/
	@cargo leptos build --release
	@$(SITE) export

build/cv: ## Compile Typst CV into dist/cv/cv.pdf (deterministic bundled fonts)
	@mkdir -p dist/cv
	@typst compile --root . cv/main.typ dist/cv/cv.pdf --font-path fonts --ignore-system-fonts

build: ## Build both the static website and dist/cv/cv.pdf
	@$(MAKE) build/web
	@$(MAKE) build/cv

preview: build ## Serve dist/ locally under the production Content-Security-Policy
	@$(SITE) preview

lint/native: ## Check formatting and lint the native build
	@cargo fmt --all --check
	@cargo clippy --locked --workspace --all-targets --features ssr -- -D warnings

lint/wasm: ## Lint the WASM build
	@cargo clippy --locked --lib --features hydrate --target wasm32-unknown-unknown --target-dir target/front -- -D warnings

lint: lint/native lint/wasm ## Lint both builds

test: ## Run the unit, data and SEO tests
	@cargo test --locked --workspace --features ssr

check: lint test build ## Full local CI check (lints + tests + web + Typst CV)

# The stable toolchain, because plain `cargo` would download the pinned one in CI.
security: ## Audit the dependencies for advisories, yanked and unsound crates
	@cargo +stable audit --deny yanked --deny unsound

clean: ## Remove the generated dist/ and target/ directories and stray PDFs
	@rm -rf dist target *.pdf
