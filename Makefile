.PHONY: help dev build build/web build/cv preview typecheck test check clean

help: ## Show available targets
	@awk 'BEGIN { FS = ":.*## ?" } /^[a-zA-Z0-9\/_-]+:.*##/ { printf "%-16s%s\n", $$1, $$2 }' $(MAKEFILE_LIST)

dev: ## Start local Vite dev server (compiles /cv/cv.pdf on demand)
	@pnpm run dev

build/web: ## Build static pre-rendered SEO site into dist/
	@pnpm run build

build/cv: ## Compile Typst CV into dist/cv/cv.pdf (deterministic bundled fonts)
	@mkdir -p dist/cv
	@typst compile --root . cv/main.typ dist/cv/cv.pdf --font-path fonts --ignore-system-fonts

build: build/web build/cv ## Build both the static SEO website and dist/cv/cv.pdf

preview: build ## Preview the production dist/ bundle locally
	@pnpm run preview

typecheck: ## Run strict TypeScript typecheck (tsc --noEmit)
	@pnpm run typecheck

test: ## Run unit, schema, and SEO tests (node:test)
	@pnpm test

check: typecheck test build ## Full local CI check (types + tests + web + Typst CV)

clean: ## Remove generated dist/ directory and stray PDFs
	@rm -rf dist *.pdf
