import assert from "node:assert/strict";
import path from "node:path";
import { describe, it } from "node:test";
import { fileURLToPath } from "node:url";
import { loadSiteDataset } from "../dataset.ts";
import {
  escapeHtml,
  renderIndexHtml,
  renderNotFoundHtml,
  renderRobotsTxt,
  renderSitemapXml,
} from "../template.ts";

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

describe("dataset & static SEO HTML templates", () => {
  it("loads all 23 experiences, 2 education entries, 10 skills, and 34 image dimensions", () => {
    const dataset = loadSiteDataset(rootDir, new Date("2026-11-17T12:00:00Z"));
    assert.equal(dataset.experiences.length, 23);
    assert.equal(dataset.education.length, 2);
    assert.equal(dataset.skills.length, 10);
    assert.equal(dataset.imageDimensions.size, 34);

    for (const [assetPath, dims] of dataset.imageDimensions) {
      assert.ok(dims.width > 0, `width > 0 for ${assetPath}`);
      assert.ok(dims.height > 0, `height > 0 for ${assetPath}`);
    }
  });

  it("pre-renders complete SEO HTML with zero inline styles, zero scripts, and zero third-party CDNs", () => {
    const dataset = loadSiteDataset(rootDir, new Date("2026-11-17T12:00:00Z"));
    const html = renderIndexHtml(dataset);

    // Core SEO landmarks & metadata
    assert.match(html, /<html lang="es-PE">/);
    assert.match(html, /<link rel="canonical" href="https:\/\/dianecenteno\.engineer\/">/);
    assert.match(html, /<meta property="og:image" content="https:\/\/dianecenteno\.engineer\/img\/susan\.jpg">/);
    assert.match(html, /<script type="application\/ld\+json">/);
    assert.match(html, /"@type":"Person"/);
    assert.match(html, /<h1 class="hero-profession">Ingeniera Agrónoma<\/h1>/);

    // All 23 experience cards & both UNSCH degrees exist statically in HTML
    const articleMatches = html.match(/<article class="experience-card">/g) ?? [];
    assert.equal(articleMatches.length, 23);
    assert.match(html, /Maestría en Ciencias Económicas/);
    assert.match(html, /Municipalidad Distrital de Llochegua/);
    assert.match(html, /Vivero Frutícola Topara/);

    // Strict CSP compatibility: no inline style="" attributes, no executable <script src=...>, no external CDNs
    assert.doesNotMatch(html, /\sstyle=/i);
    assert.doesNotMatch(html, /cdn\.jsdelivr\.net/i);
    assert.doesNotMatch(html, /fonts\.googleapis\.com/i);
    assert.doesNotMatch(html, /fonts\.gstatic\.com/i);
    assert.doesNotMatch(html, /<script(?![^>]*type="application\/ld\+json")/i);
  });

  it("escapes HTML special characters against XSS", () => {
    assert.equal(
      escapeHtml(`<img src=x onerror="alert('xss')">&`),
      `&lt;img src=x onerror=&quot;alert(&#39;xss&#39;)&quot;&gt;&amp;`,
    );
  });

  it("renders valid 404.html, sitemap.xml, and robots.txt", () => {
    const dataset = loadSiteDataset(rootDir, new Date("2026-11-17T12:00:00Z"));
    const notFound = renderNotFoundHtml(dataset);
    assert.match(notFound, /<meta name="robots" content="noindex,nofollow">/);
    assert.doesNotMatch(notFound, /\sstyle=/i);

    const sitemap = renderSitemapXml(dataset);
    assert.match(sitemap, /<loc>https:\/\/dianecenteno\.engineer\/<\/loc>/);
    assert.match(sitemap, /<loc>https:\/\/dianecenteno\.engineer\/cv\/cv\.pdf<\/loc>/);

    const robots = renderRobotsTxt(dataset);
    assert.match(robots, /Sitemap: https:\/\/dianecenteno\.engineer\/sitemap\.xml/);
  });
});
