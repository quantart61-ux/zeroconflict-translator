import { defineConfig } from "vitest/config";
import react from "@vitejs/plugin-react";

// Frontend unit tests: React components in a simulated DOM (jsdom), with the
// Tauri bridge replaced by test doubles. No network, no real windows.
export default defineConfig({
  plugins: [react()],
  test: {
    environment: "jsdom",
    include: ["src/**/*.test.{ts,tsx}"],
    restoreMocks: true,
  },
});
