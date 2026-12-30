import { fontWeights } from "@/lib/font-weight"
import { useShape } from "@/lib/shape-context"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { formatMemory } from "@/ports/format"
import { icons } from "@/ports/icons"
import type { Process } from "@/ports/types"

/** One block for each process. Its area is its share of the memory. */
export function PortBlocks({ processes }: { processes: Process[] }) {
  return (
    <ul className="flex size-full">
      <Split processes={processes} depth={0} />
    </ul>
  )
}

/** Gives the first process its share, then splits the rest the other way. */
function Split({ processes, depth }: { processes: Process[]; depth: number }) {
  const [first, ...rest] = processes
  const others = rest.reduce((sum, { memory }) => sum + memory, 0)
  return (
    <li
      className={cn(
        "flex min-h-0 min-w-0 flex-1 list-none gap-1.5",
        depth % 2 === 1 && "flex-col"
      )}
    >
      <Block process={first} depth={depth} share={first.memory} />
      {rest.length > 0 && (
        <ul
          className="flex min-h-0 min-w-0"
          style={{ flex: `${others} 1 0px` }}
        >
          <Split processes={rest} depth={depth + 1} />
        </ul>
      )}
    </li>
  )
}

interface BlockProps {
  process: Process
  depth: number
  share: number
}

function Block({ process, depth, share }: BlockProps) {
  const corners = useShape()
  const hog = depth === 0
  return (
    <div
      className={cn(
        corners.container,
        "port-block flex min-h-0 min-w-0 flex-col justify-between overflow-hidden",
        hog
          ? "bg-hot p-4 text-black sm:p-5"
          : "bg-active px-1.5 py-1 sm:px-2 lg:px-3"
      )}
      style={{ flex: `${share} 1 0px`, animationDelay: `${depth * 50}ms` }}
    >
      <span
        className={cn(typeClass(hog ? "display" : "body"), "tabular-nums")}
        style={{ fontVariationSettings: fontWeights.semibold }}
      >
        {process.ports[0].port}
      </span>
      {hog && (
        <span className="self-center" aria-hidden>
          <icons.logo className="size-28 sm:size-32" />
        </span>
      )}
      {/* The smallest blocks only have room for their port. */}
      <span
        className={cn(
          typeClass(hog ? "subtitle" : "caption"),
          "flex flex-col",
          !hog && "text-muted-foreground",
          depth > 2 && "sr-only"
        )}
      >
        <span className="truncate">{process.name}</span>
        <span className="tabular-nums">{formatMemory(process.memory)}</span>
      </span>
    </div>
  )
}
