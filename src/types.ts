export interface ProfileData {
  readonly name: string;
  readonly honorificName: string;
  readonly greeting: string;
  readonly profession: string;
  readonly email: string;
  readonly domain: string;
  readonly siteUrl: string;
  readonly heroImage: string;
  readonly heroImageAlt: string;
  readonly cvPath: string;
  readonly cvDownloadLabel: string;
  readonly summaryWeb: string;
  readonly summaryCv: string;
  readonly seoTitle: string;
  readonly seoDescription: string;
  readonly ogDescription: string;
  readonly keywords: readonly string[];
}

export interface ExperienceItem {
  readonly id: number;
  readonly foto: string;
  readonly cargo: string;
  readonly descripcionWeb: string;
  readonly descripcionCv: string;
  readonly fechaInicio: string;
  readonly fechaFin: string;
  readonly institucion: string;
  readonly institucionCv: string;
  readonly region: string;
  readonly provincia: string;
  readonly distrito: string;
  readonly ubicacionCv: string;
  readonly software: readonly string[];
}

export interface EducationItem {
  readonly id: number;
  readonly institucion: string;
  readonly siglas: string;
  readonly ubicacion: string;
  readonly anio: string;
  readonly grado: string;
}

export interface SkillItem {
  readonly name: string;
  readonly image: string;
}

export interface ImageDimensions {
  readonly width: number;
  readonly height: number;
}

export interface SiteDataset {
  readonly profile: ProfileData;
  readonly experiences: readonly ExperienceItem[];
  readonly education: readonly EducationItem[];
  readonly skills: readonly SkillItem[];
  readonly imageDimensions: ReadonlyMap<string, ImageDimensions>;
  readonly buildDateIso: string;
  readonly buildYear: number;
}

const DMY_PATTERN = /^\d{2}-\d{2}-\d{4}$/;
const YEAR_PATTERN = /^\d{4}$/;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function requireNonEmptyString(obj: Record<string, unknown>, field: string, ctx: string): string {
  const val = obj[field];
  if (typeof val !== "string" || val.trim().length === 0) {
    throw new Error(`Invalid or empty string '${field}' in ${ctx}`);
  }
  return val;
}

function requireString(obj: Record<string, unknown>, field: string, ctx: string): string {
  const val = obj[field];
  if (typeof val !== "string") {
    throw new Error(`Invalid string '${field}' in ${ctx}`);
  }
  return val;
}

function requireStringArray(
  obj: Record<string, unknown>,
  field: string,
  ctx: string,
): readonly string[] {
  const val = obj[field];
  if (
    !Array.isArray(val) ||
    val.length === 0 ||
    !val.every((item): item is string => typeof item === "string" && item.trim().length > 0)
  ) {
    throw new Error(`Invalid non-empty string array '${field}' in ${ctx}`);
  }
  return val;
}

function requireLocalAssetPath(pathValue: string, field: string, ctx: string): string {
  if (!pathValue.startsWith("/") || pathValue.includes("..") || pathValue.startsWith("//")) {
    throw new Error(`Unsafe asset path '${pathValue}' for '${field}' in ${ctx}`);
  }
  return pathValue;
}

export function validateProfile(raw: unknown): ProfileData {
  if (!isRecord(raw)) {
    throw new Error("profile.json must be a JSON object");
  }
  const siteUrl = requireNonEmptyString(raw, "siteUrl", "profile.json");
  if (!siteUrl.startsWith("https://") || siteUrl.endsWith("/")) {
    throw new Error("profile.json 'siteUrl' must start with https:// and have no trailing slash");
  }

  return {
    name: requireNonEmptyString(raw, "name", "profile.json"),
    honorificName: requireNonEmptyString(raw, "honorificName", "profile.json"),
    greeting: requireNonEmptyString(raw, "greeting", "profile.json"),
    profession: requireNonEmptyString(raw, "profession", "profile.json"),
    email: requireNonEmptyString(raw, "email", "profile.json"),
    domain: requireNonEmptyString(raw, "domain", "profile.json"),
    siteUrl,
    heroImage: requireLocalAssetPath(
      requireNonEmptyString(raw, "heroImage", "profile.json"),
      "heroImage",
      "profile.json",
    ),
    heroImageAlt: requireNonEmptyString(raw, "heroImageAlt", "profile.json"),
    cvPath: requireLocalAssetPath(
      requireNonEmptyString(raw, "cvPath", "profile.json"),
      "cvPath",
      "profile.json",
    ),
    cvDownloadLabel: requireNonEmptyString(raw, "cvDownloadLabel", "profile.json"),
    summaryWeb: requireNonEmptyString(raw, "summaryWeb", "profile.json"),
    summaryCv: requireNonEmptyString(raw, "summaryCv", "profile.json"),
    seoTitle: requireNonEmptyString(raw, "seoTitle", "profile.json"),
    seoDescription: requireNonEmptyString(raw, "seoDescription", "profile.json"),
    ogDescription: requireNonEmptyString(raw, "ogDescription", "profile.json"),
    keywords: requireStringArray(raw, "keywords", "profile.json"),
  };
}

