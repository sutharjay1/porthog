import { createRoot, hydrateRoot } from "react-dom/client"

import "@/globals.css"
import { page } from "@/site/page"

const root = document.getElementById("root")!
// The built page already holds the markup. The dev server's does not.
if (root.firstElementChild) hydrateRoot(root, page)
else createRoot(root).render(page)
