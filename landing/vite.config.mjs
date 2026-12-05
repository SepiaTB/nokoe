// Download page (D45): developed locally, to be published on GitHub Pages once the
// repository is public. It uses the README screenshots as assets.
//
//   npm run landing          → http://localhost:4321
//   npm run landing:build    → landing/dist (static, ready for GitHub Pages)
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

const here = (path) => fileURLToPath(new URL(path, import.meta.url));

export default defineConfig({
  root: here("."),
  publicDir: here("../docs/images"),
  base: "./",
  server: { port: 4321, strictPort: true },
  build: { outDir: here("dist"), emptyOutDir: true },
});
