import { useState } from "react"

import { Button } from "@/components/ui/button"
import { useShape } from "@/lib/shape-context"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { icons } from "@/ports/icons"
import { setTunnel } from "@/ports/requests"
import type { Tunnel } from "@/ports/types"

/** Stands above the list as long as a port is public, whatever is open. */
export function PublicLinks({ tunnels = [] }: { tunnels?: Tunnel[] }) {
  const corners = useShape()
  return tunnels
    .filter(({ url }) => url)
    .map((tunnel) => (
      <div
        key={tunnel.port}
        className={cn(
          typeClass("body"),
          corners.container,
          "flex items-center gap-2 bg-active py-1.5 pr-1.5 pl-3"
        )}
      >
        <span className="shrink-0 text-hot">
          <icons.network size={16} />
        </span>
        <p className="min-w-0 flex-1">
          {`Port ${tunnel.port} is public. Anyone with the link can open it.`}
        </p>
        <TurnOff tunnel={tunnel} />
      </div>
    ))
}

function TurnOff({ tunnel: { pid, port } }: { tunnel: Tunnel }) {
  const [waiting, setWaiting] = useState(false)
  return (
    <Button
      variant="tertiary"
      size="compact"
      disabled={waiting}
      aria-label={`Turn off the public link of port ${port}`}
      onClick={async () => {
        setWaiting(true)
        // It goes away with the next reading. After a failure it can try again.
        if (await setTunnel(pid, port, false)) setWaiting(false)
      }}
    >
      Turn off
    </Button>
  )
}
