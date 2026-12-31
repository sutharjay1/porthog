/** What `/api/ports` and `porthog --json` answer with. */
export interface Snapshot {
  cores: number
  /** Bytes. */
  totalMemory: number
  system: "macos" | "linux" | "windows"
  processes: Process[]
  /** Ports in use by processes that only an administrator can see. */
  hidden: number[]
  /** Only from `/api/ports`. */
  tunnels?: Tunnel[]
}

/** A public link to a port, through Cloudflare. */
export interface Tunnel {
  pid: number
  port: number
  /** The port is public from the moment this is set. */
  url: string | null
  /** Other devices can find the address. */
  ready: boolean
  /** Why it is off again, when nobody turned it off. */
  error: string | null
}

export interface Process {
  pid: number
  name: string
  group: "dev" | "app"
  project: string | null
  folder: string | null
  command: string
  /** The icon file of an installed app. */
  icon: string | null
  /** Percent of one core, so a busy process can pass 100. */
  cpu: number
  /** Seconds of work on one core since the process started. */
  cpuTime: number
  /** Bytes. Leaves out the child processes. */
  memory: number
  children: Children
  /** Seconds. */
  uptime: number
  ports: Port[]
  origin: Origin
  network: Network
}

export interface Network {
  /** One for each port of the process, in the same order. */
  ports: PortUse[]
  /** The processes with other ports of the same project. */
  related: number[]
}

export interface PortUse {
  port: number
  /** Open TCP connections right now. Null when the system hides some. */
  connections: number | null
  /** Those that do not come from this computer. */
  outside: number | null
  /** Where another device can try to connect. */
  reachable: Reachable[]
}

export interface Reachable {
  /** Goes into a URL as it is, so IPv6 has its brackets. */
  host: string
  /** Only devices on the same VPN can use it. */
  vpn: boolean
}

/** Every process that a process started, at any depth, added up. One of them
 *  can listen on a port too, and then has a row of its own. */
export interface Children {
  pids: number[]
  cpu: number
  cpuTime: number
  memory: number
}

export interface Port {
  port: number
  addresses: string[]
  /** Other devices on the network can try to connect. */
  open: boolean
}

/** What started a process, and from where. Null when Porthog cannot tell. */
export interface Origin {
  /** Seconds since 1970. */
  started: number | null
  /** The app or tool that started it, such as `VS Code`. */
  by: string | null
  /** Such as `pnpm dev`. */
  script: string | null
  runtime: { name: string; version: string | null } | null
  git: Checkout | null
}

export interface Checkout {
  branch: string | null
  /** Set when no branch is checked out. */
  commit: string | null
  /** An extra folder that `git worktree` made. */
  worktree: boolean
}
