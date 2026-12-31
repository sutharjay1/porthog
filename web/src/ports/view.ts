/** The two ways to see the ports, in the order of the toggle. */
export const views = ["blocks", "table"] as const

export type View = (typeof views)[number]

/** What someone sees who has not picked one yet. */
const FIRST: View = "blocks"
const KEY = "porthog-view"

export function readView(): View {
  try {
    const saved = localStorage.getItem(KEY)
    return views.find((view) => view === saved) ?? FIRST
  } catch {
    // Storage can be off.
    return FIRST
  }
}

export function saveView(view: View) {
  try {
    localStorage.setItem(KEY, view)
  } catch {
    // The choice lasts until the page closes.
  }
}
