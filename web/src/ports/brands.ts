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
  siDiscord,
  siDjango,
  siDocker,
  siDotnet,
  siElasticsearch,
  siExpo,
  siFigma,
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
  siNotion,
  siNuxt,
  siObsidian,
  siOllama,
  siOpenjdk,
  siPhp,
  siPostgresql,
  siPostman,
  siPrometheus,
  siPython,
  siRabbitmq,
  siRaycast,
  siReactrouter,
  siRedis,
  siRemix,
  siRuby,
  siRubyonrails,
  siSpotify,
  siStorybook,
  siSupabase,
  siSvelte,
  siVite,
  siWebpack,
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
  "clickhouse-server": siClickhouse,
  clickhouse: siClickhouse,
  cloudflared: siCloudflare,
  "com.docker.backend": siDocker,
  "convex-local-backend": siConvex,
  deno: siDeno,
  discord: siDiscord,
  django: siDjango,
  "docker-proxy": siDocker,
  dockerd: siDocker,
  dotnet: siDotnet,
  elasticsearch: siElasticsearch,
  expo: siExpo,
  figma: siFigma,
  flask: siFlask,
  "grafana-server": siGrafana,
  grafana: siGrafana,
  gunicorn: siGunicorn,
  java: siOpenjdk,
  jupyter: siJupyter,
  mariadb: siMariadb,
  meilisearch: siMeilisearch,
  metro: siMetro,
  mongodb: siMongodb,
  mysql: siMysql,
  "next.js": siNextdotjs,
  nginx: siNginx,
  "node.js": siNodedotjs,
  notion: siNotion,
  nuxt: siNuxt,
  obsidian: siObsidian,
  ollama: siOllama,
  "php-fpm": siPhp,
  php: siPhp,
  postgresql: siPostgresql,
  postman: siPostman,
  prometheus: siPrometheus,
  puma: siRubyonrails,
  python: siPython,
  rabbitmq: siRabbitmq,
  rails: siRubyonrails,
  raycast: siRaycast,
  react: siReactrouter,
  redis: siRedis,
  remix: siRemix,
  ruby: siRuby,
  spotify: siSpotify,
  storybook: siStorybook,
  supabase: siSupabase,
  sveltekit: siSvelte,
  uvicorn: siPython,
  vite: siVite,
  webpack: siWebpack,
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
