import { useEffect, useState } from "react"

import { Button } from "@/components/ui/button"
import {
  DropdownContent,
  DropdownMenu,
  DropdownTrigger,
} from "@/components/ui/dropdown"
import { MenuItem } from "@/components/ui/menu-item"
import { useShape } from "@/lib/shape-context"
import { cn } from "@/lib/utils"
import { CopyButton } from "@/ports/copy-button"
import { useFeature } from "@/ports/features"
import { icons, tinted } from "@/ports/icons"
import { Phone } from "@/ports/phone"
import {
  openFolder,
  readOffer,
  readWebsites,
  type Offer,
  type Website,
} from "@/ports/requests"
import type { Process, Snapshot } from "@/ports/types"

const opens = {
  browser: tinted(icons.browser, "text-tint-open"),
  folder: tinted(icons.folder, "text-tint-open"),
}
const stopIcon = tinted(icons.copy, "text-tint-stop")

const row = "flex flex-wrap content-start items-center gap-1.5"

interface ActionsProps {
  process: Process
  snapshot: Snapshot
}

/** The buttons of an open row. The first ones wait for both answers, so that
 *  none of them moves under the pointer. */
export function Actions({ process, snapshot }: ActionsProps) {
  const { pid } = process
  const phone = useFeature("phone")
  const [offer, setOffer] = useState<Offer | null>(null)
  const [websites, setWebsites] = useState<Website[]>([])
  const [problem, setProblem] = useState<string | null>(null)
  // The placeholders leave the page once they have faded out.
  const [waiting, setWaiting] = useState(true)
  const ports = process.ports.map(({ port }) => port).join()

  useEffect(() => {
    let current = true
    Promise.all([readOffer(), readWebsites(process)])
      .then(([offer, websites]) => {
        if (!current) return
        setOffer(offer)
        setWebsites(websites)
      })
      // The page says so itself when Porthog has stopped. The placeholders must
      // not stay, because nothing is coming.
      .catch(() => {
        if (current) setWaiting(false)
      })
    return () => {
      current = false
    }
    // Every reading brings a new object for the same process.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [pid, ports])

  const folder = Boolean(process.folder && process.folder !== "/")
  const buttons = offer && (
    <div className={row}>
      {websites.length > 0 && <Browser websites={websites} />}
      {phone && websites.length > 0 && (
        <Phone
          process={process}
          snapshot={snapshot}
          ports={websites.map(({ port }) => port)}
          offer={offer}
          onLook={() =>
            readOffer()
              .then(setOffer)
              .catch(() => {})
          }
        />
      )}
      {folder && (
        <Folder
          offer={offer}
          onOpen={async (app) =>
            setProblem(await openFolder(pid, process.ports[0].port, app))
          }
        />
      )}
      <CopyButton
        label="Copy stop command"
        icon={stopIcon}
        value={
          snapshot.system === "windows"
            ? `taskkill /PID ${pid} /F`
            : `kill ${pid}`
        }
      />
      <CopyButton label="Copy PID" value={`${pid}`} />
      <span role="status">{problem}</span>
    </div>
  )

  return (
    <div
      className="reveal-swap min-h-7"
      aria-busy={waiting && !offer}
      onAnimationEnd={(event) => {
        if (event.animationName === "reveal-out") setWaiting(false)
      }}
    >
      {waiting && (
        <Placeholders website={process.group === "dev"} folder={folder} />
      )}
      {buttons}
    </div>
  )
}

/** Stands where the buttons will be, each as wide as its button. Most dev
 *  servers have a website, and most apps do not. */
function Placeholders({
  website,
  folder,
}: {
  website: boolean
  folder: boolean
}) {
  const corners = useShape()
  const widths = [website && "w-33", folder && "w-30", "w-39", "w-23"].filter(
    (width) => width !== false
  )
  return (
    <div aria-hidden className={row}>
      {widths.map((width) => (
        <span
          key={width}
          data-slot="skeleton"
          className={cn(corners.button, "h-7 bg-active", width)}
        />
      ))}
    </div>
  )
}

function Browser({ websites }: { websites: Website[] }) {
  if (websites.length === 1)
    return (
      <Button
        variant="tertiary"
        size="compact"
        leadingIcon={opens.browser}
        asChild
      >
        <a href={websites[0].url} target="_blank" rel="noreferrer">
          Open in browser
        </a>
      </Button>
    )
  return (
    <DropdownMenu size="compact">
      <DropdownTrigger
        render={
          <Button
            variant="tertiary"
            size="compact"
            leadingIcon={opens.browser}
            trailingIcon={icons.expand}
          >
            Open in browser
          </Button>
        }
      />
      <DropdownContent>
        {websites.map(({ port, url }, index) => (
          <MenuItem
            key={port}
            index={index}
            icon={icons.browser}
            label={`localhost:${port}`}
            onSelect={() => window.open(url, "_blank", "noreferrer")}
          />
        ))}
      </DropdownContent>
    </DropdownMenu>
  )
}

interface FolderProps {
  offer: Offer
  onOpen: (app: string) => void
}

const kinds = { files: "folder", terminal: "terminal", editor: "code" } as const

function Folder({ offer: { files, apps }, onOpen }: FolderProps) {
  const places = [
    ...(files ? [{ id: "files", name: files, kind: "files" as const }] : []),
    ...apps,
  ]
  if (places.length === 0) return null
  return (
    <DropdownMenu size="compact">
      <DropdownTrigger
        render={
          <Button
            variant="tertiary"
            size="compact"
            leadingIcon={opens.folder}
            trailingIcon={icons.expand}
          >
            Open folder
          </Button>
        }
      />
      <DropdownContent>
        {places.map(({ id, name, kind }, index) => (
          <MenuItem
            key={id}
            index={index}
            icon={icons[kinds[kind]]}
            label={name}
            onSelect={() => onOpen(id)}
          />
        ))}
      </DropdownContent>
    </DropdownMenu>
  )
}
