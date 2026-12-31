import { useEffect, useState } from "react"

import { Button } from "@/components/ui/button"
import {
  DropdownContent,
  DropdownMenu,
  DropdownTrigger,
} from "@/components/ui/dropdown"
import { MenuItem } from "@/components/ui/menu-item"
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
  const ports = process.ports.map(({ port }) => port).join()

  useEffect(() => {
    let current = true
    Promise.all([readOffer(), readWebsites(process)])
      .then(([offer, websites]) => {
        if (!current) return
        setOffer(offer)
        setWebsites(websites)
      })
      // The page says so itself when Porthog has stopped.
      .catch(() => {})
    return () => {
      current = false
    }
    // Every reading brings a new object for the same process.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [pid, ports])

  return (
    <div className="flex min-h-7 flex-wrap items-center gap-1.5">
      {websites.length > 0 && <Browser websites={websites} />}
      {phone && offer && websites.length > 0 && (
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
      {offer && process.folder && process.folder !== "/" && (
        <Folder
          offer={offer}
          onOpen={async (app) =>
            setProblem(await openFolder(pid, process.ports[0].port, app))
          }
        />
      )}
      {offer && (
        <>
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
        </>
      )}
      <span role="status">{problem}</span>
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
