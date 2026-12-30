import type { Process, Snapshot } from "@/ports/types"

const MB = 1024 ** 2
const GB = 1024 ** 3

type Sample = Pick<Process, "name" | "cpu" | "uptime" | "command"> & {
  pid: number
  mb: number
  ports: number[]
  open?: boolean
  project?: string
  app?: boolean
}

const samples: Sample[] = [
  {
    pid: 30256,
    name: "Next.js",
    project: "storefront",
    ports: [3000],
    open: true,
    mb: 1126,
    cpu: 38.4,
    uptime: 8040,
    command: "next-server (v16.5.3)",
  },
  {
    pid: 27114,
    name: "Vite",
    project: "admin",
    ports: [5173],
    mb: 412,
    cpu: 2.1,
    uptime: 11580,
    command: "node /Users/you/code/admin/node_modules/.bin/vite",
  },
  {
    pid: 902,
    name: "PostgreSQL",
    ports: [5432],
    mb: 186,
    cpu: 0.4,
    uptime: 273600,
    command: "/opt/homebrew/opt/postgresql@18/bin/postgres",
  },
  {
    pid: 41020,
    name: "Wrangler",
    project: "webhooks",
    ports: [8787, 9229],
    mb: 141,
    cpu: 0.1,
    uptime: 2460,
    command:
      "node /Users/you/code/webhooks/node_modules/wrangler/wrangler-dist/cli.js dev",
  },
  {
    pid: 674,
    name: "ControlCenter",
    ports: [5000, 7000],
    open: true,
    mb: 41,
    cpu: 0,
    uptime: 273600,
    app: true,
    command:
      "/System/Library/CoreServices/ControlCenter.app/Contents/MacOS/ControlCenter",
  },
  {
    pid: 911,
    name: "Redis",
    ports: [6379],
    mb: 9.4,
    cpu: 0.2,
    uptime: 273600,
    command: "/opt/homebrew/opt/redis/bin/redis-server 127.0.0.1:6379",
  },
]

export const sample: Snapshot = {
  cores: 10,
  totalMemory: 16 * GB,
  processes: samples.map(({ mb, ports, open, project, app, ...process }) => ({
    ...process,
    group: app ? "app" : "dev",
    project: project ?? null,
    folder: project ? `/Users/you/code/${project}` : null,
    memory: mb * MB,
    ports: ports.map((port) => ({
      port,
      addresses: [open ? "0.0.0.0" : "127.0.0.1"],
      open: open ?? false,
    })),
  })),
}
