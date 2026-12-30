/* eslint-disable ff/no-case-or-tracking -- a picture, not a page */
import { Pig } from "@keyline-icons/react/fill"
import { createRoot } from "react-dom/client"

import "@/globals.css"
import { fontWeights } from "@/lib/font-weight"
import { Logo } from "@/ports/logo"
import { Providers } from "@/ports/providers"
import { PortBlocks } from "@/site/port-blocks"
import { sample } from "@/site/sample"

function Icon() {
  return (
    <div className="flex size-[512px] items-center justify-center bg-hot text-white">
      <Pig size={360} />
    </div>
  )
}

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
        Find the dev server hogging your Mac
      </h1>
      <div className="absolute inset-y-16 right-16 w-[540px]">
        <PortBlocks processes={sample.processes} />
      </div>
    </div>
  )
}

createRoot(document.getElementById("root")!).render(
  <Providers>{location.hash === "#icon" ? <Icon /> : <ShareImage />}</Providers>
)
