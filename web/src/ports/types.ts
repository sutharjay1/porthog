/** What `/api/ports` and `porthog --json` answer with. */
export interface Snapshot {
  cores: number
  /** Bytes. */
  totalMemory: number
  system: "macos" | "linux" | "windows"
  processes: Process[]
  /** Ports in use by processes that only an administrator can see. */
  hidden: number[]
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
  /** Bytes. */
  memory: number
  /** Seconds. */
  uptime: number
  ports: Port[]
}

export interface Port {
  port: number
  addresses: string[]
  /** Other devices on the network can try to connect. */
  open: boolean
}
