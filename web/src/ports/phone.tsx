import { Popover } from "@base-ui/react/popover"
import { useRef, useState, type ReactNode } from "react"

import { Button } from "@/components/ui/button"
import { InputCopy } from "@/components/ui/input-copy"
import { Tabs, TabsItem } from "@/components/ui/tabs"
import { Elevated } from "@/lib/elevated"
import { fontWeights } from "@/lib/font-weight"
import { useShape } from "@/lib/shape-context"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { icons } from "@/ports/icons"
import { QrCode } from "@/ports/qr-code"
import { setTunnel, type Offer } from "@/ports/requests"
import type { Process, Snapshot, Tunnel } from "@/ports/types"

interface PhoneProps {
  process: Process
  snapshot: Snapshot
  /** Those that a browser can open. */
  ports: number[]
  offer: Offer
  /** Looks again at what is installed. */
  onLook: () => void
}

/** A QR code that opens a port on a phone. */
export function Phone({ process, snapshot, ports, offer, onLook }: PhoneProps) {
  const corners = useShape()
  const popup = useRef<HTMLDivElement>(null)
  const [index, setIndex] = useState(0)
  const port = ports[index] ?? ports[0]
  const tunnel = snapshot.tunnels?.find(
    (tunnel) => tunnel.port === port && tunnel.pid === process.pid
  )
  return (
    <Popover.Root onOpenChange={(open) => open && onLook()}>
      <Popover.Trigger
        render={
          <Button variant="tertiary" size="compact" leadingIcon={icons.phone}>
            Open on phone
          </Button>
        }
      />
      <Popover.Portal>
        <Popover.Positioner
          align="start"
          sideOffset={6}
          collisionPadding={16}
          className="z-[var(--z-popover,60)]"
        >
          {/* Focus on the address would open its tooltip over the text. */}
          <Popover.Popup
            ref={popup}
            initialFocus={popup}
            className="origin-(--transform-origin) transition-[opacity,scale] duration-150 ease-out outline-none data-ending-style:scale-98 data-ending-style:opacity-0 data-ending-style:duration-100 data-starting-style:scale-96 data-starting-style:opacity-0 motion-reduce:transition-none"
          >
            <Elevated
              offset={2}
              shadowLevel={3}
              className={cn(
                corners.container,
                typeClass("body"),
                "flex w-112 max-w-[calc(100vw-2rem)] flex-col gap-3 p-4 text-muted-foreground"
              )}
            >
              {ports.length > 1 && (
                <Tabs
                  selectedIndex={ports.indexOf(port)}
                  onSelect={setIndex}
                  size="compact"
                  aria-label="Port"
                >
                  {ports.map((port, index) => (
                    <TabsItem key={port} index={index} label={`${port}`} />
                  ))}
                </Tabs>
              )}
              <Ways
                key={port}
                process={process}
                port={port}
                system={snapshot.system}
                tunnel={tunnel}
                offer={offer}
                onLook={onLook}
              />
            </Elevated>
          </Popover.Popup>
        </Popover.Positioner>
      </Popover.Portal>
    </Popover.Root>
  )
}

interface WaysProps extends Pick<PhoneProps, "process" | "offer" | "onLook"> {
  port: number
  system: Snapshot["system"]
  tunnel?: Tunnel
}

