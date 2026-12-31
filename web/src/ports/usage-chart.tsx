import type { KeyboardEvent, PointerEvent } from "react"

import { useShape } from "@/lib/shape-context"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { formatUptime } from "@/ports/format"
import type { Reading } from "@/ports/history"

interface UsageChartProps {
  name: string
  /** The text colour that the line and the area under it take. */
  tint: string
  readings: Reading[]
  value: (reading: Reading) => number
  format: (value: number) => string
  /** The smallest top of the scale. */
  least?: number
  /** Space above the highest value, as a multiple of it. */
  room?: number
  /** Where someone points, from 0 to 1 along the chart. */
  place: number | null
  onPlace: (place: number | null) => void
}

/** A line over time. Pointing at it, or the arrow keys, read an earlier value
 *  in the place of the current one, so nothing moves or covers the line. */
export function UsageChart({
  name,
  tint,
  readings,
  value,
  format,
  least = 0,
  room = 1.1,
  place,
  onPlace,
}: UsageChartProps) {
  const corners = useShape()
  const start = readings[0].at
  const now = readings.length - 1
  const span = readings[now].at - start
  const peak = Math.max(...readings.map(value))
  const top = Math.max(peak * room, least) || 1
  const x = ({ at }: Reading) => (span ? (at - start) / span : 1)
  const y = (reading: Reading) => 1 - value(reading) / top

  const pointed = place === null ? now : nearest(readings.map(x), place)
  const shown = readings[pointed]
  const ago = Math.round((readings[now].at - shown.at) / 1000)
  const when =
    place !== null && ago > 0
      ? `${formatUptime(ago)} ago`
      : span
        ? `Last ${formatUptime(Math.round(span / 1000))}`
        : "First reading"

  function point(event: PointerEvent<HTMLDivElement>) {
    const box = event.currentTarget.getBoundingClientRect()
    onPlace((event.clientX - box.left) / box.width)
  }

  function step(event: KeyboardEvent) {
    const next = {
      ArrowLeft: pointed - 1,
      ArrowRight: pointed + 1,
      Home: 0,
      End: now,
    }[event.key]
    if (next === undefined) return
    event.preventDefault()
    onPlace(x(readings[Math.min(Math.max(next, 0), now)]))
  }

  return (
    <div className="flex min-w-0 flex-col gap-1.5">
      <div className="flex items-baseline justify-between gap-3">
        <span>{name}</span>
        <span className="text-foreground">{format(value(shown))}</span>
      </div>
      <div
        role="slider"
        tabIndex={0}
        aria-label={`${name} over time`}
        aria-orientation="horizontal"
        aria-valuemin={0}
        aria-valuemax={now}
        aria-valuenow={pointed}
        aria-valuetext={`${format(value(shown))}, ${ago ? `${formatUptime(ago)} ago` : "now"}`}
        onPointerMove={point}
        onPointerDown={point}
        onPointerLeave={() => onPlace(null)}
        onPointerCancel={() => onPlace(null)}
        onKeyDown={step}
        onBlur={() => onPlace(null)}
        className={cn(
          corners.bg,
          "relative h-14 touch-pan-y bg-hover outline-none focus-visible:ring-1 focus-visible:ring-(--focus-ring)"
        )}
      >
        <svg
          aria-hidden
          viewBox="0 0 1 1"
          preserveAspectRatio="none"
          className={cn(corners.bg, tint, "absolute inset-0 size-full")}
        >
          {unbroken(readings).map((part) => {
            const line = part.map((reading) => `${x(reading)} ${y(reading)}`)
            return (
              <g key={part[0].at}>
                <path
                  d={`M${x(part[0])} 1L${line.join("L")}L${x(part[part.length - 1])} 1Z`}
                  className="fill-current/12"
                />
                <path
                  d={`M${line.join("L")}`}
                  vectorEffect="non-scaling-stroke"
                  strokeLinejoin="round"
                  strokeLinecap="round"
                  className="fill-none stroke-current stroke-[1.5]"
                />
              </g>
            )
          })}
        </svg>
        {place !== null && (
          <span
            aria-hidden
            className="pointer-events-none absolute inset-y-0 w-px bg-foreground/25"
            style={{ left: `${x(shown) * 100}%` }}
          >
            <span
              className={cn(
                "absolute left-1/2 size-2 -translate-1/2 rounded-full bg-current ring-2 ring-background",
                tint
              )}
              style={{ top: `${y(shown) * 100}%` }}
            />
          </span>
        )}
      </div>
      <div
        className={cn(
          typeClass("caption"),
          "flex justify-between gap-3 text-muted-foreground"
        )}
      >
        <span>{when}</span>
        <span>{`Peak ${format(peak)}`}</span>
      </div>
    </div>
  )
}

function nearest(places: number[], place: number) {
  return places.reduce(
    (best, at, index) =>
      Math.abs(at - place) < Math.abs(places[best] - place) ? index : best,
    0
  )
}

/** Parts without a long gap. The line does not cross what nobody saw. */
function unbroken(readings: Reading[]) {
  const parts: Reading[][] = []
  readings.forEach((reading, index) => {
    if (index === 0 || reading.afterGap) parts.push([reading])
    else parts[parts.length - 1].push(reading)
  })
  return parts
}
