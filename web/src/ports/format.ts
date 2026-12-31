// The same rules as `print.rs`, so the page and the terminal agree.

export function formatMemory(bytes: number) {
  const mb = bytes / 1024 ** 2
  if (mb >= 1000) return `${(mb / 1024).toFixed(1)} GB`
  return `${mb.toFixed(mb >= 10 ? 0 : 1)} MB`
}

export function formatCpu(percent: number) {
  return `${percent.toFixed(1)}%`
}

export function formatUptime(seconds: number) {
  const minutes = Math.floor(seconds / 60)
  const hours = Math.floor(minutes / 60)
  const days = Math.floor(hours / 24)
  if (days > 0) return `${days}d ${hours % 24}h`
  if (hours > 0) return `${hours}h ${minutes % 60}m`
  if (minutes > 0) return `${minutes}m`
  return `${seconds}s`
}

/** The two largest units, for a sentence. */
export function formatDuration(seconds: number) {
  const minutes = Math.floor(seconds / 60)
  const hours = Math.floor(minutes / 60)
  const days = Math.floor(hours / 24)
  const parts =
    days > 0
      ? [
          count(days, "day", "days"),
          hours % 24 && count(hours % 24, "hour", "hours"),
        ]
      : hours > 0
        ? [
            count(hours, "hour", "hours"),
            minutes % 60 && count(minutes % 60, "minute", "minutes"),
          ]
        : [
            minutes > 0
              ? count(minutes, "minute", "minutes")
              : count(Math.floor(seconds), "second", "seconds"),
          ]
  return parts.filter(Boolean).join(" ")
}

/** A share of all the memory in the system. */
export function formatShare(bytes: number, total: number) {
  const percent = (bytes / total) * 100
  return percent < 0.1 ? "Under 0.1%" : `${percent.toFixed(1)}%`
}

/** Has a space that never breaks a line, for use inside sentences. */
export function formatTotal(bytes: number) {
  return `${Math.round(bytes / 1024 ** 3)}\u00a0GB`
}

/** `Today at 2:14 PM`, in the way the visitor writes times. */
export function formatStart(seconds: number, now = new Date()) {
  const start = new Date(seconds * 1000)
  const time = start.toLocaleTimeString(undefined, { timeStyle: "short" })
  const yesterday = new Date(now)
  yesterday.setDate(now.getDate() - 1)
  const isOn = (day: Date) => start.toDateString() === day.toDateString()
  if (isOn(now)) return `Today at ${time}`
  if (isOn(yesterday)) return `Yesterday at ${time}`
  const sameYear = start.getFullYear() === now.getFullYear()
  const date = start.toLocaleDateString(undefined, {
    day: "numeric",
    month: "short",
    year: sameYear ? undefined : "numeric",
  })
  return `${date} at ${time}`
}

export function count(amount: number, one: string, many: string) {
  return `${amount} ${amount === 1 ? one : many}`
}
