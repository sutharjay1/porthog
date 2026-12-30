import { fileURLToPath } from "node:url"
import { defineConfig } from "vite"

// The token is public: it only lets the page count its own visits.
const tracker = {
  name: "kobbe-tracker",
  // Leaves out the development server, so work on the page is not counted.
  apply: "build" as const,
  transformIndexHtml: () => [
    {
      tag: "script",
      attrs: {
        defer: true,
        src: "https://app.kobbe.io/tracker.js",
        "data-token": "d54c2ec3.h4j-zFxOXnGNZMjwCGtEeXGszu7TNrOZ",
        "data-campaigns": "true",
      },
      injectTo: "head" as const,
    },
  ],
}

export default defineConfig({
  plugins: [tracker],
  resolve: {
    alias: { "@": fileURLToPath(new URL("./src", import.meta.url)) },
  },
  // The changelog page reads CHANGELOG.md from the folder above.
  server: { fs: { allow: [".."] } },
  build: {
    // Not "assets": some browsers may still hold broken copies from that path.
    assetsDir: "static",
    rollupOptions: { input: ["index.html", "changelog.html"] },
  },
  // The prerender step runs the page in Node, where these need bundling.
  ssr: { noExternal: true },
})
