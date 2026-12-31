import { formatCpu, formatDuration, formatMemory } from "@/ports/format"
import { IDLE_BELOW, type History, type Seen } from "@/ports/history"
import type { Process } from "@/ports/types"

/** Shorter than this, a process may only be between two requests. */
const SHORTEST_IDLE = 60_000

/** One sentence on what the process does. It claims only what the page saw,
 *  so a process that was idle all along is idle for "at least" that long. */
export function hint(process: Process, seen: Seen, { opened }: History) {
  const memory = formatMemory(process.memory)
  const { idleSince, readings } = seen
  if (idleSince !== null) {
    const time = readings[readings.length - 1].at - idleSince
    if (time < SHORTEST_IDLE) return `Quiet right now, using ${memory}`
    const least = idleSince === opened ? "at least " : ""
    return `Idle for ${least}${formatDuration(time / 1000)}, using ${memory}`
  }
  if (process.cpu >= IDLE_BELOW)
    return `Using ${formatCpu(process.cpu)} of one core and ${memory}`
  if (process.children.cpu >= IDLE_BELOW)
    return `Its child processes use ${formatCpu(process.children.cpu)} of one core`
  return `Quiet right now, using ${memory}`
}
