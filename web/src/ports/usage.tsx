import { useState } from "react"

import { Fact, Facts } from "@/ports/facts"
import {
  count,
  formatCpu,
  formatMemory,
  formatShare,
  formatTotal,
} from "@/ports/format"
import { hint } from "@/ports/hint"
import type { History } from "@/ports/history"
import { icons } from "@/ports/icons"
import type { Process, Snapshot } from "@/ports/types"
import { UsageChart } from "@/ports/usage-chart"

interface UsageProps {
  process: Process
  snapshot: Snapshot
  history: History
}

/** What the process uses, now and since the page opened. */
export function Usage({ process, snapshot, history }: UsageProps) {
  // Both charts point at the same moment.
  const [place, setPlace] = useState<number | null>(null)
  const seen = history.processes.get(process.pid)
  if (!seen) return null
  const chart = { readings: seen.readings, place, onPlace: setPlace }
  return (
    <div className="flex flex-col gap-3">
      <p className="text-foreground">{hint(process, seen, history)}</p>
      <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <UsageChart
          {...chart}
          name="Memory"
          tint="text-tint-memory"
          value={({ memory }) => memory}
          format={formatMemory}
          // A flat line near the top would look like a full system.
          room={1.25}
        />
        <UsageChart
          {...chart}
          name="CPU"
          tint="text-tint-cpu"
          value={({ cpu }) => cpu}
          format={formatCpu}
          // Otherwise the noise of an idle process would look like work.
          least={10}
        />
      </div>
      <Memory process={process} snapshot={snapshot} />
    </div>
  )
}

function Memory({
  process: { memory, children },
  snapshot: { totalMemory, system, processes },
}: Omit<UsageProps, "history">) {
  const all = memory + children.memory
  const size = formatTotal(totalMemory)
  const listed = processes
    .filter(({ pid }) => children.pids.includes(pid))
    .map(({ ports }) => ports[0].port)
  const notes = [
    `${formatMemory(all)} with ${count(children.pids.length, "child process", "child processes")}, ${formatShare(all, totalMemory)} of ${size}`,
    listed.length === 1 && `Port ${listed[0]} is one of them`,
    listed.length > 1 && `Ports ${listed.join(", ")} are among them`,
    system === "linux" && "Memory they share counts more than once",
  ]
  return (
    <Facts>
      <Fact
        name="Share"
        icon={<icons.share size={14} />}
        tint="text-tint-memory"
      >
        {`${formatShare(memory, totalMemory)} of your system’s ${size}`}
      </Fact>
      {children.pids.length > 0 && (
        <Fact
          name="Total"
          icon={<icons.total size={14} />}
          tint="text-tint-memory"
        >
          {notes.filter(Boolean).join(". ")}
        </Fact>
      )}
    </Facts>
  )
}
