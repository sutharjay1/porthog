import { fileURLToPath } from "node:url"
import { defineConfig } from "vite"

const here = (path: string) => fileURLToPath(new URL(path, import.meta.url))

// The CLI embeds these files by name, so the names carry no hash.
export default defineConfig({
  root: here("./src/ui"),
  publicDir: here("./src/ui/public"),
  resolve: { alias: { "@": here("./src") } },
  css: { postcss: here("./") },
  server: {
    proxy: { "/api": { target: "http://localhost:7678", changeOrigin: true } },
  },
  build: {
    outDir: here("../cli/ui"),
    emptyOutDir: true,
    modulePreload: { polyfill: false },
    assetsInlineLimit: 0,
    rollupOptions: {
      output: {
        codeSplitting: false,
        entryFileNames: "app.js",
        assetFileNames: (asset) =>
          asset.names[0]?.endsWith(".css") ? "app.css" : "[name][extname]",
      },
    },
  },
})
