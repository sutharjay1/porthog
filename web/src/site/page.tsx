import { StrictMode, type ReactNode } from "react"

import { Providers } from "@/ports/providers"

export function page(content: ReactNode) {
  return (
    <StrictMode>
      <Providers>{content}</Providers>
    </StrictMode>
  )
}
