# Contributing

## No tracking in the tool

The `porthog` command and `porthog ui` collect nothing, now or later. That
means no analytics, no telemetry, no crash reports and no update checks. What
runs on someone's ports stays on their Mac.

- The command opens no connection to another computer.
- The browser view loads everything, fonts and icons included, from the command
  itself.
- Only the website may count visits. Its tracker is in `web/vite.config.ts`,
  which the browser view does not use. Keep it out of `web/src/ports` and
  `web/src/ui`.

The test `browser_view_only_asks_the_command` in `cli/src/server.rs` checks the
built browser view. A change that breaks this rule will not be merged.

## Before you open a pull request

Run `cargo test --manifest-path cli/Cargo.toml`, and `npx tsc --noEmit` and
`npx eslint .` in `web`. After a change to the browser view, run
`npm run build:ui` in `web` and commit `cli/ui`.