export function validateExperiences(raw: unknown): readonly ExperienceItem[] {
  if (!Array.isArray(raw) || raw.length === 0) {
    throw new Error("experience.json must be a non-empty array");
  }
  const seenIds = new Set<number>();

  return raw.map((entry, idx) => {
    const ctx = `experience.json[${idx}]`;
    if (!isRecord(entry)) {
      throw new Error(`${ctx} must be an object`);
    }
    const id = entry["id"];
    if (typeof id !== "number" || !Number.isInteger(id) || id <= 0) {
      throw new Error(`Invalid integer 'id' in ${ctx}`);
    }
    if (seenIds.has(id)) {
      throw new Error(`Duplicate id ${id} in ${ctx}`);
    }
    seenIds.add(id);

    const fechaInicio = requireNonEmptyString(entry, "fechaInicio", ctx);
    const fechaFin = requireNonEmptyString(entry, "fechaFin", ctx);
    if (!DMY_PATTERN.test(fechaInicio) || !DMY_PATTERN.test(fechaFin)) {
      throw new Error(`Dates must match DD-MM-YYYY in ${ctx}`);
    }

    return {
      id,
      foto: requireLocalAssetPath(requireNonEmptyString(entry, "foto", ctx), "foto", ctx),
      cargo: requireNonEmptyString(entry, "cargo", ctx),
      descripcionWeb: requireNonEmptyString(entry, "descripcionWeb", ctx),
      descripcionCv: requireNonEmptyString(entry, "descripcionCv", ctx),
      fechaInicio,
      fechaFin,
      institucion: requireNonEmptyString(entry, "institucion", ctx),
      institucionCv: requireNonEmptyString(entry, "institucionCv", ctx),
      region: requireNonEmptyString(entry, "region", ctx),
      provincia: requireNonEmptyString(entry, "provincia", ctx),
      distrito: requireString(entry, "distrito", ctx),
      ubicacionCv: requireNonEmptyString(entry, "ubicacionCv", ctx),
      software: requireStringArray(entry, "software", ctx),
    };
  });
}

export function validateEducation(raw: unknown): readonly EducationItem[] {
  if (!Array.isArray(raw) || raw.length === 0) {
    throw new Error("education.json must be a non-empty array");
  }
  return raw.map((entry, idx) => {
    const ctx = `education.json[${idx}]`;
    if (!isRecord(entry)) {
      throw new Error(`${ctx} must be an object`);
    }
    const id = entry["id"];
    if (typeof id !== "number" || !Number.isInteger(id) || id <= 0) {
      throw new Error(`Invalid integer 'id' in ${ctx}`);
    }
    const anio = requireNonEmptyString(entry, "anio", ctx);
    if (!YEAR_PATTERN.test(anio)) {
      throw new Error(`Invalid 4-digit 'anio' in ${ctx}`);
    }
    return {
      id,
      institucion: requireNonEmptyString(entry, "institucion", ctx),
      siglas: requireNonEmptyString(entry, "siglas", ctx),
      ubicacion: requireNonEmptyString(entry, "ubicacion", ctx),
      anio,
      grado: requireNonEmptyString(entry, "grado", ctx),
    };
  });
}

export function validateSkills(raw: unknown): readonly SkillItem[] {
  if (!Array.isArray(raw) || raw.length === 0) {
    throw new Error("skills.json must be a non-empty array");
  }
  return raw.map((entry, idx) => {
    const ctx = `skills.json[${idx}]`;
    if (!isRecord(entry)) {
      throw new Error(`${ctx} must be an object`);
    }
    return {
      name: requireNonEmptyString(entry, "name", ctx),
      image: requireLocalAssetPath(requireNonEmptyString(entry, "image", ctx), "image", ctx),
    };
  });
}
