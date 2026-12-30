<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/logo-animated-dark.svg">
    <img src="brand/logo-animated-light.svg" alt="Porthog" height="56">
  </picture>
</h1>

Find the dev server hogging your Mac. Porthog is a Mac command that shows every
localhost port, what runs on it and how much memory it takes. Look in the
terminal or in your browser.

![Localhost ports drawn as blocks. Port 3000 takes the most memory](web/public/og.png)

## Install

```bash
curl -fsSL https://porthog.dev/install.sh | sh
```

This puts one file, `porthog`, in `~/.local/bin`. It needs a Mac with Apple
silicon. To update it, run the same line again. To remove it, delete that file.

The [changelog](CHANGELOG.md) lists what is new in each release.

## Use

| Command | What it does |
| --- | --- |
| `porthog` | Lists every port in use, largest memory first |
| `porthog ui` | Opens the same list in your browser |
| `porthog 3000` | Shows what runs on one port |
| `porthog --sort cpu` | Sorts by `memory`, `cpu` or `port` |
| `porthog --dev` | Leaves out macOS and installed apps |
| `porthog --json` | Prints the list for a script |

A process that listens on several ports takes one row, so its memory counts
once. CPU is a share of one core, so a busy process can pass 100%.

The browser view shows the icon of each app and the logo of each tool. Click a
row for its folder, its full command and who can reach the port.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/ui-dark.png">
  <img src="docs/ui-light.png" alt="The browser view with example data. The row of port 3000 is open and shows its folder and command">
</picture>

## What it can see

Porthog only reads. It cannot stop a process.
The browser view answers your own computer only, on port 7678 or on a free
port when that one is taken.

macOS hides the details of processes that belong to other users. Run
`sudo porthog` to include them.

## Privacy

Porthog collects nothing. The command and `porthog ui` have no analytics, no
telemetry and no update checks. Your ports, projects and commands never leave
your Mac.

The website, [porthog.dev](https://porthog.dev), is separate. It
counts visits and clicks on its copy buttons with [Kobbe](https://kobbe.io),
without cookies. It cannot see your ports.

## Work on it

[CONTRIBUTING.md](CONTRIBUTING.md) has the rules, and the first is no tracking
in the tool.

You need Rust 1.88 or later and Node.js 22 or later.

```
cli/       the command, in Rust. cli/ui holds the built browser view
web/       the website and the source of the browser view
docs/      the pictures in this file
brand/     the logo files. brand/build.sh draws the icons from them
scripts/   build and deploy
```

```bash
cd web && npm install
```

| Command | What it does |
| --- | --- |
| `cargo run --manifest-path cli/Cargo.toml` | Runs the command |
| `cargo test --manifest-path cli/Cargo.toml` | Runs its tests |
| `npm run dev` in `web` | Serves the website |
| `npm run build:ui` in `web` | Builds the browser view into `cli/ui` |
| `scripts/build.sh` | Builds the command, the download and the website |
| `scripts/deploy.sh` | Builds everything and deploys to Cloudflare Pages |

The command reads the kernel through `libproc` and `sysctl`, so it starts no
other program. It holds the browser view inside itself.

Found a bug or a tool without its logo?
[Open an issue](https://github.com/sutharjay1/porthog/issues). Logos are in
`web/src/ports/brands.ts`.

## License

[MIT](LICENSE). The website and the browser view use
[Keyline icons](https://keylineicons.com),
[Fluid Functionalism](https://www.fluidfunctionalism.com) components and logos
from [Simple Icons](https://simpleicons.org). Their licenses are in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

[@sutharjay0 on X](https://x.com/sutharjay0)
