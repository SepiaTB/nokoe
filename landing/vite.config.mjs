// Download page (D45): developed locally, to be published on GitHub Pages once the
// repository is public. Its assets are the app's screenshots in docs/images/, the same
// ones as the READMEs' (scripts/screenshots.mjs), so each language's page shows them in
// its language (docs/images/es/ and docs/images/ca/).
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
  build: {
    outDir: here("dist"),
    emptyOutDir: true,
    // English at the root, Spanish and Catalan in their folders (D68).
    rollupOptions: {
      input: { en: here("index.html"), es: here("es/index.html"), ca: here("ca/index.html") },
    },
  },
});
