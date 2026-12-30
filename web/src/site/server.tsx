import { renderToString } from "react-dom/server"

import { Changelog } from "@/site/changelog"
import { Landing } from "@/site/landing"
import { page } from "@/site/page"

export { releases } from "@/site/releases"

export const pages = {
  "index.html": renderToString(page(<Landing />)),
  "changelog.html": renderToString(page(<Changelog />)),
}
