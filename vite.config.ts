import path from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";
import { prerenderSeoPlugin } from "./src/seo-plugin.ts";

const rootDir = path.dirname(fileURLToPath(import.meta.url));

export default defineConfig({
  plugins: [prerenderSeoPlugin(rootDir)],
  publicDir: "public",
  build: {
    outDir: "dist",
    emptyOutDir: true,
    assetsInlineLimit: 0,
    modulePreload: false,
    rollupOptions: {
      input: {
        main: path.resolve(rootDir, "index.html"),
        notFound: path.resolve(rootDir, "404.html"),
      },
    },
  },
});
