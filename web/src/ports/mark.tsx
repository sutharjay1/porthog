import { useRef } from "react"

import { cn } from "@/lib/utils"

/** The colon of localhost:3000 on its side, which is also a pig's nose. It
 *  turns into a colon and back once on load, and again under the pointer. */
export function Mark({ className }: { className?: string }) {
  const ref = useRef<SVGSVGElement>(null)
  function replay() {
    for (const animation of ref.current?.getAnimations({ subtree: true }) ?? [])
      if (animation.playState === "finished") {
        animation.play()
        // Past the pause that only the first run needs.
        animation.currentTime = Number(animation.effect?.getTiming().delay)
      }
  }
  return (
    <svg
      ref={ref}
      viewBox="0 0 100 100"
      fill="currentColor"
      aria-hidden
      onPointerEnter={replay}
      className={cn("shrink-0", className)}
    >
      {/* The empty square makes the whole box answer the pointer. */}
      <path d="M0 0h100v100H0z" fill="transparent" />
      <g className="mark-turn">
        <rect
          className="mark-ring"
          x="9"
          y="22"
          width="82"
          height="56"
          rx="28"
          fill="none"
          stroke="currentColor"
          strokeWidth="11"
        />
        <circle cx="35.5" cy="50" r="9.5" />
        <circle cx="64.5" cy="50" r="9.5" />
      </g>
    </svg>
  )
}
