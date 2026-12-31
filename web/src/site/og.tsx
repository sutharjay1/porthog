/* eslint-disable ff/no-case-or-tracking, ff/spacing-scale -- a picture, not a page */
import { createRoot } from "react-dom/client"

import "@/globals.css"

function ShareImage() {
  return (
    <div className="flex h-[630px] w-[1200px] items-center justify-center gap-[51px] bg-white text-[150px] leading-none font-[550] tracking-[-0.03em] text-[#0a0a0a]">
      {/* The view box ends where the mark ends, so the pair sits in the centre. */}
      <svg viewBox="3.5 16.5 93 67" className="h-[141px] text-[#e8590c]">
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
      </svg>
      Porthog
    </div>
  )
}

createRoot(document.getElementById("root")!).render(<ShareImage />)
