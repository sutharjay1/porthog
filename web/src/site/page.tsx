import { StrictMode } from "react"

import { Providers } from "@/ports/providers"
import { Landing } from "@/site/landing"

export const page = (
  <StrictMode>
    <Providers>
      <Landing />
    </Providers>
  </StrictMode>
)
