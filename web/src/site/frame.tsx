import type { ReactNode } from "react"

import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { Logo } from "@/ports/logo"
import { ThemeButton } from "@/ports/theme"
import { GitHubLogo, XLogo } from "@/site/social-logos"

interface FrameProps {
  current: "home" | "changelog"
  children: ReactNode
}

/** The header and footer that every page of the website shares. */
export function Frame({ current, children }: FrameProps) {
  return (
    <div className="mx-auto flex max-w-4xl flex-col px-5 pt-4 pb-8">
      <header className="flex items-center justify-between">
        <HomeLink current={current === "home"} />
        <div className="flex items-center gap-4 max-[360px]:gap-2">
          <ChangelogLink current={current === "changelog"} />
          <GitHubLink />
          <ThemeButton />
        </div>
      </header>

      <main className="flex flex-col gap-16 pt-10 pb-16 sm:gap-24 sm:pt-16 sm:pb-24">
        {children}
      </main>

      <footer className="flex flex-wrap items-center justify-between gap-x-6 gap-y-4">
        <HomeLink current={current === "home"} />
        <nav aria-label="Porthog elsewhere" className="flex items-center gap-6">
          <SiteLink
            href="https://x.com/sutharjay0"
            label="@sutharjay0 on X"
            logo={<XLogo size={16} />}
          >
            @sutharjay0
          </SiteLink>
          <GitHubLink logo={<GitHubLogo size={16} />} />
        </nav>
        <p
          className={cn(
            typeClass("body"),
            "w-full text-pretty text-muted-foreground"
          )}
        >
          This website counts visits with Kobbe, without cookies. Porthog itself
          collects nothing.
        </p>
      </footer>
    </div>
  )
}

interface PageLinkProps {
  current: boolean
}

function HomeLink({ current }: PageLinkProps) {
  return (
    <a
      href="/"
      aria-label="Porthog home"
      aria-current={current ? "page" : undefined}
      className="relative after:absolute after:-inset-2"
    >
      <Logo />
    </a>
  )
}

function ChangelogLink({ current }: PageLinkProps) {
  return (
    <a
      href="/changelog"
      aria-current={current ? "page" : undefined}
      className={cn(
        typeClass("subtitle"),
        "relative underline-offset-4 after:absolute after:-inset-x-2 after:-inset-y-3 hover:underline"
      )}
    >
      Changelog
    </a>
  )
}

interface SiteLinkProps {
  href: string
  label: string
  logo?: ReactNode
  children: string
}

function SiteLink({ href, label, logo, children }: SiteLinkProps) {
  return (
    <a
      href={href}
      target="_blank"
      rel="noreferrer"
      aria-label={label}
      className={cn(
        typeClass("subtitle"),
        "group relative flex items-center gap-2 after:absolute after:-inset-x-2 after:-inset-y-3"
      )}
    >
      {logo}
      <span className="underline-offset-4 group-hover:underline">
        {children}
      </span>
    </a>
  )
}

function GitHubLink({ logo }: { logo?: ReactNode }) {
  return (
    <SiteLink
      href="https://github.com/sutharjay1/porthog"
      label="Porthog on GitHub"
      logo={logo}
    >
      GitHub
    </SiteLink>
  )
}
