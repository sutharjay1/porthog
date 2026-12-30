// Puts the finished markup into the pages in dist, so they read without
// JavaScript and search engines see their text.
import { readFile, rm, writeFile } from "node:fs/promises"

const at = (path) => new URL(`../${path}`, import.meta.url)
const { pages, releases } = await import(at("dist-server/server.js"))

// Every release needs an entry, so this stops a deploy without one.
const cargo = await readFile(at("../cli/Cargo.toml"), "utf8")
const version = /^version = "(.+)"$/m.exec(cargo)[1]
if (releases[0]?.version !== version)
  throw new Error(`CHANGELOG.md must start with an entry for ${version}`)

const empty = '<div id="root"></div>'
for (const [name, html] of Object.entries(pages)) {
  const file = at(`dist/${name}`)
  const page = await readFile(file, "utf8")
  if (!page.includes(empty)) throw new Error(`dist/${name} has no empty root`)
  await writeFile(
    file,
    page.replace(empty, () => `<div id="root">${html}</div>`)
  )
}
await rm(at("dist-server"), { recursive: true })
