import { renderToString } from "react-dom/server"

import { page } from "@/site/page"

export const html = renderToString(page)
