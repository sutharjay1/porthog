import { Popover } from "@base-ui/react/popover"
import { useRef, useState } from "react"

import { Button } from "@/components/ui/button"
import { Switch } from "@/components/ui/switch"
import { Tooltip } from "@/components/ui/tooltip"
import { Elevated } from "@/lib/elevated"
import { useShape } from "@/lib/shape-context"
import { typeClass } from "@/lib/type-scale"
import { cn } from "@/lib/utils"
import {
  features,
  setFeature,
  useFeature,
  type Feature,
} from "@/ports/features"
import { icons } from "@/ports/icons"
import { popupClass } from "@/ports/popup"
import { setTunnel } from "@/ports/requests"
import { useShortcut } from "@/ports/shortcut"
import type { Tunnel } from "@/ports/types"

export function SettingsButton({ tunnels = [] }: { tunnels?: Tunnel[] }) {
  const corners = useShape()
  const popup = useRef<HTMLDivElement>(null)
  const [open, setOpen] = useState(false)
  // The settings would cover the search field.
  useShortcut("/", () => setOpen(false))

  function change(id: Feature, on: boolean) {
    setFeature(id, on)
    // No link stays public without the button that made it.
    if (id === "phone" && !on)
      for (const { pid, port, error } of tunnels)
        if (!error) void setTunnel(pid, port, false)
  }

  return (
    <Popover.Root open={open} onOpenChange={setOpen}>
      <Tooltip content="Settings" side="bottom">
        <Popover.Trigger
          render={
            <Button variant="ghost" size="icon" aria-label="Settings">
              <icons.settings size={16} />
            </Button>
          }
        />
      </Tooltip>
      <Popover.Portal>
        <Popover.Positioner
          align="end"
          sideOffset={6}
          collisionPadding={16}
          className="z-[var(--z-popover,60)]"
        >
          <Popover.Popup
            ref={popup}
            initialFocus={popup}
            aria-label="Settings"
            className={popupClass}
          >
            <Elevated
              offset={2}
              shadowLevel={3}
              className={cn(
                corners.container,
                "flex w-80 max-w-[calc(100vw-2rem)] flex-col gap-2 p-1"
              )}
            >
              {features.map((feature) => (
                <Setting key={feature.id} {...feature} onChange={change} />
              ))}
            </Elevated>
          </Popover.Popup>
        </Popover.Positioner>
      </Popover.Portal>
    </Popover.Root>
  )
}

interface SettingProps {
  id: Feature
  title: string
  description: string
  onChange: (id: Feature, on: boolean) => void
}

function Setting({ id, title, description, onChange }: SettingProps) {
  const on = useFeature(id)
  return (
    // In the dark theme a switch that is off has the colour of the popup.
    <div className="flex flex-col [--accent:color-mix(in_oklab,var(--foreground)_18%,transparent)]">
      <Switch
        label={title}
        checked={on}
        onToggle={() => onChange(id, !on)}
        className="flex-row-reverse justify-between"
      />
      <p
        className={cn(
          typeClass("body"),
          "pr-14 pb-2 pl-3 text-pretty text-muted-foreground"
        )}
      >
        {description}
      </p>
    </div>
  )
}
