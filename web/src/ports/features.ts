import { useSyncExternalStore } from "react"

/** What someone can turn on in the settings. All of it starts off. */
export const features = [
  {
    id: "blocks",
    title: "Block view",
    description: "Always opens with blocks. When off, the table opens.",
  },
  {
    id: "phone",
    title: "Open on phone",
    description:
      "Adds a button to an open port that shows a QR code for your phone.",
  },
] as const

export type Feature = (typeof features)[number]["id"]

const key = (id: Feature) => `porthog-feature-${id}`
/** Holds the choice when storage is off, until the page closes. */
const chosen = new Map<Feature, boolean>()
const listeners = new Set<() => void>()

function isOn(id: Feature) {
  const choice = chosen.get(id)
  if (choice !== undefined) return choice
  try {
    return localStorage.getItem(key(id)) === "on"
  } catch {
    return false
  }
}

export function setFeature(id: Feature, on: boolean) {
  chosen.set(id, on)
  try {
    localStorage.setItem(key(id), on ? "on" : "off")
  } catch {
    // The choice lasts until the page closes.
  }
  listeners.forEach((listener) => listener())
}

function subscribe(listener: () => void) {
  // Another tab has changed it.
  function onStorage() {
    chosen.clear()
    listener()
  }
  listeners.add(listener)
  addEventListener("storage", onStorage)
  return () => {
    listeners.delete(listener)
    removeEventListener("storage", onStorage)
  }
}

export function useFeature(id: Feature) {
  return useSyncExternalStore(
    subscribe,
    () => isOn(id),
    () => false
  )
}
