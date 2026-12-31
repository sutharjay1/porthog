import type { SimpleIcon } from "simple-icons"
import { useState } from "react"

import { colorOf, logoNamed, logoOf } from "@/ports/brands"
import { icons, processIcon } from "@/ports/icons"
import type { Process, Snapshot } from "@/ports/types"

interface ProcessIconProps {
  process: Process
  system: Snapshot["system"]
  size?: number
  /** Draws a logo in the colour of the text, for a coloured background. */
  plain?: boolean
}

/** The icon of the app itself, else the logo of the tool, else a plain icon
 *  for what it is. The name stands beside it, so all three are decoration. */
export function ProcessIcon({
  process,
  system,
  size = 16,
  plain = false,
}: ProcessIconProps) {
  const [failed, setFailed] = useState(false)
  if (process.icon && !failed)
    return (
      <img
        src={`/api/icon/${process.pid}`}
        alt=""
        draggable={false}
        // App icons come with empty space around them. This evens them out
        // with the logos.
        className="scale-125"
        style={{ width: size, height: size }}
        onError={() => setFailed(true)}
      />
    )

  const logo = logoOf(process, system)
  if (logo) return <Logo logo={logo} size={size} plain={plain} />

  const Icon = icons[processIcon(process)]
  // Only a stand-in, so it stays small where a logo would be large.
  return <Icon size={Math.min(size, 40)} />
}

/** The logo of a runtime such as Node.js, else a plain icon. */
export function RuntimeIcon({ name, size }: { name: string; size: number }) {
  const logo = logoNamed(name)
  return logo ? <Logo logo={logo} size={size} /> : <icons.server size={size} />
}

interface LogoProps {
  logo: SimpleIcon
  size: number
  plain?: boolean
}

function Logo({ logo, size, plain = false }: LogoProps) {
  return (
    <svg
      viewBox="0 0 24 24"
      width={size}
      height={size}
      fill={(plain ? undefined : colorOf(logo)) ?? "currentColor"}
      className={plain ? undefined : "text-foreground"}
      aria-hidden
    >
      <path d={logo.path} />
    </svg>
  )
}
