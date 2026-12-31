import { useCallback, useId, useMemo, useState } from "react"

import { Button } from "@/components/ui/button"
import { Tooltip } from "@/components/ui/tooltip"
import { fontWeights } from "@/lib/font-weight"
import { useShape } from "@/lib/shape-context"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { heightFor, layOut, type Box } from "@/ports/block-layout"
import { Details } from "@/ports/details"
import { formatCpu, formatMemory, formatUptime } from "@/ports/format"
import type { History } from "@/ports/history"
import { icons } from "@/ports/icons"
import { Mark } from "@/ports/mark"
import { OpenToNetwork, PortLink } from "@/ports/port-link"
import { ProcessIcon } from "@/ports/process-icon"
import type { Process, Snapshot } from "@/ports/types"

interface PortGridProps {
  processes: Process[]
  /** What the size of a block stands for. */
  measure: "cpu" | "memory"
  hottest: Process | undefined
  snapshot: Snapshot
  history: History
  links: boolean
  openPid: number | null
  /** Opens the block of another process. */
  onOpen: (pid: number) => void
  onToggle: (pid: number) => void
}

/** One block for each process, the largest first. The bigger the block, the
 *  more it uses. */
export function PortGrid({
  processes,
  measure,
  hottest,
  openPid,
  onToggle,
  ...rest
}: PortGridProps) {
  const [width, setWidth] = useState(0)
  // Blocks keep their size while the pointer is on them. Otherwise a new
  // reading could move a block just before a click.
  const [held, setHeld] = useState<Map<number, number> | null>(null)

  const watchWidth = useCallback((list: HTMLUListElement) => {
    const observer = new ResizeObserver(() => setWidth(list.clientWidth))
    setWidth(list.clientWidth)
    observer.observe(list)
    return () => observer.disconnect()
  }, [])

  const height = heightFor(processes.length, width || 1)
  const blocks = useMemo(() => {
    if (width === 0) return []
    const sized = processes
      .map((process) => ({
        process,
        size: held?.get(process.pid) ?? process[measure],
      }))
      .toSorted((a, b) => b.size - a.size || a.process.pid - b.process.pid)
    const boxes = layOut(
      sized.map(({ size }) => size),
      width,
      height
    )
    return sized.map(({ process }, index) => ({ process, box: boxes[index] }))
  }, [processes, measure, held, width, height])

  return (
    <ul
      ref={watchWidth}
      className="relative tabular-nums"
      // An open block shows its details under all the blocks. In the document
      // they follow their own block, so Tab goes from one to the other.
      style={{ paddingTop: height }}
      onPointerEnter={(event) => {
        if (event.pointerType === "mouse")
          setHeld(new Map(processes.map((each) => [each.pid, each[measure]])))
      }}
      onPointerLeave={() => setHeld(null)}
    >
      {blocks.map(({ process, box }) => (
        <Block
          key={process.pid}
          process={process}
          measure={measure}
          box={box}
          hot={process === hottest}
          open={process.pid === openPid}
          onToggle={() => onToggle(process.pid)}
          {...rest}
        />
      ))}
    </ul>
  )
}

interface BlockProps {
  process: Process
  measure: "cpu" | "memory"
  box: Box
  hot: boolean
  open: boolean
  snapshot: Snapshot
  history: History
  links: boolean
  onOpen: (pid: number) => void
  onToggle: () => void
}

