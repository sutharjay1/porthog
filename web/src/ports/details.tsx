import { InputCopy } from "@/components/ui/input-copy"
import { fontWeights } from "@/lib/font-weight"
import { Fact, Facts } from "@/ports/facts"
import { formatCpu, formatUptime } from "@/ports/format"
import type { Process } from "@/ports/types"

/** An open row, in groups: what the process uses, who can reach it, what
 *  started it, and the values to copy. Each group has a component. */
export function Details({ process }: { process: Process }) {
  return (
    <div
      className="flex flex-col gap-4 pb-2"
      style={{ fontVariationSettings: fontWeights.normal }}
    >
      <div className="grid grid-cols-1 gap-x-3 gap-y-4 sm:grid-cols-2">
        <Network process={process} />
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

function Network({ process }: { process: Process }) {
  return (
    <Facts>
      {process.ports.map(({ port, addresses, open }) => (
        <Fact key={port} name={port}>
          {`${open ? "Open to your network" : "Only this computer"}, on ${addresses.join(" and ")}`}
        </Fact>
      ))}
      {/* The columns that a phone has no room for. */}
      {process.project && (
        <Fact name="Project" className="sm:hidden">
          {process.project}
        </Fact>
      )}
      <Fact name="CPU" className="sm:hidden">
        {formatCpu(process.cpu)}
      </Fact>
      <Fact name="Uptime" className="sm:hidden">
        {formatUptime(process.uptime)}
      </Fact>
    </Facts>
  )
}
