import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

// `npm run dev` asks for the data here: dev/ledger.py, or a pm-server.
export default defineConfig({
  plugins: [react()],
  // `/api/lsp` is a WebSocket: the dev proxy also carries it.
  server: { host: "127.0.0.1", port: 5173, proxy: { "/api": { target: "http://127.0.0.1:8771", ws: true } } },
  // The lazy Monaco chunk `editor-*.js` is 3,285.45 kB (839.60 kB gzip), the screens build with monaco-editor 0.58.0 (DESIGN.md 9.14, 10.1; selfcheck/T1445-logs/web-build.log).
  build: { chunkSizeWarningLimit: 4000 },
  test: { environment: "jsdom", setupFiles: "src/test/setup.ts", testTimeout: 15_000, include: ["src/**/*.test.{ts,tsx}"] },
});
