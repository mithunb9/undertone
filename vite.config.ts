import { defineConfig } from "vite";

export default defineConfig({
  root: "overlay",
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: { outDir: "../dist", emptyOutDir: true },
});
