import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Tauri opens this dev server in its window; the port must match tauri.conf.json.
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 1430, strictPort: true, watch: { ignored: ["**/src-tauri/**", "**/Extensions/**", "**/Toolkits/**"] } },
  build: { target: "es2023", outDir: "dist", emptyOutDir: true },
});