function Ways({ process, port, system, tunnel, offer, onLook }: WaysProps) {
  const [asking, setAsking] = useState(false)
  // The list says it too, a moment later.
  const [waiting, setWaiting] = useState<"on" | "off" | null>(null)
  const [problem, setProblem] = useState<string | null>(null)
  const place = process.ports.findIndex((entry) => entry.port === port)
  const { open } = process.ports[place]
  const near = process.network.ports[place]?.reachable.find(({ vpn }) => !vpn)

  const on = tunnel && !tunnel.error
  if (waiting === "on" && tunnel) setWaiting(null)
  if (waiting === "off" && !tunnel) setWaiting(null)

  async function turn(next: "on" | "off") {
    setProblem(null)
    setWaiting(next)
    const why = await setTunnel(process.pid, port, next === "on")
    if (why) {
      setProblem(why)
      setWaiting(null)
    } else setAsking(false)
  }

  if (on || (waiting === "on" && !asking)) {
    const off = (
      <Button
        variant="tertiary"
        size="compact"
        disabled={!on || waiting === "off"}
        onClick={() => turn("off")}
      >
        Turn off
      </Button>
    )
    if (!tunnel?.url || !tunnel.ready)
      return (
        <Text
          title={tunnel?.url ? "Almost there" : "Making a public link"}
          text={
            tunnel?.url
              ? "The link is on, and Cloudflare is still publishing its name. This often takes a minute, and sometimes more."
              : "Cloudflare is getting a link ready."
          }
          problem={problem}
        >
          {off}
        </Text>
      )
    return (
      <Code
        value={tunnel.url}
        title={`Port ${port} is public`}
        text="Anyone with this link can open it, on any network."
        hint={hint(process, "*.trycloudflare.com")}
        problem={problem}
      >
        {off}
      </Code>
    )
  }

  if (asking)
    return offer.tunnel || offer.administrator ? (
      <Text
        title={`Make port ${port} public?`}
        text="Anyone with the link can open this port, and all traffic passes through Cloudflare. It stays on until you turn it off, or until the server or Porthog stops."
        problem={
          offer.administrator
            ? "Porthog runs as an administrator, so it does not start other programs."
            : problem
        }
      >
        <Button
          size="compact"
          loading={waiting === "on"}
          disabled={offer.administrator}
          onClick={() => turn("on")}
        >
          Make it public
        </Button>
        <Button
          variant="tertiary"
          size="compact"
          onClick={() => setAsking(false)}
        >
          Cancel
        </Button>
        <Outside href="https://www.cloudflare.com/website-terms/">
          Cloudflare’s terms
        </Outside>
      </Text>
    ) : (
      <Text
        title="This needs cloudflared"
        text="It is a free program from Cloudflare, and it is not on your system. Porthog never installs it for you."
        problem={null}
        value={installers[system]}
      >
        <Button size="compact" onClick={onLook}>
          Look again
        </Button>
        <Button
          variant="tertiary"
          size="compact"
          onClick={() => setAsking(false)}
        >
          Cancel
        </Button>
        <Outside href="https://developers.cloudflare.com/tunnel/downloads/">
          How to install it
        </Outside>
      </Text>
    )

  const ask = (
    <Button variant="tertiary" size="compact" onClick={() => setAsking(true)}>
      {near ? "Use a public link" : "Make a public link"}
    </Button>
  )
  if (near)
    return (
      <Code
        value={`http://${near.host}:${port}`}
        title="Scan with your phone"
        text="Join the same Wi-Fi first. If nothing loads, a firewall or a guest network may block it."
        hint={hint(process, near.host)}
        problem={tunnel?.error ?? problem}
      >
        {ask}
      </Code>
    )
  return (
    <Text
      title="Your phone cannot reach this port yet"
      text={
        open
          ? "You have no network address right now. Join a Wi-Fi network, or use a public link."
          : `Port ${port} only listens on this computer. Many dev servers have a --host option that opens it to your Wi-Fi. A public link works without it.`
      }
      problem={tunnel?.error ?? problem}
    >
      {ask}
    </Text>
  )
}

/** Without this setting, Next.js shows the page but refuses to run it. */
function hint({ name }: Process, host: string) {
  return name === "Next.js"
    ? `With next dev, buttons only work when allowedDevOrigins in next.config lists ${host}.`
    : undefined
}

const installers = {
  macos: "brew install cloudflared",
  windows: "winget install --id Cloudflare.cloudflared",
  // Each distribution has its own way.
  linux: undefined,
}

interface TextProps {
  title: string
  text: string
  hint?: string
  problem: string | null
  /** Something to copy. */
  value?: string
  /** The buttons. */
  children: ReactNode
}

function Text({ title, text, hint, problem, value, children }: TextProps) {
  return (
    <div className="flex min-w-0 flex-1 flex-col gap-3">
      <div role="status" className="flex flex-col gap-1">
        <Popover.Title
          className={cn(typeClass("subtitle"), "text-foreground")}
          style={{ fontVariationSettings: fontWeights.semibold }}
        >
          {title}
        </Popover.Title>
        <p className="text-pretty">{text}</p>
        {hint && <p className="text-pretty wrap-anywhere">{hint}</p>}
        {problem && <p className="text-pretty text-foreground">{problem}</p>}
      </div>
      {value && <InputCopy value={value} size="compact" />}
      <div className="flex flex-wrap items-center gap-1.5">{children}</div>
    </div>
  )
}

function Code({ value, title, ...rest }: TextProps & { value: string }) {
  return (
    <div className="flex items-center gap-4 max-sm:flex-col max-sm:items-stretch">
      <QrCode
        value={value}
        label={`QR code for ${value}`}
        className="size-48 shrink-0 max-sm:mx-auto max-sm:size-56"
      />
      <Text title={title} value={value} {...rest} />
    </div>
  )
}

function Outside({ href, children }: { href: string; children: ReactNode }) {
  return (
    <a
      href={href}
      target="_blank"
      rel="noreferrer"
      className="px-1.5 underline-offset-4 hover:underline focus-visible:underline"
    >
      {children}
    </a>
  )
}
