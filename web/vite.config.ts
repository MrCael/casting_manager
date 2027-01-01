import { fileURLToPath, URL } from "node:url";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import type { PluginOption } from "vite";
import wasmPlugin from "vite-plugin-wasm";
import { defineConfig } from "vitest/config";

// vite-plugin-wasm's types describe a CommonJS module, so under "nodenext" TypeScript
// thinks the default import is `{ default: fn }`. At runtime its ESM entry
// (exports/import.mjs) exports the function itself. The cast fixes the types only.
const wasm = wasmPlugin as unknown as () => PluginOption;

// https://vite.dev/config/
export default defineConfig({
    base: "/casting_manager/",
    plugins: [react(), tailwindcss(), wasm()],

    // The default format, "iife", can't load the WASM module (it uses top-level await)
    worker: {
        format: "es",
    },

    // Keep Vitest out of e2e/, which belongs to Playwright
    test: {
        include: ["src/**/*.test.{ts,tsx}"],
    },
    resolve: {
        alias: {
            "@": fileURLToPath(new URL("./src", import.meta.url)),
            // wasm-pack output; build it first with `pnpm build:wasm`
            "@solver": fileURLToPath(new URL("../solver/pkg/solver.js", import.meta.url)),
        },
    },
});
