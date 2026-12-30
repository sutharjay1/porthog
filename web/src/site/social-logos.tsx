import { siGithub, siX } from "simple-icons"

interface LogoProps {
  size: number
}

export function XLogo({ size }: LogoProps) {
  return (
    <svg
      viewBox="0 0 24 24"
      width={size}
      height={size}
      fill="currentColor"
      // Its lines are thin, so a little heavier to match the text.
      stroke="currentColor"
      strokeWidth={0.5}
      className="overflow-visible"
      aria-hidden
    >
      <path d={siX.path} />
    </svg>
  )
}

export function GitHubLogo({ size }: LogoProps) {
  return (
    <svg
      viewBox="0 0 24 24"
      width={size}
      height={size}
      fill="currentColor"
      aria-hidden
    >
      <path d={siGithub.path} />
    </svg>
  )
}
