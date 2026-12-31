import { useEffect, useEffectEvent } from "react"

/** Runs when someone presses the key alone, and not while they type. */
export function useShortcut(key: string, run: () => void) {
  const onKeyDown = useEffectEvent((event: KeyboardEvent) => {
    if (event.metaKey || event.ctrlKey || event.altKey || event.repeat) return
    const typing =
      event.target instanceof HTMLElement &&
      (event.target.isContentEditable ||
        event.target.matches("input, textarea, select"))
    if (typing || event.key.toLowerCase() !== key) return
    // The key must not end up in a field that gets the focus.
    event.preventDefault()
    run()
  })

  useEffect(() => {
    const listener = (event: KeyboardEvent) => onKeyDown(event)
    addEventListener("keydown", listener)
    return () => removeEventListener("keydown", listener)
  }, [])
}
