import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

// `npm run dev` asks for the data here: dev/ledger.py, or a pm-server.
export default defineConfig({
  plugins: [react()],
  server: { host: "127.0.0.1", port: 5173, proxy: { "/api": "http://127.0.0.1:8771" } },
  build: { chunkSizeWarningLimit: 900 },
  test: { environment: "jsdom", setupFiles: "src/test/setup.ts", testTimeout: 15_000, include: ["src/**/*.test.{ts,tsx}"] },
});
