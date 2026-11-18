import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
import { readImageDimensions } from "./image-size.ts";
import {
  type ImageDimensions,
  type SiteDataset,
  validateEducation,
  validateExperiences,
  validateProfile,
  validateSkills,
} from "./types.ts";

function readJsonFile(filePath: string): unknown {
  const raw = readFileSync(filePath, "utf8");
  return JSON.parse(raw) as unknown;
}

export function loadSiteDataset(rootDir: string, now: Date = new Date()): SiteDataset {
  const dataDir = path.join(rootDir, "data");
  const publicDir = path.join(rootDir, "public");

  const profile = validateProfile(readJsonFile(path.join(dataDir, "profile.json")));
  const experiences = validateExperiences(readJsonFile(path.join(dataDir, "experience.json")));
  const education = validateEducation(readJsonFile(path.join(dataDir, "education.json")));
  const skills = validateSkills(readJsonFile(path.join(dataDir, "skills.json")));

  const assetPaths = new Set<string>([
    profile.heroImage,
    ...experiences.map((e) => e.foto),
    ...skills.map((s) => s.image),
  ]);

  const imageDimensions = new Map<string, ImageDimensions>();
  for (const webPath of assetPaths) {
    const diskPath = path.join(publicDir, webPath.slice(1));
    if (!existsSync(diskPath)) {
      throw new Error(`Referenced image file does not exist on disk: ${diskPath}`);
    }
    imageDimensions.set(webPath, readImageDimensions(diskPath));
  }

  const buildDateIso = now.toISOString().slice(0, 10);
  const buildYear = now.getUTCFullYear();

  return {
    profile,
    experiences,
    education,
    skills,
    imageDimensions,
    buildDateIso,
    buildYear,
  };
}
