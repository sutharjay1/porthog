import {
  AppWindow,
  ArrowDown,
  ArrowUp,
  ArrowUpRight,
  Check,
  ChevronDown,
  Cloud,
  CodeXml,
  Copy,
  Database,
  EthernetPort,
  Eye,
  FolderOpen,
  Globe,
  Info,
  Lock,
  Moon,
  QrCode,
  Search,
  Server,
  Settings,
  Sun,
  Terminal,
  Bin,
} from "@keyline-icons/react"

import { keyline } from "@/lib/icons-keyline"
import type { Process } from "@/ports/types"

export const icons = {
  browser: keyline(ArrowUpRight),
  copied: keyline(Check),
  copy: keyline(Copy),
  folder: keyline(FolderOpen),
  phone: keyline(QrCode),
  descending: keyline(ArrowDown),
  ascending: keyline(ArrowUp),
  expand: keyline(ChevronDown),
  port: keyline(EthernetPort),
  network: keyline(Globe),
  info: keyline(Info),
  dark: keyline(Moon),
  search: keyline(Search),
  light: keyline(Sun),
  terminal: keyline(Terminal),
  window: keyline(AppWindow),
  code: keyline(CodeXml),
  cloud: keyline(Cloud),
  database: keyline(Database),
  server: keyline(Server),
  settings: keyline(Settings),
  look: keyline(Eye),
  private: keyline(Lock),
  remove: keyline(Bin),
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
