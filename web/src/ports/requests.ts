import type { Process } from "@/ports/types"

/** What `/api/actions` answers with: the programs on this system. */
export interface Offer {
  /** The name of the program that shows folders. */
  files: string | null
  apps: { id: string; name: string; kind: "terminal" | "editor" }[]
  /** Nothing starts while Porthog runs as an administrator. */
  administrator: boolean
  /** `cloudflared` is there. */
  tunnel: boolean
}

export interface Website {
  port: number
  url: string
}

const databases = /postgres|redis|mysql|mariadb|mongo|clickhouse|valkey/i
/** A process with more ports than this is no dev server. */
const PORTS_ASKED = 6

export async function readOffer(): Promise<Offer> {
  const response = await fetch("/api/actions")
  if (!response.ok) throw new Error(response.statusText)
  return response.json()
}

/** The ports of a process that a browser can open. A database would only note
 *  a broken connection in its log, so nobody asks it. */
export async function readWebsites({
  pid,
  name,
  ports,
}: Process): Promise<Website[]> {
  if (databases.test(name)) return []
  const found = await Promise.all(
    ports.slice(0, PORTS_ASKED).map(async ({ port }) => {
      const response = await fetch(`/api/website/${pid}/${port}`)
      const scheme: string | null = response.ok ? await response.json() : null
      return scheme && { port, url: `${scheme}://localhost:${port}` }
    })
  )
  return found.filter((site) => site !== null && site !== "")
}

/** Both answer with what went wrong, or null. */
export async function openFolder(pid: number, port: number, app: string) {
  const body = JSON.stringify({ pid, port, with: app })
  return answer(() => fetch("/api/open", { ...post, body }))
}

export async function setTunnel(pid: number, port: number, on: boolean) {
  const body = JSON.stringify({ pid, port, on })
  return answer(() => fetch("/api/tunnel", { ...post, body }))
}

const post = {
  method: "POST",
  headers: { "Content-Type": "application/json" },
}

async function answer(ask: () => Promise<Response>) {
  try {
    const response = await ask()
    return response.ok ? null : await response.text()
  } catch {
    return "Porthog has stopped."
  }
}
