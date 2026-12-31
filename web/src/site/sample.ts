import type { History } from "@/ports/history"
import type { Origin, Process, Snapshot } from "@/ports/types"

const MB = 1024 ** 2
const GB = 1024 ** 3

type Sample = Pick<Process, "name" | "cpu" | "uptime" | "command"> & {
  pid: number
  mb: number
  ports: number[]
  open?: boolean
  project?: string
  app?: boolean
  children?: { pids: number[]; cpu: number; mb: number }
  origin?: Partial<Origin>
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
    children: { pids: [30271, 30272], cpu: 6.2, mb: 318 },
    origin: {
      by: "VS Code",
      script: "pnpm dev",
      runtime: { name: "Node.js", version: "22.24.0" },
      git: { branch: "feat/checkout", commit: null, worktree: true },
    },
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
    children: { pids: [27120], cpu: 0, mb: 24 },
    origin: {
      by: "Terminal",
      script: "npm run dev",
      runtime: { name: "Node.js", version: "22.24.0" },
      git: { branch: "main", commit: null, worktree: false },
    },
  },
  {
    pid: 902,
    name: "Redis",
    ports: [6379],
    mb: 186,
    cpu: 0.4,
    uptime: 273600,
    command: "/opt/homebrew/opt/redis/bin/redis-server 127.0.0.1:6379",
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
    origin: {
      by: "Claude",
      script: "pnpm dev",
      runtime: { name: "Node.js", version: "22.24.0" },
      git: { branch: "fix/retries", commit: null, worktree: false },
    },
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
]

const now = Math.floor(Date.now() / 1000)

export const sample: Snapshot = {
  cores: 10,
  totalMemory: 16 * GB,
  system: "macos",
  hidden: [],
  processes: samples.map(
    ({ mb, ports, open, project, app, children, origin, ...process }) => ({
      ...process,
      group: app ? "app" : "dev",
      project: project ?? null,
      icon: null,
      folder: project ? `/Users/you/code/${project}` : null,
      memory: mb * MB,
      cpuTime: 0,
      children: {
        pids: children?.pids ?? [],
        cpu: children?.cpu ?? 0,
        cpuTime: 0,
        memory: (children?.mb ?? 0) * MB,
      },
      ports: ports.map((port) => ({
        port,
        addresses: [open ? "0.0.0.0" : "127.0.0.1"],
        open: open ?? false,
      })),
      origin: {
        started: now - process.uptime,
        by: null,
        script: null,
        runtime: null,
        git: null,
        ...origin,
      },
      network: {
        ports: ports.map((port) => ({
          port,
          connections: 0,
          outside: 0,
          reachable: open ? [{ host: "192.168.1.20", vpn: false }] : [],
        })),
        related: [],
      },
    })
  ),
}

const MINUTES = 18
const STEP = 10_000
const LAST = MINUTES * 60_000

/** Example readings that end at the values above. */
export const sampleHistory: History = {
  opened: 0,
  processes: new Map(
    sample.processes.map(({ pid, memory, cpu, uptime }) => {
      const busy = cpu >= 1
      const readings = Array.from({ length: LAST / STEP + 1 }, (_, index) => {
        const left = LAST / STEP - index
        const wave = Math.sin(left / 5) * Math.sin(left / 13)
        return {
          at: index * STEP,
          memory: memory * (1 - (busy ? 0.004 * left : 0) + wave * 0.02),
          cpu: Math.max(cpu * (1 + wave * (busy ? 0.9 : 0.4)), 0),
          afterGap: false,
        }
      })
      const seen = {
        readings,
        idleSince: busy ? null : 0,
        started: LAST - uptime * 1000,
        work: 0,
        children: "",
      }
      return [pid, seen]
    })
  ),
}
