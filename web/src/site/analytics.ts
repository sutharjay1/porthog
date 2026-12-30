declare global {
  interface Window {
    kobbe?: { track?: (name: string, props?: Record<string, string>) => void }
  }
}

/** Does nothing when the tracker is absent: in development, with an ad
 *  blocker, or when the visitor asks not to be tracked. */
export function trackCopy(what: "install") {
  try {
    window.kobbe?.track?.("copied", { what })
  } catch {
    // Counting a copy must never break it.
  }
}
