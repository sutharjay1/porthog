import source from "../../../CHANGELOG.md?raw"

export interface Release {
  version: string
  title: string
  /** Year, month and day, as in 2026-12-31. */
  date: string
  blocks: Block[]
}

/** A paragraph, or the items of a list. Both hold inline Markdown. */
export type Block = string | string[]

function oneLine(text: string) {
  return text.trim().replace(/\s+/g, " ")
}

function parseBlock(text: string): Block {
  if (!text.startsWith("- ")) return oneLine(text)
  return text.slice(2).split("\n- ").map(oneLine)
}

/** Reads CHANGELOG.md. A mistake in the file stops the build. */
function parseRelease(section: string): Release {
  const [heading, date, ...blocks] = section.trim().split(/\n{2,}/)
  const [, version, title] = /^(\d+\.\d+\.\d+): (.+)$/.exec(heading) ?? []
  if (!version)
    throw new Error(`CHANGELOG.md: write "## 1.2.3: Title", not "${heading}"`)
  if (!/^\d{4}-\d{2}-\d{2}$/.test(date) || Number.isNaN(Date.parse(date)))
    throw new Error(`CHANGELOG.md: ${version} needs a date such as 2026-12-31`)
  if (blocks.length === 0)
    throw new Error(`CHANGELOG.md: ${version} does not say what changed`)
  return { version, title, date, blocks: blocks.map(parseBlock) }
}

export const releases = source.split(/^## /m).slice(1).map(parseRelease)
