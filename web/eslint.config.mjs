import reactHooks from "eslint-plugin-react-hooks"
import tseslint from "typescript-eslint"

import fluidGuardrails from "./fluid-guardrails/index.mjs"

export default tseslint.config(
  // The installed components come from their registry as they are.
  {
    ignores: [
      "dist/**",
      "dist-server/**",
      "fluid-guardrails/**",
      "src/components/ui/**",
      "src/hooks/**",
      "src/lib/**",
    ],
  },
  ...tseslint.configs.recommended,
  reactHooks.configs.flat.recommended,
  ...fluidGuardrails
)
