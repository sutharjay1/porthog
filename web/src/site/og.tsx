/* eslint-disable ff/no-case-or-tracking -- a picture, not a page */
import { createRoot } from "react-dom/client"

import "@/globals.css"
import { fontWeights } from "@/lib/font-weight"
import { Logo } from "@/ports/logo"
import { Providers } from "@/ports/providers"
import { PortBlocks } from "@/site/port-blocks"
import { sample } from "@/site/sample"

function ShareImage() {
  return (
    <div className="relative h-[630px] w-[1200px] overflow-hidden bg-background">
      <div className="absolute top-16 left-18 origin-top-left scale-[1.6]">
        <Logo />
      </div>
      <h1
        className="absolute top-52 left-18 max-w-[10ch] text-[84px] leading-[1.04] tracking-[-0.03em]"
        style={{ fontVariationSettings: fontWeights.semibold }}
      >
        Find the dev server hogging your system
      </h1>
      <div className="absolute inset-y-16 right-16 w-[540px]">
        <PortBlocks processes={sample.processes} />
      </div>
    </div>
  )
}

createRoot(document.getElementById("root")!).render(
  <Providers>
    <ShareImage />
  </Providers>
)
