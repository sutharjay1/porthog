import { useMemo } from "react"
import { encode, QrCodeDataType } from "uqr"

import { useShape } from "@/lib/shape-context"
import { cn } from "@/lib/utils"

/** The empty edge that a camera needs, in modules. */
const EDGE = 4
const DOT = 0.47
/** The part of the width that the logo takes. Error correction makes up for
 *  the dots under it, which are far fewer than the quarter it can replace. */
const LOGO = 0.2

interface QrCodeProps {
  value: string
  label: string
  className?: string
}

/** A QR code with round dots and Porthog's logo in the middle. It is drawn
 *  here, so the address stays on this system. */
export function QrCode({ value, label, className }: QrCodeProps) {
  const corners = useShape()
  const { size, dots, squares, logo } = useMemo(() => draw(value), [value])
  const middle = size / 2
  return (
    <svg
      viewBox={`${-EDGE} ${-EDGE} ${size + 2 * EDGE} ${size + 2 * EDGE}`}
      role="img"
      aria-label={label}
      className={cn(corners.container, "bg-black text-white", className)}
    >
      <path d={dots} fill="currentColor" />
      {squares.map(({ x, y, width }) => (
        <Square key={`${x} ${y}`} x={x} y={y} width={width} />
      ))}
      <rect
        x={middle - logo / 2}
        y={middle - logo / 2}
        width={logo}
        height={logo}
        rx={logo * 0.27}
        fill="currentColor"
      />
      <g
        transform={`translate(${middle} ${middle}) scale(${(logo * 0.74) / 100}) translate(-50 -50)`}
        className="text-black"
      >
        <rect
          x="9"
          y="22"
          width="82"
          height="56"
          rx="28"
          fill="none"
          stroke="currentColor"
          strokeWidth="11"
        />
        <circle cx="35.5" cy="50" r="9.5" fill="currentColor" />
        <circle cx="64.5" cy="50" r="9.5" fill="currentColor" />
      </g>
    </svg>
  )
}

/** One of the squares that a camera finds the code by. */
function Square({ x, y, width }: { x: number; y: number; width: number }) {
  const inner = width - 4
  return (
    <>
      <rect
        x={x + 0.5}
        y={y + 0.5}
        width={width - 1}
        height={width - 1}
        rx={width * 0.23}
        fill="none"
        stroke="currentColor"
      />
      <rect
        x={x + 2}
        y={y + 2}
        width={inner}
        height={inner}
        rx={inner * 0.28}
        fill="currentColor"
      />
    </>
  )
}

function draw(value: string) {
  const { data, types, size } = encode(value, { ecc: "Q", border: 0 })
  // An odd width leaves the same space on every side.
  const hole = 2 * Math.round((size * LOGO) / 2) + 1
  const start = (size - hole) / 2
  const covered = (at: number) => at >= start && at < start + hole

  const squares = [
    { x: 0, y: 0, width: 7 },
    { x: size - 7, y: 0, width: 7 },
    { x: 0, y: size - 7, width: 7 },
  ]
  let dots = ""
  for (let y = 0; y < size; y++)
    for (let x = 0; x < size; x++) {
      if (covered(x) && covered(y)) continue
      const type = types[y][x]
      if (type === QrCodeDataType.Position) continue
      if (type === QrCodeDataType.Alignment) {
        const corner = cornerOf(x, y)
        // One that the logo cuts into stays as dots.
        if (!isCut(corner)) {
          if (corner.x === x && corner.y === y) squares.push({ x, y, width: 5 })
          continue
        }
      }
      if (data[y][x])
        dots += `M${x + 0.5 - DOT} ${y + 0.5}a${DOT} ${DOT} 0 1 0 ${2 * DOT} 0a${DOT} ${DOT} 0 1 0 ${-2 * DOT} 0`
    }
  return { size, dots, squares, logo: hole - 0.6 }

  function cornerOf(x: number, y: number) {
    while (types[y][x - 1] === QrCodeDataType.Alignment) x--
    while (types[y - 1]?.[x] === QrCodeDataType.Alignment) y--
    return { x, y }
  }

  function isCut({ x, y }: { x: number; y: number }) {
    const meets = (at: number) => at + 5 > start && at < start + hole
    return meets(x) && meets(y)
  }
}
