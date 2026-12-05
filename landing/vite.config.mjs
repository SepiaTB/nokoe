// Página de descarga (D45): se desarrolla en local y se publicará en GitHub Pages
// cuando el repositorio sea público. Usa las capturas del README como recursos.
//
//   npm run landing          → http://localhost:4321
//   npm run landing:build    → landing/dist (estático, listo para GitHub Pages)
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

const here = (path) => fileURLToPath(new URL(path, import.meta.url));

export default defineConfig({
  root: here("."),
  publicDir: here("../docs/imagenes"),
  base: "./",
  server: { port: 4321, strictPort: true },
  build: { outDir: here("dist"), emptyOutDir: true },
});
