import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync } from "node:fs";
import path from "node:path";
import type { Plugin } from "vite";
import { loadSiteDataset } from "./dataset.ts";
import {
  renderIndexHtml,
  renderNotFoundHtml,
  renderRobotsTxt,
  renderSitemapXml,
} from "./template.ts";

export function prerenderSeoPlugin(rootDir: string): Plugin {
  return {
    name: "dianecenteno-prerender-seo",

    configureServer(server) {
      const dataDir = path.join(rootDir, "data");
      const cvDir = path.join(rootDir, "cv");
      server.watcher.add([dataDir, cvDir]);
      server.watcher.on("change", (changedFile) => {
        if (changedFile.startsWith(dataDir)) {
          server.ws.send({ type: "full-reload" });
        }
      });

      // Serve live-compiled Typst CV at /cv/cv.pdf during `pnpm dev` without polluting public/
      server.middlewares.use("/cv/cv.pdf", (_req, res, next) => {
        try {
          const outDir = path.join(rootDir, "dist", "cv");
          const outPdf = path.join(outDir, "cv.pdf");
          mkdirSync(outDir, { recursive: true });
          execFileSync(
            "typst",
            [
              "compile",
              "--root",
              rootDir,
              path.join(cvDir, "main.typ"),
              outPdf,
              "--font-path",
              path.join(rootDir, "fonts"),
              "--ignore-system-fonts",
            ],
            { stdio: "pipe" },
          );
          const pdfBytes = readFileSync(outPdf);
          res.statusCode = 200;
          res.setHeader("Content-Type", "application/pdf");
          res.setHeader("Content-Length", pdfBytes.length);
          res.end(pdfBytes);
        } catch (err) {
          next(err);
        }
      });
    },

    transformIndexHtml: {
      order: "pre",
      handler(_html, ctx) {
        const dataset = loadSiteDataset(rootDir);
        const filename = path.basename(ctx.filename);
        if (filename === "404.html") {
          return renderNotFoundHtml(dataset);
        }
        return renderIndexHtml(dataset);
      },
    },

    generateBundle() {
      const dataset = loadSiteDataset(rootDir);
      this.emitFile({
        type: "asset",
        fileName: "sitemap.xml",
        source: renderSitemapXml(dataset),
      });
      this.emitFile({
        type: "asset",
        fileName: "robots.txt",
        source: renderRobotsTxt(dataset),
      });
    },
  };
}
