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
  /** Seconds of work on one core since the process started. */
  cpuTime: number
  /** Bytes. Leaves out the child processes. */
  memory: number
  children: Children
  /** Seconds. */
  uptime: number
  ports: Port[]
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
