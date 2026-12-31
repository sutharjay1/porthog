import { StrictMode, useEffect, useState } from "react"
import { createRoot } from "react-dom/client"

import "@/globals.css"
import { useShape } from "@/lib/shape-context"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import { Logo } from "@/ports/logo"
import { PortsView } from "@/ports/ports-view"
import { Providers } from "@/ports/providers"
import { PublicLinks } from "@/ports/public-links"
import { SettingsButton } from "@/ports/settings"
import { restoreTheme, ThemeButton } from "@/ports/theme"
import { useSnapshot } from "@/ui/use-snapshot"

function App() {
  const { snapshot, history, stopped } = useSnapshot()
  const corners = useShape()
  return (
    <div className="mx-auto flex max-w-5xl flex-col gap-10 px-4 py-5 sm:px-8">
      <header className="flex items-center justify-between">
        <Logo />
        <div className="flex items-center gap-1">
          <ThemeButton />
          <SettingsButton tunnels={snapshot?.tunnels} />
        </div>
      </header>
      <main className="flex flex-col gap-6">
        <div role="status" className="empty:hidden">
          {stopped && (
            <p
              className={cn(
                typeClass("body"),
                corners.container,
                "bg-active px-3 py-2"
              )}
            >
              Porthog has stopped, so this list is no longer current. Run{" "}
              <code className="font-mono">porthog ui</code> to start it again.
            </p>
          )}
        </div>
        {!stopped && <PublicLinks tunnels={snapshot?.tunnels} />}
        {snapshot && history ? (
          <div className={cn(stopped && "opacity-50")}>
            <PortsView snapshot={snapshot} history={history} heading="h1" />
          </div>
        ) : (
          !stopped && <Waiting />
        )}
      </main>
    </div>
  )
}

/** The first reading takes about a third of a second. A message that shows
 *  for less than that is only a flash. */
function Waiting() {
  const [late, setLate] = useState(false)
  useEffect(() => {
    const timer = setTimeout(() => setLate(true), 800)
    return () => clearTimeout(timer)
  }, [])
  return (
    late && (
      <p className={cn(typeClass("body"), "text-muted-foreground")}>
        Reading your ports
      </p>
    )
  )
}

restoreTheme()
createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <Providers>
      <App />
    </Providers>
  </StrictMode>
)
