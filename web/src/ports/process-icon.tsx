import { useState } from "react"

import { colorOf, logoOf } from "@/ports/brands"
import { icons, processIcon } from "@/ports/icons"
import type { Process, Snapshot } from "@/ports/types"

interface ProcessIconProps {
  process: Process
  system: Snapshot["system"]
}

/** The icon of the app itself, else the logo of the tool, else a plain icon
 *  for what it is. The name stands beside it, so all three are decoration. */
export function ProcessIcon({ process, system }: ProcessIconProps) {
  const [failed, setFailed] = useState(false)
  if (process.icon && !failed)
    return (
      <img
        src={`/api/icon/${process.pid}`}
        alt=""
        draggable={false}
        // App icons come with empty space around them. This evens them out
        // with the logos.
        className="size-4 scale-125"
        onError={() => setFailed(true)}
      />
    )

  const logo = logoOf(process, system)
  if (logo)
    return (
      <svg
        viewBox="0 0 24 24"
        width={16}
        height={16}
        fill={colorOf(logo) ?? "currentColor"}
        className="text-foreground"
        aria-hidden
      >
        <path d={logo.path} />
      </svg>
    )

  const Icon = icons[processIcon(process)]
  return <Icon size={16} />
}
