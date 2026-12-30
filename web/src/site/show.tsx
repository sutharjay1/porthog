import type { ReactNode } from "react"
import { createRoot, hydrateRoot } from "react-dom/client"

import "@/globals.css"
import { page } from "@/site/page"

export function show(content: ReactNode) {
  const root = document.getElementById("root")!
  // The built page already holds the markup. The dev server's does not.
  if (root.firstElementChild) hydrateRoot(root, page(content))
  else createRoot(root).render(page(content))
}
