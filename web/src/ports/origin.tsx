import { Fact, Facts } from "@/ports/facts"
import { formatStart } from "@/ports/format"
import { icons } from "@/ports/icons"
import { RuntimeIcon } from "@/ports/process-icon"
import type { Checkout, Process } from "@/ports/types"

/** Where a process comes from. What Porthog could not find out is left out. */
export function Origin({ process }: { process: Process }) {
  const { git, started, by, script } = process.origin
  const branch = git && describeBranch(git)
  const start = [started && formatStart(started), by && `from ${by}`]
    .filter(Boolean)
    .join(" ")
  const runtime = describeRuntime(process)
  if (!branch && !start && !script && !runtime) return null
  return (
    <Facts>
      {branch && (
        <Fact name="Branch" icon={<icons.branch size={14} />}>
          {branch}
        </Fact>
      )}
      {start && (
        <Fact name="Started" icon={<icons.time size={14} />}>
          {start}
        </Fact>
      )}
      {script && (
        <Fact name="Script" icon={<icons.terminal size={14} />}>
          {script}
        </Fact>
      )}
      {runtime && (
        <Fact
          name="Runtime"
          icon={
            <RuntimeIcon name={process.origin.runtime?.name ?? ""} size={14} />
          }
        >
          {runtime}
        </Fact>
      )}
    </Facts>
  )
}

function describeBranch({ branch, commit, worktree }: Checkout) {
  const name = branch ?? (commit && `None, at commit ${commit}`)
  return name && worktree ? `${name}, in a worktree` : name
}

function describeRuntime({ name, origin: { runtime } }: Process) {
  if (runtime?.version) return `${runtime.name} ${runtime.version}`
  // The row already says `Bun`.
  return runtime?.name === name ? null : runtime?.name
}
