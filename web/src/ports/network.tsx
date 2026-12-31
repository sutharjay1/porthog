import { Button } from "@/components/ui/button"
import { InputCopy } from "@/components/ui/input-copy"
import { Tooltip } from "@/components/ui/tooltip"
import { useShape } from "@/lib/shape-context"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { Fact, Facts } from "@/ports/facts"
import { count, formatUptime } from "@/ports/format"
import { icons } from "@/ports/icons"
import type { PortUse, Process } from "@/ports/types"

/** More addresses than this become a list of hosts without the ports. */
const ADDRESSES_SHOWN = 4

interface NetworkProps {
  process: Process
  /** The whole list, to look up the other ports of the project. */
  processes: Process[]
  /** Opens the row of another process. */
  onOpen: (pid: number) => void
}

/** Who can reach the ports, who is connected, and what belongs with them. */
export function Network({ process, processes, onOpen }: NetworkProps) {
  const related = processes.filter(({ pid }) =>
    process.network.related.includes(pid)
  )
  return (
    <div className="flex min-w-0 flex-col gap-3">
      <Facts>
        {process.ports.map(({ port, addresses, open }, index) => (
          <Fact
            key={port}
            name={port}
            icon={
              open ? <icons.network size={14} /> : <icons.private size={14} />
            }
            tint={open ? "text-tint-public" : "text-tint-private"}
          >
            <p>{`${open ? "Open to your network" : "Only this computer"}, on ${addresses.join(" and ")}`}</p>
            <Connections
              use={process.network.ports[index]}
              // The page that shows this number is connected as well.
              own={process.name === "Porthog"}
              explained={index === 0}
            />
          </Fact>
        ))}
        {/* The columns that a phone has no room for. */}
        {process.project && (
          <Fact
            name="Project"
            icon={<icons.folder size={14} />}
            className="sm:hidden"
          >
            {process.project}
          </Fact>
        )}
        <Fact
          name="Uptime"
          icon={<icons.time size={14} />}
          className="sm:hidden"
        >
          {formatUptime(process.uptime)}
        </Fact>
      </Facts>
      {process.ports.some(({ open }) => open) && (
        <Warning ports={process.network.ports} />
      )}
      {related.length > 0 && (
        <div className="flex flex-col gap-1.5">
          <p className={typeClass("body", "compact")}>Same project</p>
          <div className="flex flex-wrap gap-1.5">
            {related.map(({ pid, name, ports }) => (
              <Button
                key={pid}
                variant="tertiary"
                size="compact"
                aria-label={`Show ${name} on port ${ports[0].port}`}
                onClick={() => onOpen(pid)}
              >
                {`${ports[0].port} ${name}`}
              </Button>
            ))}
          </div>
        </div>
      )}
    </div>
  )
}

interface ConnectionsProps {
  use: PortUse
  own: boolean
  explained: boolean
}

function Connections({
  use: { connections, outside },
  own,
  explained,
}: ConnectionsProps) {
  if (connections === null || outside === null) return null
  const help = `TCP connections at this moment. A browser often opens several for one page.${own ? " This page is one of them." : ""}`
  return (
    <p>
      {describe(connections, outside)}
      {explained && (
        <Tooltip content={help} className="max-w-64">
          <span
            tabIndex={0}
            role="img"
            aria-label={help}
            className="ml-1.5 inline-block rounded-full align-[-2px]"
          >
            <icons.info size={14} />
          </span>
        </Tooltip>
      )}
    </p>
  )
}

function describe(connections: number, outside: number) {
  if (connections === 0) return "No open connections"
  const all = count(connections, "open connection", "open connections")
  if (outside === 0) return `${all}, from your system`
  if (outside === connections) return `${all}, from outside your system`
  return `${all}, ${outside} from outside your system`
}

/** Porthog sees that a port takes connections from anywhere. It cannot see
 *  what a firewall does with them, so this says "may". */
function Warning({ ports }: { ports: PortUse[] }) {
  const corners = useShape()
  const all = ports.flatMap(({ port, reachable }) =>
    reachable.map(({ host, vpn }) => ({ value: `${host}:${port}`, vpn }))
  )
  const short = all.length > ADDRESSES_SHOWN
  const hosts = new Map(
    ports.flatMap(({ reachable }) =>
      reachable.map(({ host, vpn }) => [host, vpn] as const)
    )
  )
  const addresses = short
    ? Array.from(hosts, ([value, vpn]) => ({ value, vpn }))
    : all
  return (
    <div
      className={cn(
        corners.container,
        "flex flex-col gap-2 bg-tint-public-soft px-3 py-2.5"
      )}
    >
      <p className="flex gap-2 text-foreground">
        <span className="flex h-5 shrink-0 items-center text-tint-public">
          <icons.network size={14} />
        </span>
        <span className="text-pretty">
          {addresses.length === 0
            ? "You have no network address right now. Once you join a network, other devices may be able to connect."
            : `Other devices may be able to connect here, unless a firewall blocks them.${short ? " Add the port to the address." : ""}`}
        </span>
      </p>
      {addresses.length > 0 && (
        <div className="grid grid-cols-1 gap-x-3 gap-y-2 sm:grid-cols-2">
          {addresses.map(({ value, vpn }) => (
            <InputCopy
              key={value}
              label={vpn ? "On your VPN" : "On your network"}
              value={value}
              size="compact"
              className="min-w-0"
            />
          ))}
        </div>
      )}
    </div>
  )
}
