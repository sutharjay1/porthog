import { createElement } from "react"

import {
  AppWindow,
  ArrowDown,
  ArrowUp,
  ArrowUpRight,
  Check,
  ChartPie,
  ChevronDown,
  Clock,
  Cloud,
  CodeXml,
  Copy,
  Database,
  EthernetPort,
  Eye,
  FolderOpen,
  GitBranch,
  Globe,
  Info,
  LayoutBento,
  Layers,
  Lock,
  Moon,
  QrCode,
  Search,
  Server,
  Settings,
  Sun,
  Table,
  Terminal,
  Bin,
  X,
} from "@keyline-icons/react"

import type { IconComponent } from "@/lib/icon-context"
import { keyline } from "@/lib/icons-keyline"
import { cn } from "@/lib/utils"
import type { Process } from "@/ports/types"

export const icons = {
  branch: keyline(GitBranch),
  blocks: keyline(LayoutBento),
  browser: keyline(ArrowUpRight),
  close: keyline(X),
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
  table: keyline(Table),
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
  share: keyline(ChartPie),
  time: keyline(Clock),
  total: keyline(Layers),
}

/** The same icon in a colour, for a button that takes only the icon. */
export function tinted(Icon: IconComponent, tint: string): IconComponent {
  return function TintedIcon({ className, ...props }) {
    return createElement(Icon, { ...props, className: cn(className, tint) })
  }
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
