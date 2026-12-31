# Contributing

## No tracking in the tool

The `porthog` command and `porthog ui` collect nothing, now or later. That
means no analytics, no telemetry, no crash reports and no automatic update
checks. What runs on someone's ports stays on their system.

- The command opens no connection to another computer, with two exceptions. A
  public link starts only after a clear question and runs in `cloudflared`. And
  `porthog upgrade` downloads the newest version from porthog.dev, only when
  someone runs it, and sends nothing about them.
- The browser view loads everything, fonts and icons included, from the command
  itself.
- Only the website may count visits. Its tracker is in `web/vite.config.ts`,
  which the browser view does not use. Keep it out of `web/src/ports` and
  `web/src/ui`.

The test `browser_view_only_asks_the_command` in `cli/src/server.rs` checks the
built browser view. `scripts/check.py` runs the finished program on every system
and fails when it talks to another computer. `scripts/check-upgrade.py` checks what
`porthog upgrade` asks for. A change that breaks this rule will
not be merged.

## Before you open a pull request

Run `cargo test --manifest-path cli/Cargo.toml`, and `npx tsc --noEmit` and
`npx eslint .` in `web`. After a change to the browser view, run
`npm run build:ui` in `web` and commit `cli/ui`.

GitHub then builds the change on every system Porthog supports, tries it against
real servers with `scripts/check.py`, and runs the installer.

What a system does differently is in `cli/src/system`, one file each. The tests
in `mod.rs` there run on all of them.

## Release

Raise the version in `cli/Cargo.toml` and add it to the changelog. After the
merge, push a tag such as `v0.2.0`. GitHub builds the downloads. Then
`scripts/deploy.sh` puts them on the website.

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
