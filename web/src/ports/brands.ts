import {
  siAngular,
  siApple,
  siAstro,
  siBun,
  siCaddy,
  siClaude,
  siClickhouse,
  siCloudflare,
  siCloudflareworkers,
  siConvex,
  siDeno,
  siDjango,
  siDocker,
  siElasticsearch,
  siExpo,
  siFlask,
  siGrafana,
  siGunicorn,
  siJupyter,
  siMariadb,
  siMeilisearch,
  siMetro,
  siMongodb,
  siMysql,
  siNextdotjs,
  siNginx,
  siNodedotjs,
  siNuxt,
  siOllama,
  siPostgresql,
  siPrometheus,
  siPython,
  siRabbitmq,
  siReactrouter,
  siRedis,
  siRemix,
  siRubyonrails,
  siStorybook,
  siSupabase,
  siSvelte,
  siVite,
  type SimpleIcon,
} from "simple-icons"

import type { Process, Snapshot } from "@/ports/types"

/** The official logo of a tool, by the first word of its process name. */
const logos: Record<string, SimpleIcon> = {
  angular: siAngular,
  astro: siAstro,
  bun: siBun,
  caddy: siCaddy,
  claude: siClaude,
  clickhouse: siClickhouse,
  "clickhouse-server": siClickhouse,
  cloudflared: siCloudflare,
  "convex-local-backend": siConvex,
  deno: siDeno,
  django: siDjango,
  dockerd: siDocker,
  "docker-proxy": siDocker,
  "com.docker.backend": siDocker,
  elasticsearch: siElasticsearch,
  expo: siExpo,
  flask: siFlask,
  grafana: siGrafana,
  "grafana-server": siGrafana,
  gunicorn: siGunicorn,
  jupyter: siJupyter,
  mariadb: siMariadb,
  meilisearch: siMeilisearch,
  metro: siMetro,
  mongodb: siMongodb,
  mysql: siMysql,
  "next.js": siNextdotjs,
  nginx: siNginx,
  "node.js": siNodedotjs,
  nuxt: siNuxt,
  ollama: siOllama,
  postgresql: siPostgresql,
  prometheus: siPrometheus,
  puma: siRubyonrails,
  python: siPython,
  rabbitmq: siRabbitmq,
  rails: siRubyonrails,
  react: siReactrouter,
  redis: siRedis,
  remix: siRemix,
  storybook: siStorybook,
  supabase: siSupabase,
  sveltekit: siSvelte,
  uvicorn: siPython,
  vite: siVite,
  workerd: siCloudflareworkers,
  wrangler: siCloudflare,
}

const macos = /^\/(System|usr\/libexec|usr\/sbin)\//

export function logoNamed(name: string): SimpleIcon | undefined {
  return logos[name.toLowerCase().split(" ")[0]]
}

export function logoOf(
  { name, command }: Process,
  system: Snapshot["system"]
): SimpleIcon | undefined {
  const logo = logoNamed(name)
  return (
    logo ?? (system === "macos" && macos.test(command) ? siApple : undefined)
  )
}

/** Undefined for a logo so dark that it would vanish on a dark page. It then
 *  takes the color of the text. */
export function colorOf({ hex }: SimpleIcon): string | undefined {
  const [red, green, blue] = [0, 2, 4].map((at) =>
    parseInt(hex.slice(at, at + 2), 16)
  )
  const brightness = 0.299 * red + 0.587 * green + 0.114 * blue
  return brightness < 60 ? undefined : `#${hex}`
}
