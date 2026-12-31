import type { Process, Snapshot } from "@/ports/types"

/** What the page has seen since it opened. It stays in the page and ends with
 *  it. */
export interface History {
  /** When the page got its first list. Times are in milliseconds. */
  opened: number
  processes: Map<number, Seen>
}

export interface Seen {
  readings: Reading[]
  /** The first reading of the quiet time that still goes on. */
  idleSince: number | null
  /** When the process started, to notice that its number was given out again. */
  started: number
  /** CPU time and child processes at the last reading. */
  work: number
  children: string
}

export interface Reading {
  at: number
  memory: number
  cpu: number
  /** Nobody knows what happened between the reading before and this one. */
  afterGap: boolean
}

/** Percent of one core. A server that waits still wakes up now and then. */
export const IDLE_BELOW = 2
/** A hidden page is read once a minute. After a longer gap, such as a system
 *  that slept, nobody knows what happened in between. */
const LONGEST_GAP = 150_000
/** Plenty for a chart this small. */
const MOST_READINGS = 600

export function record(
  history: History | null,
  { processes }: Snapshot,
  at: number
): History {
  return {
    opened: history?.opened ?? at,
    processes: new Map(
      processes.map((process) => [
        process.pid,
        see(process, history?.processes.get(process.pid), at),
      ])
    ),
  }
}

function see(process: Process, before: Seen | undefined, at: number): Seen {
  const started = at - process.uptime * 1000
  const work = process.cpuTime + process.children.cpuTime
  const children = process.children.pids.join()
  const now = { started, work, children }
  const read = (afterGap: boolean) => ({
    at,
    memory: process.memory,
    cpu: process.cpu,
    afterGap,
  })

  // The start is in whole seconds, so it can seem to move a little.
  const same = before && Math.abs(before.started - started) < 10_000
  const quiet = process.cpu + process.children.cpu < IDLE_BELOW
  if (!same)
    return { ...now, readings: [read(false)], idleSince: quiet ? at : null }

  const last = before.readings[before.readings.length - 1].at
  const gap = at - last
  // The CPU time also covers what happened between two readings. A child that
  // came or went changes the sum, and then only the reading itself counts.
  const average =
    before.children === children
      ? ((work - before.work) / Math.max(gap / 1000, 1)) * 100
      : 0
  const idle = quiet && average < IDLE_BELOW
  const known = gap <= LONGEST_GAP
  return {
    ...now,
    readings: thin([...before.readings, read(!known)]),
    idleSince: idle ? ((known ? before.idleSince : null) ?? at) : null,
  }
}

/** Joins the two neighbours that are closest in time, so the readings spread
 *  evenly over the chart. The higher value stays, so a peak does not
 *  disappear. */
function thin(readings: Reading[]) {
  if (readings.length <= MOST_READINGS) return readings
  let place = 0
  let closest = Infinity
  // The last reading is the current one and stays as it is.
  for (let index = 0; index < readings.length - 2; index++) {
    const span = readings[index + 2].at - readings[index].at
    if (span < closest) {
      closest = span
      place = index
    }
  }
  const [first, second] = readings.slice(place, place + 2)
  return readings.toSpliced(place, 2, {
    at: first.at,
    memory: Math.max(first.memory, second.memory),
    cpu: Math.max(first.cpu, second.cpu),
    afterGap: first.afterGap || second.afterGap,
  })
}
