import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import { resolve } from "node:path";

// Multi-page build: each Tauri window loads its own small HTML entry.
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: "127.0.0.1",
  },
  build: {
    target: "es2022",
    sourcemap: false,
    // Never inline assets as data: URIs into scripts; keeps CSP simple.
    assetsInlineLimit: 0,
    rollupOptions: {
      input: {
        settings: resolve(import.meta.dirname, "settings.html"),
        toast: resolve(import.meta.dirname, "toast.html"),
        quickInput: resolve(import.meta.dirname, "quick-input.html"),
        region: resolve(import.meta.dirname, "region.html"),
      },
    },
  },
});
