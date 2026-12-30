/* eslint-disable ff/no-case-or-tracking, ff/shape-radius -- a picture, not a page */
import { EthernetPort } from "@keyline-icons/react"
import { createRoot } from "react-dom/client"

import "@/globals.css"
import { fontWeights } from "@/lib/font-weight"
import { Logo } from "@/ports/logo"
import { PortsView } from "@/ports/ports-view"
import { Providers } from "@/ports/providers"
import { sample } from "@/site/sample"

function Icon() {
  return (
    <div className="flex size-[512px] items-center justify-center bg-hot text-white">
      <EthernetPort size={340} strokeWidth={2} />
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
        className="absolute top-32 left-18 max-w-[20ch] text-[68px] leading-[1.06] tracking-[-0.025em]"
        style={{ fontVariationSettings: fontWeights.semibold }}
      >
        See which localhost port is hogging your Mac
      </h1>
      <div className="absolute top-[322px] left-18 w-[960px] origin-top-left scale-[1.1] rounded-xl bg-surface-3 p-6 shadow-surface-5">
        <PortsView snapshot={sample} heading="h2" links={false} />
      </div>
    </div>
  )
}

createRoot(document.getElementById("root")!).render(
  <Providers>{location.hash === "#icon" ? <Icon /> : <ShareImage />}</Providers>
)
