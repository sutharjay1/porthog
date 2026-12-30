import type { Process } from "@/ports/types"

export type SortKey = "port" | "memory" | "cpu" | "uptime"
export interface Sort {
  key: SortKey
  descending: boolean
}

const value: Record<SortKey, (process: Process) => number> = {
  port: (process) => process.ports[0].port,
  memory: (process) => process.memory,
  cpu: (process) => process.cpu,
  uptime: (process) => process.uptime,
}

export function sorted(processes: Process[], { key, descending }: Sort) {
  const sign = descending ? -1 : 1
  return processes.toSorted(
    (a, b) =>
      sign * (value[key](a) - value[key](b)) || value.port(a) - value.port(b)
  )
}

/** Keeps the rows where they are and adds new ones at the end. */
export function inOrder(processes: Process[], pids: number[]) {
  const place = new Map(pids.map((pid, index) => [pid, index]))
  return processes.toSorted(
    (a, b) =>
      (place.get(a.pid) ?? Infinity) - (place.get(b.pid) ?? Infinity) || 0
  )
}

/** Every word has to match something a person can see in the row. */
export function matches(process: Process, query: string) {
  const text = [
    process.name,
    process.project,
    process.folder,
    process.pid,
    ...process.ports.map(({ port }) => port),
  ]
    .join(" ")
    .toLowerCase()
  return query
    .toLowerCase()
    .split(/\s+/)
    .every((word) => text.includes(word.replace(/^:/, "")))
}
