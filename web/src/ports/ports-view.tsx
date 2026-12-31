import { useId, useMemo, useRef, useState, type ReactNode } from "react"
import { flushSync } from "react-dom"

import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import {
  Table,
  TableBody,
  TableCell,
  TableEmpty,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"
import { Tabs, TabsItem } from "@/components/ui/tabs"
import { Tooltip } from "@/components/ui/tooltip"
import { fontWeights } from "@/lib/font-weight"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { Details } from "@/ports/details"
import {
  count,
  formatCpu,
  formatMemory,
  formatTotal,
  formatUptime,
} from "@/ports/format"
import type { History } from "@/ports/history"
import { icons } from "@/ports/icons"
import {
  inOrder,
  matches,
  sorted,
  type Sort,
  type SortKey,
} from "@/ports/order"
import { ProcessIcon } from "@/ports/process-icon"
import type { Port, Process, Snapshot } from "@/ports/types"

const PORTS_SHOWN = 2
const COLUMNS = 7

const groups = [
  { label: "All", icon: icons.port, keep: () => true },
  {
    label: "Dev servers",
    icon: icons.code,
    keep: ({ group }: Process) => group === "dev",
  },
  {
    label: "Apps",
    icon: icons.window,
    keep: ({ group }: Process) => group === "app",
  },
]

interface PortsViewProps {
  snapshot: Snapshot
  history: History
  /** The level of the headline, to fit the page around it. */
  heading: "h1" | "h2"
  /** Off for sample data, where the ports lead nowhere. */
  links?: boolean
  /** The list alone, without the headline, controls and lesser columns. */
  simple?: boolean
}

export function PortsView({
  snapshot,
  history,
  heading: Heading,
  links = true,
  simple = false,
}: PortsViewProps) {
  const [group, setGroup] = useState(0)
  const [query, setQuery] = useState("")
  const [sort, setSort] = useState<Sort>({ key: "memory", descending: true })
  const [openPid, setOpenPid] = useState<number | null>(null)
  // Rows hold their place while the pointer is on them. Otherwise a new
  // reading could swap a row just before a click.
  const [held, setHeld] = useState<number[] | null>(null)

  const table = useRef<HTMLDivElement>(null)

  const { processes } = snapshot
  const grouped = useMemo(
    () => processes.filter(groups[group].keep),
    [processes, group]
  )
  const rows = useMemo(() => {
    const kept = grouped.filter((process) => matches(process, query))
    return held ? inOrder(kept, held) : sorted(kept, sort)
  }, [grouped, query, sort, held])

  const measure = sort.key === "cpu" ? "cpu" : "memory"
  // A search narrows the rows. The heading and the bars keep the full picture.
  const hottest = grouped.reduce<Process | undefined>(
    (top, process) => (!top || process[measure] > top[measure] ? process : top),
    undefined
  )
  const mostMemory = Math.max(...grouped.map(({ memory }) => memory), 1)
  const total = rows.reduce((sum, { memory }) => sum + memory, 0)
  const ports = rows.reduce((sum, process) => sum + process.ports.length, 0)

  function sortBy(key: SortKey) {
    const next = {
      key,
      descending: sort.key === key ? !sort.descending : key !== "port",
    }
    setSort(next)
    if (held) setHeld(sorted(processes, next).map(({ pid }) => pid))
  }

  /** Goes to the row of another process, also when a filter hides it. */
  function show(pid: number) {
    flushSync(() => {
      setOpenPid(pid)
      if (!rows.some((process) => process.pid === pid)) {
        setGroup(0)
        setQuery("")
      }
    })
    // The button that was pressed is gone, so the focus moves along.
    table.current
      ?.querySelector<HTMLElement>(`[data-pid="${pid}"] [aria-expanded]`)
      ?.focus()
  }

  const header = (
    key: SortKey,
    index: number,
    label: string,
    className = ""
  ) => (
    <SortHead
      sort={sort}
      column={key}
      index={index}
      onSort={sortBy}
      className={className}
    >
      {label}
    </SortHead>
  )

  return (
    <div className="flex flex-col gap-6">
      {!simple && (
        <div className="flex flex-col gap-1">
          <Heading
            className={cn(typeClass("display"), "tabular-nums")}
            style={{ fontVariationSettings: fontWeights.semibold }}
          >
            {hottest
              ? `Port ${hottest.ports[0].port} uses the most ${measure === "cpu" ? "CPU" : "memory"}`
              : "Localhost ports"}
          </Heading>
          <p
            className={cn(
              typeClass("subtitle"),
              "text-muted-foreground tabular-nums"
            )}
          >
            {hottest ? describe(hottest, measure) : "No process to measure"}
          </p>
        </div>
      )}

      <div className="flex flex-col gap-3">
        {!simple && (
          <div className="flex flex-wrap items-center justify-between gap-3">
            <Tabs
              selectedIndex={group}
              onSelect={setGroup}
              idPrefix="group"
              aria-label="Kind of process"
            >
              {groups.map(({ label, icon }, index) => (
                <TabsItem key={label} index={index} label={label} icon={icon} />
              ))}
            </Tabs>
            <div className="relative w-56 max-sm:w-full">
              <span className="pointer-events-none absolute inset-y-0 left-3 flex items-center text-muted-foreground">
                <icons.search size={16} />
              </span>
              <Input
                type="search"
                aria-label="Find a port, project or process"
                placeholder="Find a port or project"
                value={query}
                onChange={(event) => setQuery(event.target.value)}
                onKeyDown={(event) => {
                  if (event.key === "Escape") setQuery("")
                }}
                className="pl-9"
              />
            </div>
          </div>
        )}

        <div
          ref={table}
          className="tabular-nums max-sm:[&_:is(td,th)]:px-1.5 [&_tbody_tr[data-fluid-hover-index]]:cursor-pointer"
          onPointerEnter={(event) => {
            if (event.pointerType === "mouse")
              setHeld(rows.map(({ pid }) => pid))
          }}
          onPointerLeave={() => setHeld(null)}
        >
          <Table>
            <TableHeader>
              <TableRow>
                {header("port", 0, "Port")}
                <TableHead>Process</TableHead>
                {header("memory", 1, "Memory")}
                {header("cpu", 2, "CPU", "max-sm:hidden")}
                {!simple && header("uptime", 3, "Uptime", "max-sm:hidden")}
                {!simple && (
                  <TableHead className="max-md:hidden">PID</TableHead>
                )}
                <TableHead className="w-10">
                  <span className="sr-only">Details</span>
                </TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {rows.length === 0 ? (
                <TableEmpty
                  columns={COLUMNS}
                  title={
                    query
                      ? `Nothing matches “${query}”`
                      : "No localhost ports in use"
                  }
                  description={
                    query
                      ? "Try a port number, a project or a process name."
                      : "Start a server and it shows up here."
                  }
                />
              ) : (
                rows.map((process, index) => (
                  <ProcessRow
                    key={process.pid}
                    process={process}
                    snapshot={snapshot}
                    history={history}
                    index={index}
                    hot={process === hottest}
                    share={process.memory / mostMemory}
                    links={links}
                    simple={simple}
                    open={process.pid === openPid}
                    onOpen={show}
                    onToggle={() =>
                      setOpenPid(process.pid === openPid ? null : process.pid)
                    }
                  />
                ))
              )}
            </TableBody>
          </Table>
        </div>
        {rows.length > 0 && (
          <p
            className={cn(
              typeClass("caption"),
              "px-3 text-muted-foreground tabular-nums"
            )}
          >
            {`${count(ports, "port", "ports")} in ${count(rows.length, "process", "processes")}, using ${formatMemory(total)} of ${formatTotal(snapshot.totalMemory)}`}
          </p>
        )}
        {snapshot.hidden.length > 0 && (
          <p
            className={cn(
              typeClass("caption"),
              "px-3 text-muted-foreground tabular-nums"
            )}
          >
            {`${snapshot.hidden.length === 1 ? "Port" : "Ports"} ${snapshot.hidden.join(", ")} ${snapshot.hidden.length === 1 ? "belongs" : "belong"} to another user. Run Porthog with sudo to see more.`}
          </p>
        )}
      </div>
    </div>
  )
}

function describe(process: Process, measure: "cpu" | "memory") {
  const amount =
    measure === "cpu"
      ? `${formatCpu(process.cpu)} of one core`
      : formatMemory(process.memory)
  const place = process.project ? ` in ${process.project}` : ""
  return `${process.name}${place}, ${amount}`
}

interface SortHeadProps {
  sort: Sort
  column: SortKey
  index: number
  onSort: (key: SortKey) => void
  className?: string
  children: ReactNode
}

function SortHead({
  sort,
  column,
  index,
  onSort,
  className,
  children,
}: SortHeadProps) {
  const active = sort.key === column
  const Arrow = sort.descending ? icons.descending : icons.ascending
  return (
    <TableHead
      hoverIndex={index}
      className={cn("relative", className)}
      aria-sort={
        active ? (sort.descending ? "descending" : "ascending") : undefined
      }
    >
      {/* The header row draws its own gliding highlight behind this. */}
      {/* eslint-disable-next-line ff/use-installed -- a Button adds a second one */}
      <button
        type="button"
        onClick={() => onSort(column)}
        className="flex cursor-pointer items-center gap-1 select-none after:absolute after:inset-0"
      >
        {children}
        <span className={cn("shrink-0", !active && "invisible")}>
          <Arrow size={14} />
        </span>
      </button>
    </TableHead>
  )
}

interface ProcessRowProps {
  process: Process
  snapshot: Snapshot
  history: History
  index: number
  hot: boolean
  /** Memory next to the largest one in the list, from 0 to 1. */
  share: number
  links: boolean
  simple: boolean
  open: boolean
  onOpen: (pid: number) => void
  onToggle: () => void
}

function ProcessRow({
  process,
  snapshot,
  history,
  index,
  hot,
  share,
  links,
  simple,
  open,
  onOpen,
  onToggle,
}: ProcessRowProps) {
  const details = useId()
  const label = open ? "Hide details" : "Show details"
  const more = process.ports.length - PORTS_SHOWN
  const reachable = process.ports.some((port) => port.open)
  return (
    <>
      <TableRow
        index={index}
        data-pid={process.pid}
        data-open={open ? "row" : undefined}
        // The button at the end does the same for the keyboard.
        onClick={(event) => {
          const target = event.target as HTMLElement
          if (!target.closest("a, button") && !getSelection()?.toString())
            onToggle()
        }}
      >
        <TableCell className="whitespace-nowrap">
          <span className="flex items-center gap-1.5 text-foreground">
            {process.ports.slice(0, PORTS_SHOWN).map((port) => (
              <PortNumber key={port.port} port={port} link={links} />
            ))}
            {more > 0 && (
              <span className="text-muted-foreground">{`+${more}`}</span>
            )}
            {reachable && (
              <Tooltip content="Open to your network">
                <span
                  tabIndex={0}
                  role="img"
                  aria-label="Open to your network"
                  className="text-muted-foreground max-sm:hidden"
                >
                  <icons.network size={14} />
                </span>
              </Tooltip>
            )}
          </span>
        </TableCell>
        <TableCell className="w-full max-w-0">
          <span className="flex items-center gap-2">
            <span className="shrink-0">
              <ProcessIcon process={process} system={snapshot.system} />
            </span>
            <span className="min-w-0 truncate text-foreground">
              {process.name}
            </span>
            <span className="min-w-0 shrink-[9] truncate max-sm:hidden">
              {process.project}
            </span>
          </span>
        </TableCell>
        <TableCell className="whitespace-nowrap">
          <span className="flex items-center gap-2.5">
            <span className="min-w-14 text-foreground">
              {formatMemory(process.memory)}
            </span>
            <span
              aria-hidden
              className="h-1.5 w-20 overflow-hidden rounded-full bg-active max-md:hidden"
            >
              <span
                className={cn(
                  "block size-full origin-left rounded-full transition-[scale] duration-200 ease-out motion-reduce:transition-none",
                  hot ? "bg-hot" : "bg-muted-foreground/60"
                )}
                style={{ scale: `${Math.max(share, 0.02)} 1` }}
              />
            </span>
          </span>
        </TableCell>
        <TableCell className="whitespace-nowrap max-sm:hidden">
          <span className="text-foreground">{formatCpu(process.cpu)}</span>
        </TableCell>
        {!simple && (
          <TableCell className="whitespace-nowrap max-sm:hidden">
            {formatUptime(process.uptime)}
          </TableCell>
        )}
        {!simple && (
          <TableCell className="max-md:hidden">{process.pid}</TableCell>
        )}
        <TableCell>
          <span className="-my-2 flex">
            <Tooltip content={label}>
              <Button
                variant="ghost"
                size="icon-compact"
                aria-expanded={open}
                aria-controls={open ? details : undefined}
                aria-label={label}
                onClick={onToggle}
              >
                <icons.expand
                  size={16}
                  className={cn(
                    "transition-[rotate] duration-150 ease-out motion-reduce:transition-none",
                    open && "rotate-180"
                  )}
                />
              </Button>
            </Tooltip>
          </span>
        </TableCell>
      </TableRow>
      {open && (
        <TableRow id={details} data-open="details">
          <TableCell colSpan={COLUMNS} className="max-w-0">
            <Details
              process={process}
              snapshot={snapshot}
              history={history}
              onOpen={onOpen}
              actions={links}
            />
          </TableCell>
        </TableRow>
      )}
    </>
  )
}

function PortNumber({ port: { port }, link }: { port: Port; link: boolean }) {
  if (!link) return <span>{port}</span>
  return (
    <a
      href={`http://localhost:${port}`}
      target="_blank"
      rel="noreferrer"
      aria-label={`Open localhost:${port}`}
      className="underline-offset-4 hover:underline focus-visible:underline"
    >
      {port}
    </a>
  )
}
