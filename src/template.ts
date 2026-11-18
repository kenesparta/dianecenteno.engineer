import { formatSpanishDateRange } from "./date.ts";
import {
  ICON_ARROW_LEFT,
  ICON_BUILDING,
  ICON_CALENDAR,
  ICON_CLOUD_DOWNLOAD,
  ICON_GEO,
  ICON_GRADUATION,
} from "./icons.ts";
import type { ExperienceItem, ImageDimensions, SiteDataset } from "./types.ts";

export function escapeHtml(text: string): string {
  return text
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

function getImageAttrs(
  imagePath: string,
  dimensionsMap: ReadonlyMap<string, ImageDimensions>,
): string {
  const dims = dimensionsMap.get(imagePath);
  if (!dims) {
    throw new Error(`Missing image dimensions for '${imagePath}'`);
  }
  return `src="${escapeHtml(imagePath)}" width="${dims.width}" height="${dims.height}"`;
}

function formatLocation(exp: ExperienceItem): string {
  return exp.distrito.length > 0
    ? `${exp.distrito} - ${exp.provincia} - ${exp.region}`
    : `${exp.provincia} - ${exp.region}`;
}

function buildPersonJsonLd(dataset: SiteDataset): string {
  const { profile, education, skills } = dataset;
  const schema = {
    "@context": "https://schema.org",
    "@type": "Person",
    name: profile.name,
    honorificPrefix: "Ing.",
    jobTitle: profile.profession,
    description: profile.seoDescription,
    url: `${profile.siteUrl}/`,
    image: `${profile.siteUrl}${profile.heroImage}`,
    alumniOf: [
      {
        "@type": "CollegeOrUniversity",
        name: education[0]?.institucion ?? "Universidad Nacional de San Cristóbal de Huamanga",
        address: {
          "@type": "PostalAddress",
          addressLocality: "Ayacucho",
          addressCountry: "PE",
        },
      },
    ],
    hasCredential: education.map((ed) => ({
      "@type": "EducationalOccupationalCredential",
      name: ed.grado,
      dateCreated: ed.anio,
    })),
    knowsAbout: [
      ...profile.keywords,
      ...skills.map((s) => s.name),
    ],
  };

  // Escape `<` inside JSON-LD to prevent `</script>` breakout.
  return JSON.stringify(schema).replaceAll("<", "\\u003c");
}

function renderExperienceCard(
  exp: ExperienceItem,
  dimensionsMap: ReadonlyMap<string, ImageDimensions>,
): string {
  const dateRange = formatSpanishDateRange(exp.fechaInicio, exp.fechaFin);
  const location = formatLocation(exp);
  const alt = `${exp.cargo} en ${exp.institucion} (${location})`;
  const imgAttrs = getImageAttrs(exp.foto, dimensionsMap);

  return `          <article class="experience-card">
            <img ${imgAttrs} class="experience-card-image" alt="${escapeHtml(alt)}" loading="lazy" decoding="async">
            <div class="experience-card-body">
              <h3 class="experience-card-title">${escapeHtml(exp.cargo)}</h3>
              <p class="experience-card-institution">
                ${ICON_BUILDING}
                <span>${escapeHtml(exp.institucion)}</span>
              </p>
              <p class="experience-card-text">${escapeHtml(exp.descripcionWeb)}</p>
            </div>
            <footer class="experience-card-footer">
              <div class="meta-line">
                ${ICON_CALENDAR}
                <span><time datetime="${escapeHtml(dateRange.startIso)}">${escapeHtml(dateRange.label)}</time></span>
              </div>
              <div class="meta-line">
                ${ICON_GEO}
                <span>${escapeHtml(location)}</span>
              </div>
            </footer>
          </article>`;
}

export function renderIndexHtml(dataset: SiteDataset): string {
  const { profile, experiences, education, skills, imageDimensions, buildYear } = dataset;
  const sortedExperiences = [...experiences].sort((a, b) => b.id - a.id);
  const sortedEducation = [...education].sort((a, b) => b.id - a.id);

  const heroDims = imageDimensions.get(profile.heroImage);
  if (!heroDims) {
    throw new Error(`Missing hero image dimensions for '${profile.heroImage}'`);
  }

  const canonicalUrl = `${profile.siteUrl}/`;
  const ogImageUrl = `${profile.siteUrl}${profile.heroImage}`;
  const jsonLd = buildPersonJsonLd(dataset);

  const experiencesHtml = sortedExperiences
    .map((exp) => renderExperienceCard(exp, imageDimensions))
    .join("\n");

  const educationHtml = sortedEducation
    .map(
      (ed) => `          <article class="education-card">
            <h3 class="education-degree">${escapeHtml(ed.grado)}</h3>
            <p class="education-school">
              ${ICON_GRADUATION}
              <span>${escapeHtml(ed.institucion)} (${escapeHtml(ed.siglas)})</span>
            </p>
            <p class="education-meta">${escapeHtml(ed.ubicacion)} · <time datetime="${escapeHtml(ed.anio)}">${escapeHtml(ed.anio)}</time></p>
          </article>`,
    )
    .join("\n");

  const skillsHtml = skills
    .map((skill) => {
      const imgAttrs = getImageAttrs(skill.image, imageDimensions);
      return `          <div class="skill-tile">
            <img ${imgAttrs} alt="${escapeHtml(skill.name)}" title="${escapeHtml(skill.name)}" loading="lazy" decoding="async">
          </div>`;
    })
    .join("\n");

  return `<!DOCTYPE html>
<html lang="es-PE">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>${escapeHtml(profile.seoTitle)}</title>
  <meta name="description" content="${escapeHtml(profile.seoDescription)}">
  <meta name="keywords" content="${escapeHtml(profile.keywords.join(", "))}">
  <meta name="author" content="${escapeHtml(profile.name)}">
  <meta name="robots" content="index,follow,max-image-preview:large,max-snippet:-1">
  <meta name="theme-color" content="#126a36">
  <link rel="canonical" href="${escapeHtml(canonicalUrl)}">

  <meta property="og:locale" content="es_PE">
  <meta property="og:type" content="profile">
  <meta property="og:url" content="${escapeHtml(canonicalUrl)}">
  <meta property="og:site_name" content="${escapeHtml(profile.name)}">
  <meta property="og:title" content="${escapeHtml(`${profile.name} — ${profile.profession}`)}">
  <meta property="og:description" content="${escapeHtml(profile.ogDescription)}">
  <meta property="og:image" content="${escapeHtml(ogImageUrl)}">
  <meta property="og:image:width" content="${heroDims.width}">
  <meta property="og:image:height" content="${heroDims.height}">
  <meta property="og:image:alt" content="${escapeHtml(profile.heroImageAlt)}">

  <meta name="twitter:card" content="summary_large_image">
  <meta name="twitter:title" content="${escapeHtml(`${profile.name} — ${profile.profession}`)}">
  <meta name="twitter:description" content="${escapeHtml(profile.ogDescription)}">
  <meta name="twitter:image" content="${escapeHtml(ogImageUrl)}">
  <meta name="twitter:image:alt" content="${escapeHtml(profile.heroImageAlt)}">

  <link rel="stylesheet" href="/src/styles/theme.css">
  <script type="application/ld+json">${jsonLd}</script>
</head>
<body>
  <a class="skip-link" href="#contenido">Saltar al contenido principal</a>

  <header class="hero">
    <div class="container hero-grid">
      <div>
        <p class="hero-greeting">${escapeHtml(profile.greeting)}</p>
        <h1 class="hero-profession">${escapeHtml(profile.profession)}</h1>
        <p class="hero-description">${escapeHtml(profile.summaryWeb)}</p>
        <div class="hero-actions">
          <a class="button-cv" href="${escapeHtml(profile.cvPath)}" target="_blank" rel="noopener noreferrer">
            ${ICON_CLOUD_DOWNLOAD}
            <span>${escapeHtml(profile.cvDownloadLabel)}</span>
          </a>
        </div>
      </div>
      <div class="hero-portrait-wrap">
        <img
          src="${escapeHtml(profile.heroImage)}"
          width="${heroDims.width}"
          height="${heroDims.height}"
          alt="${escapeHtml(profile.heroImageAlt)}"
          class="hero-portrait"
          fetchpriority="high"
          decoding="async"
        >
      </div>
    </div>
  </header>

  <main id="contenido">
    <section class="section" id="experiencia" aria-labelledby="heading-experiencia">
      <div class="container">
        <div class="section-header">
          <h2 class="section-title" id="heading-experiencia">Mi Experiencia</h2>
          <div class="section-rule" aria-hidden="true"></div>
        </div>
        <div class="experience-grid">
${experiencesHtml}
        </div>
      </div>
    </section>

    <section class="section" id="educacion" aria-labelledby="heading-educacion">
      <div class="container">
        <div class="section-header">
          <h2 class="section-title" id="heading-educacion">Educación</h2>
          <div class="section-rule" aria-hidden="true"></div>
        </div>
        <div class="education-grid">
${educationHtml}
        </div>
      </div>
    </section>

    <section class="section" id="tecnologias" aria-labelledby="heading-tecnologias">
      <div class="container">
        <div class="section-header">
          <h2 class="section-title" id="heading-tecnologias">Tecnologías</h2>
          <div class="section-rule" aria-hidden="true"></div>
        </div>
        <div class="skills-grid">
${skillsHtml}
        </div>
      </div>
    </section>
  </main>

  <footer class="site-footer">
    <div class="container">
      © ${buildYear} — ${escapeHtml(profile.honorificName)}
    </div>
  </footer>
</body>
</html>
`;
}

export function renderNotFoundHtml(dataset: SiteDataset): string {
  const { profile, buildYear } = dataset;
  return `<!DOCTYPE html>
<html lang="es-PE">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Página no encontrada — ${escapeHtml(profile.name)}</title>
  <meta name="robots" content="noindex,nofollow">
  <meta name="theme-color" content="#126a36">
  <link rel="stylesheet" href="/src/styles/theme.css">
</head>
<body>
  <main class="not-found-wrap">
    <div class="not-found-card">
      <p class="not-found-code">404</p>
      <h1 class="not-found-title">Página no encontrada</h1>
      <p class="not-found-text">La dirección que buscas no existe o fue movida.</p>
      <a class="button-cv" href="/">
        ${ICON_ARROW_LEFT}
        <span>Volver al inicio</span>
      </a>
    </div>
  </main>
  <footer class="site-footer">
    <div class="container">
      © ${buildYear} — ${escapeHtml(profile.honorificName)}
    </div>
  </footer>
</body>
</html>
`;
}

export function renderSitemapXml(dataset: SiteDataset): string {
  const { profile, buildDateIso } = dataset;
  return `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
  <url>
    <loc>${escapeHtml(profile.siteUrl)}/</loc>
    <lastmod>${escapeHtml(buildDateIso)}</lastmod>
    <changefreq>monthly</changefreq>
    <priority>1.0</priority>
  </url>
  <url>
    <loc>${escapeHtml(profile.siteUrl)}${escapeHtml(profile.cvPath)}</loc>
    <lastmod>${escapeHtml(buildDateIso)}</lastmod>
    <changefreq>monthly</changefreq>
    <priority>0.8</priority>
  </url>
</urlset>
`;
}

export function renderRobotsTxt(dataset: SiteDataset): string {
  return `User-agent: *
Allow: /

Sitemap: ${dataset.profile.siteUrl}/sitemap.xml
`;
}
