.PHONY: help dev build build/web build/cv preview lint test check security clean

# Read by build.rs: the footer year and the sitemap date.
export BUILD_DATE ?= $(shell date -u +%F)

help: ## Show available targets
	@awk 'BEGIN { FS = ":.*## ?" } /^[a-zA-Z0-9\/_-]+:.*##/ { printf "%-16s%s\n", $$1, $$2 }' $(MAKEFILE_LIST)

dev: ## Start the dev server: reload the page to see a change
	@cargo run

# Not a release build: this program writes the site and does not ship.
build/web: ## Prerender the site into dist/
	@cargo run --locked -- export

build/cv: ## Compile Typst CV into dist/cv/cv.pdf (deterministic bundled fonts)
	@mkdir -p dist/cv
	@typst compile --root . cv/main.typ dist/cv/cv.pdf --font-path fonts --ignore-system-fonts

build: ## Build both the static website and dist/cv/cv.pdf
	@$(MAKE) build/web
	@$(MAKE) build/cv

preview: build ## Serve dist/ locally under the production Content-Security-Policy
	@cargo run --locked -- preview

lint: ## Check formatting and run Clippy
	@cargo fmt --all --check
	@cargo clippy --locked --workspace --all-targets -- -D warnings

test: ## Run the unit, data and SEO tests
	@cargo test --locked --workspace

check: lint test build ## Full local CI check (lints + tests + web + Typst CV)

# The stable toolchain, because plain `cargo` would download the pinned one in CI.
security: ## Audit the dependencies for advisories, yanked and unsound crates
	@cargo +stable audit --deny yanked --deny unsound

clean: ## Remove the generated dist/ and target/ directories and stray PDFs
	@rm -rf dist target *.pdf
