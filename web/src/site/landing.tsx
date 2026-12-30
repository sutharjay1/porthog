import { useState, type ReactNode } from "react"

import {
  Card,
  CardDescription,
  CardGroup,
  CardHeader,
  CardMedia,
  CardTitle,
} from "@/components/ui/card"
import { fontWeights } from "@/lib/font-weight"
import { useShape } from "@/lib/shape-context"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { icons } from "@/ports/icons"
import { Logo } from "@/ports/logo"
import { PortsView } from "@/ports/ports-view"
import { ThemeButton } from "@/ports/theme"
import { CopyInstall, InstallCommand } from "@/site/copy-install"
import { PortBlocks } from "@/site/port-blocks"
import { sample } from "@/site/sample"
import { terminalDetails, terminalTable } from "@/site/terminal"
import { GitHubLogo, XLogo } from "@/site/social-logos"

export function Landing() {
  return (
    <div className="mx-auto flex max-w-4xl flex-col px-5 pt-4 pb-8">
      <header className="flex items-center justify-between">
        <Logo />
        <div className="flex items-center gap-4">
          <GitHubLink />
          <ThemeButton />
        </div>
      </header>

      <main className="flex flex-col gap-16 pt-10 pb-16 sm:gap-24 sm:pt-16 sm:pb-24">
        <Hero />
        <Questions />
        <Install />
      </main>

      <footer className="flex flex-wrap items-center justify-between gap-x-6 gap-y-4">
        <Logo />
        <nav aria-label="Porthog elsewhere" className="flex items-center gap-6">
          <SiteLink
            href="https://x.com/sutharjay0"
            label="@sutharjay0 on X"
            logo={<XLogo size={16} />}
          >
            @sutharjay0
          </SiteLink>
          <GitHubLink />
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

interface SiteLinkProps {
  href: string
  label: string
  logo: ReactNode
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

function GitHubLink() {
  return (
    <SiteLink
      href="https://github.com/sutharjay1/porthog"
      label="Porthog on GitHub"
      logo={<GitHubLogo size={16} />}
    >
      GitHub
    </SiteLink>
  )
}

function Hero() {
  return (
    <section className="grid items-center gap-10 md:grid-cols-2">
      <div className="flex flex-col items-start gap-5">
        <h1
          className="text-[length:clamp(2.25rem,6vw,3.25rem)] leading-[1.06] text-balance"
          style={{ fontVariationSettings: fontWeights.semibold }}
        >
          Find the dev server hogging your Mac
        </h1>
        <p
          className={cn(
            typeClass("title"),
            "max-w-[40ch] text-pretty text-muted-foreground"
          )}
        >
          Porthog is a Mac command that shows every localhost port, what runs on
          it and how much memory it takes.
        </p>
        <CopyInstall />
      </div>
      <figure className="flex flex-col gap-3">
        <div className="h-80 sm:h-96">
          <PortBlocks processes={sample.processes} />
        </div>
        <figcaption className={cn(typeClass("body"), "text-muted-foreground")}>
          An example Mac. The bigger the block, the more memory it takes.
        </figcaption>
      </figure>
    </section>
  )
}

const questions = [
  {
    question: "What takes my memory?",
    command: "porthog",
    icon: icons.terminal,
    answer: (
      <Printed command="porthog" text={terminalTable(sample.processes)} />
    ),
  },
  {
    question: "What runs on port 3000?",
    command: "porthog 3000",
    icon: icons.port,
    answer: (
      <Printed
        command="porthog 3000"
        text={terminalDetails(sample.processes[0])}
      />
    ),
  },
  {
    question: "Can I see it in a browser?",
    command: "porthog ui",
    icon: icons.window,
    answer: <PortsView snapshot={sample} heading="h2" links={false} simple />,
  },
]

function Questions() {
  const corners = useShape()
  const [chosen, setChosen] = useState(0)
  return (
    <section className="flex flex-col gap-6">
      <SectionHeading
        title="One command for each question"
        text="Pick a question to see what Porthog answers."
      />
      <div className="grid items-start gap-4 lg:grid-cols-[17rem_minmax(0,1fr)]">
        <CardGroup orientation="inline" separated>
          {questions.map(({ question, command, icon }, index) => (
            <Card
              key={command}
              label={`${question} ${command}`}
              selected={index === chosen}
              onClick={() => setChosen(index)}
            >
              <CardMedia icon={icon} />
              <CardHeader>
                <CardTitle>{question}</CardTitle>
                <CardDescription>
                  <span className="font-mono">{command}</span>
                </CardDescription>
              </CardHeader>
            </Card>
          ))}
        </CardGroup>
        {/* The answers share one cell, so the page keeps its height. */}
        <div className={cn(corners.container, "grid border border-border")}>
          {questions.map(({ command, answer }, index) => (
            <div
              key={command}
              inert={index !== chosen}
              className={cn(
                "col-start-1 row-start-1 min-w-0 p-4 sm:p-5",
                index !== chosen && "invisible"
              )}
            >
              {answer}
            </div>
          ))}
        </div>
      </div>
    </section>
  )
}

function Printed({ command, text }: { command: string; text: string }) {
  return (
    <pre
      tabIndex={0}
      aria-label={`What ${command} prints`}
      className={cn(typeClass("caption"), "overflow-x-auto font-mono")}
    >
      <span className="text-muted-foreground">{`$ ${command}\n\n`}</span>
      {text}
    </pre>
  )
}

const facts = [
  {
    icon: icons.look,
    text: "It only looks. It never stops or changes a process.",
  },
  {
    icon: icons.private,
    text: "No analytics or telemetry. Your ports never leave your Mac.",
  },
  {
    icon: icons.remove,
    text: "It is one file. Delete ~/.local/bin/porthog to remove it.",
  },
]

function Install() {
  return (
    <section className="flex flex-col gap-6">
      <SectionHeading
        title="Install it with one line"
        text="Paste this into Terminal, then run porthog."
      />
      <InstallCommand />
      <ul className="grid gap-x-6 gap-y-4 sm:grid-cols-3">
        {facts.map(({ icon: Icon, text }) => (
          <li
            key={text}
            className={cn(
              typeClass("body"),
              "flex gap-2.5 text-muted-foreground"
            )}
          >
            <span className="shrink-0 pt-px text-foreground">
              <Icon size={18} />
            </span>
            <span className="min-w-0 text-pretty wrap-anywhere">{text}</span>
          </li>
        ))}
      </ul>
    </section>
  )
}

function SectionHeading({ title, text }: { title: string; text: string }) {
  return (
    <div className="flex flex-col gap-1.5">
      <h2
        className={cn(typeClass("display"), "text-balance")}
        style={{ fontVariationSettings: fontWeights.semibold }}
      >
        {title}
      </h2>
      <p className={cn(typeClass("title"), "text-muted-foreground")}>{text}</p>
    </div>
  )
}
