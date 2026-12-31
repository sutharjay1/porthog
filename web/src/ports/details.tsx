import { InputCopy } from "@/components/ui/input-copy"
import { fontWeights } from "@/lib/font-weight"
import { Actions } from "@/ports/actions"
import type { History } from "@/ports/history"
import { Network } from "@/ports/network"
import { Origin } from "@/ports/origin"
import type { Process, Snapshot } from "@/ports/types"
import { Usage } from "@/ports/usage"

interface DetailsProps {
  process: Process
  snapshot: Snapshot
  history: History
  /** Opens the row of another process. */
  onOpen: (pid: number) => void
  /** Off for sample data, which no button can do anything with. */
  actions: boolean
}

/** An open row, in groups: what the process uses, who can reach it, what
 *  started it, and the values to copy. Each group has a component. */
export function Details({
  process,
  snapshot,
  history,
  onOpen,
  actions,
}: DetailsProps) {
  return (
    <div
      className="flex flex-col gap-4 pb-2"
      style={{ fontVariationSettings: fontWeights.normal }}
    >
      {actions && (
        // Another process must not start with the buttons of the last one.
        <Actions key={process.pid} process={process} snapshot={snapshot} />
      )}
      <Usage process={process} snapshot={snapshot} history={history} />
      <div className="grid grid-cols-1 gap-x-3 gap-y-4 sm:grid-cols-2">
        <Network
          process={process}
          processes={snapshot.processes}
          onOpen={onOpen}
        />
        <Origin process={process} />
      </div>
      <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
        {process.folder && (
          <InputCopy label="Folder" value={process.folder} size="compact" />
        )}
        <InputCopy label="Command" value={process.command} size="compact" />
      </div>
    </div>
  )
}
