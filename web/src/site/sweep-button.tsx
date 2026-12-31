import { Button, type ButtonProps } from "@/components/ui/button"
import type { IconComponent } from "@/lib/icon-context"
import { fontWeights } from "@/lib/font-weight"
import { nestedRadius, useShape } from "@/lib/shape-context"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"

export interface Face {
  icon: IconComponent
  label: string
}

interface SweepButtonProps extends Omit<ButtonProps, "children" | "size"> {
  /** Everything the button can say. It is as wide as the longest label. */
  faces: Record<string, Face>
  /** The key of the face that shows now. */
  face: string
  /** Keeps the tile stretched when the pointer is not on the button. */
  swept?: boolean
}

// The space between the tile and the edge of the button, in px.
const inset = 4

const curve = "ease-[cubic-bezier(0.23,1,0.32,1)]"

// The tile, the icon and the label have to share one curve and one duration,
// or the icon leaves the edge that it rides on. The way back is quicker.
// DESIGN.md says where the 360ms come from.
const motion = cn(curve, "duration-280 swept:duration-360")

// Blur makes two crossing faces read as one that changes.
const crossfade = cn(
  curve,
  "invisible col-start-1 row-start-1 opacity-0 blur-[2px] transition-[opacity,filter,visibility] duration-160 data-shown:visible data-shown:opacity-100 data-shown:blur-none"
)

/** A button with its icon on a small tile. The tile stretches over the button
 *  on hover, and the icon rides its edge and turns once. */
export function SweepButton({
  faces,
  face,
  swept = false,
  className,
  style,
  ...props
}: SweepButtonProps) {
  const { containerRadius } = useShape()
  // The button draws its last px as a shadow, which adds 1px to the curve.
  const tileRadius = nestedRadius(containerRadius + 1, inset)

  // Drawn twice in the same place: dark on the button, light on the tile. The
  // tile's edge cuts between them, so every letter can be read on the way.
  const labels = (
    <span
      className={cn(
        motion,
        typeClass("subtitle"),
        "grid h-9 items-center pr-2 pl-10 transition-transform swept:-translate-x-8"
      )}
    >
      {Object.entries(faces).map(([key, { label }]) => (
        <span
          key={key}
          data-shown={key === face || undefined}
          // A label that is too long for a phone ends in dots.
          className={cn(
            crossfade,
            "max-w-[calc(100vw-6rem)] truncate text-center"
          )}
        >
          {label}
        </span>
      ))}
    </span>
  )

  return (
    <Button
      data-swept={swept || undefined}
      className={className}
      style={{ borderRadius: containerRadius, ...style }}
      {...props}
    >
      {/* Leaves 4px of the button's own padding around the tile. */}
      <span
        aria-hidden
        className="relative -mx-3 block"
        style={
          {
            "--tile-radius": `${tileRadius}px`,
            fontVariationSettings: fontWeights.semibold,
          } as React.CSSProperties
        }
      >
        {labels}
        {/* A press takes 1px off every side, as it does on the button. */}
        <span
          className={cn(
            curve,
            "absolute inset-x-0 inset-y-1 transition-[clip-path] duration-180 [clip-path:inset(0_round_var(--tile-radius))] group-active:duration-80 group-active:[clip-path:inset(1px_round_var(--tile-radius))]"
          )}
        >
          <span
            className={cn(
              motion,
              "@container absolute inset-0 bg-background text-foreground transition-[clip-path]",
              "[clip-path:inset(0_calc(100%-1.75rem)_0_0_round_var(--tile-radius))] swept:[clip-path:inset(0_0_0_0_round_var(--tile-radius))]"
            )}
          >
            <span className="absolute inset-x-0 -inset-y-1">{labels}</span>
            {/* Covers the letters that the icon passes over. */}
            <span
              className={cn(
                motion,
                "absolute inset-y-1 left-0 grid w-7 place-items-center bg-background transition-transform swept:translate-x-[calc(100cqw-100%)]"
              )}
            >
              <span
                className={cn(
                  motion,
                  "grid transition-transform swept:rotate-360"
                )}
              >
                {Object.entries(faces).map(([key, { icon: Icon }]) => (
                  <span
                    key={key}
                    data-shown={key === face || undefined}
                    className={crossfade}
                  >
                    <Icon size={16} />
                  </span>
                ))}
              </span>
            </span>
          </span>
        </span>
      </span>
    </Button>
  )
}
