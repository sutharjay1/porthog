import { useEffect, useState } from "react"

import type { Snapshot } from "@/ports/types"

const EVERY = 2000

/** Asks for a new list every two seconds while someone can see the page. */
export function useSnapshot() {
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null)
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
        setSnapshot(next)
        setStopped(false)
      } catch {
        if (mine.signal.aborted) return
        setStopped(true)
      }
      if (!document.hidden) timer = setTimeout(read, EVERY)
    }

    function onVisibility() {
      if (document.hidden) clearTimeout(timer)
      else read()
    }

    read()
    document.addEventListener("visibilitychange", onVisibility)
    return () => {
      document.removeEventListener("visibilitychange", onVisibility)
      clearTimeout(timer)
      request?.abort()
    }
  }, [])

  return { snapshot, stopped }
}
