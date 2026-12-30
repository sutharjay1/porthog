import { fontWeights } from "@/lib/font-weight"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { icons } from "@/ports/icons"

export function Logo() {
  return (
    <span
      className={cn(typeClass("title"), "flex items-center gap-2")}
      style={{ fontVariationSettings: fontWeights.semibold }}
    >
      <span className="text-hot">
        <icons.logo size={20} strokeWidth={2} />
      </span>
      Porthog
    </span>
  )
}
