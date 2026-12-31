import { useEffect, useState } from "react"

import { record, type History } from "@/ports/history"
import type { Snapshot } from "@/ports/types"

const EVERY = 2000
/** Enough to know if a process stayed idle while nobody was looking. */
const EVERY_HIDDEN = 60_000

/** Asks for a new list every two seconds while someone can see the page, and
 *  once a minute while nobody can. */
export function useSnapshot() {
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null)
  const [history, setHistory] = useState<History | null>(null)
  const [stopped, setStopped] = useState(false)

  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | undefined
    let request: AbortController | undefined

    async function read() {
      clearTimeout(timer)
      request?.abort()
      const mine = (request = new AbortController())
      try {
        const response = await fetch("/api/ports", { signal: mine.signal })
        if (!response.ok) throw new Error(response.statusText)
        const next: Snapshot = await response.json()
        if (mine.signal.aborted) return
        const now = Date.now()
        setSnapshot(next)
        setHistory((before) => record(before, next, now))
        setStopped(false)
      } catch {
        if (mine.signal.aborted) return
        setStopped(true)
      }
      timer = setTimeout(read, document.hidden ? EVERY_HIDDEN : EVERY)
    }

    function onVisibility() {
      if (!document.hidden) read()
    }

    read()
    document.addEventListener("visibilitychange", onVisibility)
    return () => {
      document.removeEventListener("visibilitychange", onVisibility)
      clearTimeout(timer)
      request?.abort()
    }
  }, [])

  return { snapshot, history, stopped }
}
