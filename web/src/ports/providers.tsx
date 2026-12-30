import type { ReactNode } from "react"

import { TooltipProvider } from "@/components/ui/tooltip"
import { FluidProvider } from "@/lib/fluid-provider"
import { keylineIcons } from "@/lib/icons-keyline"

export function Providers({ children }: { children: ReactNode }) {
  return (
    <FluidProvider shape="rounded" size="default" icons={keylineIcons}>
      <TooltipProvider>{children}</TooltipProvider>
    </FluidProvider>
  )
}
