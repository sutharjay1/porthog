import type { ReactNode } from "react"

import { fontWeights } from "@/lib/font-weight"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { InstallCommand } from "@/site/copy-install"
import { Frame } from "@/site/frame"
import { releases, type Block, type Release } from "@/site/releases"

// In UTC, so the server and every visitor print the same day.
const day = new Intl.DateTimeFormat("en-US", {
  dateStyle: "medium",
  timeZone: "UTC",
})

export function Changelog() {
  return (
    <Frame current="changelog">
      <section className="flex flex-col items-center gap-8 text-center">
        <div className="flex flex-col gap-3">
          <h1
            className="text-[length:clamp(2.25rem,6vw,3.25rem)] leading-[1.06]"
            style={{ fontVariationSettings: fontWeights.semibold }}
          >
            Changelog
          </h1>
          <p className={cn(typeClass("title"), "text-muted-foreground")}>
            New in Porthog, newest first.
          </p>
        </div>
        <div className="flex w-full max-w-xl flex-col gap-3">
          <div className="text-left">
            <InstallCommand />
          </div>
          <p className={cn(typeClass("body"), "text-muted-foreground")}>
            Already have Porthog? Run this again to update it.
          </p>
        </div>
      </section>
      <div className="flex flex-col gap-12 sm:gap-20">
        {releases.map((release) => (
          <ReleaseEntry key={release.version} release={release} />
        ))}
      </div>
    </Frame>
  )
}

function ReleaseEntry({ release }: { release: Release }) {
  const { version, title, date, blocks } = release
  const id = `v${version}`
  return (
    <article
      id={id}
      aria-labelledby={`${id}-title`}
      className="grid scroll-mt-8 gap-3 md:grid-cols-[9rem_minmax(0,1fr)] md:gap-10"
    >
      <div>
        <p
          className={cn(
            typeClass("body"),
            "flex gap-3 font-mono md:sticky md:top-8 md:flex-col md:gap-1 md:pt-1.5"
          )}
        >
          <span>{version}</span>
          <time dateTime={date} className="text-muted-foreground">
            {day.format(new Date(date))}
          </time>
        </p>
      </div>
      <div className="flex max-w-[40rem] min-w-0 flex-col gap-4">
        <h2
          id={`${id}-title`}
          className={cn(typeClass("display"), "text-balance")}
          style={{ fontVariationSettings: fontWeights.semibold }}
        >
          <a href={`#${id}`} className="underline-offset-4 hover:underline">
            {title}
          </a>
        </h2>
        {blocks.map((block, index) => (
          <BlockView key={index} block={block} />
        ))}
      </div>
    </article>
  )
}

function BlockView({ block }: { block: Block }) {
  const text = cn(
    typeClass("title"),
    "text-pretty wrap-anywhere text-muted-foreground"
  )
  if (typeof block === "string") return <p className={text}>{inline(block)}</p>
  return (
    <ul className={cn(text, "flex list-disc flex-col gap-2 pl-5")}>
      {block.map((item) => (
        <li key={item}>{inline(item)}</li>
      ))}
    </ul>
  )
}

const marks = /(`[^`]+`|\*\*[^*]+\*\*|\[[^\]]+\]\([^)]+\))/

/** Code, bold and links: the Markdown that CHANGELOG.md uses in a line. */
function inline(text: string): ReactNode[] {
  return text.split(marks).map((part, index) => {
    if (part.startsWith("`"))
      return (
        <code
          key={index}
          className="rounded-sm bg-active px-1 py-0.5 font-mono text-[0.875em] text-foreground"
        >
          {part.slice(1, -1)}
        </code>
      )
    if (part.startsWith("**"))
      return (
        <strong
          key={index}
          className="font-normal text-foreground"
          style={{ fontVariationSettings: fontWeights.semibold }}
        >
          {part.slice(2, -2)}
        </strong>
      )
    const link = /^\[(.+)\]\((.+)\)$/.exec(part)
    if (link)
      return (
        <a
          key={index}
          href={link[2]}
          className="text-foreground underline underline-offset-4"
        >
          {link[1]}
        </a>
      )
    return part
  })
}
