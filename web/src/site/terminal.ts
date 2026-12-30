import { count, formatCpu, formatMemory, formatUptime } from "@/ports/format"
import type { Process } from "@/ports/types"

/** The table that `porthog` prints, as in `print.rs`. */
export function terminalTable(processes: Process[]) {
  const rows = [
    ["PORT", "MEMORY", "CPU", "UPTIME", "PID", "PROCESS", "PROJECT"],
    ...processes.map((process) => [
      process.ports.map(({ port }) => port).join(", "),
      formatMemory(process.memory),
      formatCpu(process.cpu),
      formatUptime(process.uptime),
      String(process.pid),
      process.name,
      process.project ?? "",
    ]),
  ]
  const widths = rows[0].map((_, column) =>
    Math.max(...rows.map((row) => row[column].length))
  )
  const lines = rows.map((row) =>
    row
      .map((cell, column) =>
        column > 0 && column < 5
          ? cell.padStart(widths[column])
          : cell.padEnd(widths[column])
      )
      .join("  ")
      .trimEnd()
  )
  const ports = processes.reduce((sum, { ports }) => sum + ports.length, 0)
  const memory = processes.reduce((sum, { memory }) => sum + memory, 0)
  const summary = `${count(ports, "port", "ports")} in ${count(processes.length, "process", "processes")}, ${formatMemory(memory)}`
  return [...lines, "", summary].join("\n")
}

/** What `porthog 3000` prints for one port, as in `print.rs`. */
export function terminalDetails(process: Process) {
  const [{ port, addresses, open }] = process.ports
  const reach = open ? "Open to your network" : "Only this computer"
  const rows = [
    ["Process", process.name],
    ["Project", process.project],
    ["Memory", formatMemory(process.memory)],
    ["CPU", formatCpu(process.cpu)],
    ["Uptime", formatUptime(process.uptime)],
    ["PID", String(process.pid)],
    ["Access", `${reach} (${addresses.join(", ")})`],
    ["Folder", process.folder],
    ["Command", process.command],
  ]
  return [
    `http://localhost:${port}`,
    ...rows
      .filter(([, value]) => value)
      .map(([label, value]) => `${label?.padEnd(7)}  ${value}`),
  ].join("\n")
}