function Block({
  process,
  measure,
  box,
  hot,
  open,
  onToggle,
  ...rest
}: BlockProps) {
  const details = useId()
  const corners = useShape()
  const { name, project, ports } = process
  const amount =
    measure === "cpu" ? formatCpu(process.cpu) : formatMemory(process.memory)
  const reachable = ports.some((port) => port.open)
  const title = project ? `${name} in ${project}` : name

  // The smallest blocks only have room for their port and the amount.
  const big = hot && box.width >= 160 && box.height >= 140
  const named = box.width >= 88 && box.height >= 68
  return (
    <li data-pid={process.pid}>
      <Tooltip
        content={title}
        forceOpen={named ? false : undefined}
        hoverable={false}
      >
        {/* A Button has one height, and a block has any. */}
        {/* eslint-disable-next-line ff/use-installed -- see above */}
        <button
          type="button"
          aria-expanded={open}
          aria-controls={open ? details : undefined}
          aria-label={[
            `${ports.length === 1 ? "Port" : "Ports"} ${ports.map(({ port }) => port).join(", ")}`,
            title,
            amount,
            reachable && "open to your network",
          ]
            .filter(Boolean)
            .join(", ")}
          onClick={onToggle}
          style={box}
          className={cn(
            corners.container,
            "port-block absolute flex cursor-pointer flex-col justify-between overflow-hidden text-left outline-offset-2 outline-(--focus-ring) transition-[left,top,width,height,background-color] duration-200 ease-out select-none focus-visible:outline-2 motion-reduce:transition-none",
            big ? "p-4" : "px-2.5 py-1.5",
            hot
              ? "bg-hot text-black hover:bg-hot/90"
              : "bg-active hover:bg-foreground/12",
            open && "inset-ring-2 inset-ring-foreground"
          )}
        >
          <span className="flex w-full items-center justify-between gap-1.5">
            <span
              className={cn(typeClass(big ? "display" : "body"), "truncate")}
              style={{ fontVariationSettings: fontWeights.semibold }}
            >
              {ports[0].port}
              {ports.length > 1 && box.width >= 88 && (
                <span
                  className={cn(!hot && "text-muted-foreground")}
                  style={{ fontVariationSettings: fontWeights.normal }}
                >
                  {` +${ports.length - 1}`}
                </span>
              )}
            </span>
            {reachable && named && (
              <icons.network
                size={big ? 16 : 14}
                className={cn("shrink-0", !hot && "text-muted-foreground")}
              />
            )}
          </span>
          {big && box.height >= 260 && (
            <Mark className="pointer-events-none size-28 self-center" />
          )}
          <span
            className={cn(
              typeClass(big ? "subtitle" : "caption"),
              "flex w-full flex-col",
              !hot && "text-muted-foreground"
            )}
          >
            {named && (
              <span className="truncate">
                {name}
                {project && box.width >= 160 && ` in ${project}`}
              </span>
            )}
            <span className="truncate">{amount}</span>
          </span>
        </button>
      </Tooltip>
      {open && (
        <OpenBlock
          id={details}
          process={process}
          onClose={onToggle}
          {...rest}
        />
      )}
    </li>
  )
}

interface OpenBlockProps extends Pick<
  BlockProps,
  "process" | "snapshot" | "history" | "links" | "onOpen"
> {
  id: string
  onClose: () => void
}

/** Everything an open row of the table has: the row itself and its details. */
function OpenBlock({
  id,
  process,
  snapshot,
  history,
  links,
  onOpen,
  onClose,
}: OpenBlockProps) {
  const corners = useShape()
  return (
    <div
      id={id}
      data-details
      className={cn(
        typeClass("body"),
        corners.container,
        "mt-3 flex scroll-my-4 flex-col gap-3 bg-hover p-3"
      )}
    >
      <div className="flex items-start gap-2">
        <div className="flex min-w-0 flex-1 flex-wrap items-center gap-x-4 gap-y-1 pt-1">
          <span className="flex flex-wrap items-center gap-1.5">
            {process.ports.map(({ port }) => (
              <PortLink key={port} port={port} link={links} />
            ))}
            {process.ports.some((port) => port.open) && <OpenToNetwork />}
          </span>
          <span className="flex max-w-full min-w-0 items-center gap-2">
            <span className="shrink-0">
              <ProcessIcon process={process} system={snapshot.system} />
            </span>
            <span className="truncate">{process.name}</span>
            <span className="truncate text-muted-foreground">
              {process.project}
            </span>
          </span>
          <dl className="flex flex-wrap gap-x-4 gap-y-1">
            <Fact label="Memory" value={formatMemory(process.memory)} />
            <Fact label="CPU" value={formatCpu(process.cpu)} />
            {/* A narrow screen has it in the details, as with a row. */}
            <Fact
              label="Uptime"
              value={formatUptime(process.uptime)}
              className="max-sm:hidden"
            />
            <Fact label="PID" value={String(process.pid)} />
          </dl>
        </div>
        <Tooltip content="Hide details">
          <Button
            variant="ghost"
            size="icon-compact"
            aria-label="Hide details"
            onClick={onClose}
          >
            <icons.close size={16} />
          </Button>
        </Tooltip>
      </div>
      <Details
        process={process}
        snapshot={snapshot}
        history={history}
        onOpen={onOpen}
        actions={links}
      />
    </div>
  )
}

interface FactProps {
  label: string
  value: string
  className?: string
}

function Fact({ label, value, className }: FactProps) {
  return (
    <div className={cn("flex gap-1.5", className)}>
      <dt className="text-muted-foreground">{label}</dt>
      <dd>{value}</dd>
    </div>
  )
}
