import { useEffect } from "react"

import { Button } from "@/components/ui/button"
import { Tooltip } from "@/components/ui/tooltip"
import { icons } from "@/ports/icons"

const KEY = "porthog-theme"

function apply(dark: boolean) {
  const root = document.documentElement
  // Without this every colour on the page fades at its own speed.
  const still = document.createElement("style")
  still.textContent = "*,*::before,*::after{transition:none!important}"
  document.head.append(still)
  root.classList.toggle("dark", dark)
  void root.offsetHeight
  requestAnimationFrame(() => still.remove())
}

/** Light unless someone picked dark before. */
export function restoreTheme() {
  try {
    if (localStorage.getItem(KEY) === "dark") apply(true)
  } catch {
    // Storage can be off. The page stays light.
  }
}

function toggle() {
  const dark = !document.documentElement.classList.contains("dark")
  apply(dark)
  try {
    localStorage.setItem(KEY, dark ? "dark" : "light")
  } catch {
    // The choice lasts until the page closes.
  }
}

export function ThemeButton() {
  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      if (event.metaKey || event.ctrlKey || event.altKey || event.repeat) return
      const typing =
        event.target instanceof HTMLElement && event.target.matches("input")
      if (!typing && event.key.toLowerCase() === "d") toggle()
    }
    addEventListener("keydown", onKeyDown)
    return () => removeEventListener("keydown", onKeyDown)
  }, [])

  return (
    <Tooltip content="Light or dark" shortcut="D" side="bottom">
      <Button
        variant="ghost"
        size="icon"
        aria-label="Switch between light and dark"
        onClick={toggle}
      >
        {/* CSS picks one, because the server does not know the theme. */}
        <icons.dark size={16} className="dark:hidden" />
        <icons.light size={16} className="hidden dark:block" />
      </Button>
    </Tooltip>
  )
}
