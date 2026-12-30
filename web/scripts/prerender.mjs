// Puts the finished markup into dist/index.html, so the page reads without
// JavaScript and search engines see its text.
import { readFile, rm, writeFile } from "node:fs/promises"

const at = (path) => new URL(`../${path}`, import.meta.url)
const { html } = await import(at("dist-server/server.js"))
const page = await readFile(at("dist/index.html"), "utf8")
const empty = '<div id="root"></div>'
if (!page.includes(empty)) throw new Error("dist/index.html has no empty root")
await writeFile(
  at("dist/index.html"),
  page.replace(empty, () => `<div id="root">${html}</div>`)
)
await rm(at("dist-server"), { recursive: true })
