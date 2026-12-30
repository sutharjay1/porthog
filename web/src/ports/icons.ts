import {
  AppWindow,
  ArrowDown,
  ArrowUp,
  ChevronDown,
  Cloud,
  CodeXml,
  Database,
  EthernetPort,
  Globe,
  Moon,
  Search,
  Server,
  Sun,
  Terminal,
} from "@keyline-icons/react/sharp"
import { Pig } from "@keyline-icons/react/sharp/fill"

import { keyline } from "@/lib/icons-keyline"
import type { Process } from "@/ports/types"

export const icons = {
  descending: keyline(ArrowDown),
  ascending: keyline(ArrowUp),
  expand: keyline(ChevronDown),
  logo: keyline(Pig),
  port: keyline(EthernetPort),
  network: keyline(Globe),
  dark: keyline(Moon),
  search: keyline(Search),
  light: keyline(Sun),
  terminal: keyline(Terminal),
  window: keyline(AppWindow),
  code: keyline(CodeXml),
  cloud: keyline(Cloud),
  database: keyline(Database),
  server: keyline(Server),
}

const databases = /postgres|redis|mysql|mariadb|mongo|clickhouse|valkey/i
const clouds = /wrangler|workerd|docker|cloudflared|localstack/i
const sites = /next|vite|astro|nuxt|remix|webpack|parcel|storybook|expo|metro/i

export function processIcon({ name, group }: Process): keyof typeof icons {
  if (databases.test(name)) return "database"
  if (clouds.test(name)) return "cloud"
  if (group === "app") return "window"
  return sites.test(name) ? "code" : "server"
}
