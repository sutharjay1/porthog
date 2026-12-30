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

## Changelog

Every release gets an entry. When you raise the version in `cli/Cargo.toml`, add
it at the top of [CHANGELOG.md](CHANGELOG.md), above the last one:

```md
## 0.2.0: What is new, in a few words

2027-01-31

Say what a person who uses Porthog can do now.

- **One change.** Lists, `code`, bold and [links](https://porthog.dev) work.
```

That is all. [porthog.dev/changelog](https://porthog.dev/changelog) is made from
the file at the next deploy, and the deploy stops when the version has no entry.
List a feature only in the release that has it.
