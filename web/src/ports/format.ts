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

export function count(amount: number, one: string, many: string) {
  return `${amount} ${amount === 1 ? one : many}`
}
