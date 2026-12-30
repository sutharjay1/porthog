import { fontWeights } from "@/lib/font-weight"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { Mark } from "@/ports/mark"

export function Logo() {
  return (
    <span
      className={cn(typeClass("title"), "flex items-center gap-2")}
      style={{ fontVariationSettings: fontWeights.semibold }}
    >
      <Mark className="size-7 text-hot" />
      Porthog
    </span>
  )
}
