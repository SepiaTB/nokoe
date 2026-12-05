import { defineConfig } from "vitest/config";
import react from "@vitejs/plugin-react";

// UI component tests (see docs/development.md → Tests).
export default defineConfig({
  plugins: [react()],
  test: {
    environment: "jsdom",
    setupFiles: ["./src/test/setup.ts"],
    include: ["src/**/*.test.{ts,tsx}"],
  },
});
