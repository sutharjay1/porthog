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
curl -fsSL https://porthog.pages.dev/install.sh | sh
```

This puts one file, `porthog`, in `~/.local/bin`. It needs a Mac with Apple
silicon. To remove it, delete that file.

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

## What it can see

Porthog only reads. It cannot stop a process and it sends nothing anywhere.
The browser view answers your own computer only, on port 7678 or on a free
port when that one is taken.

macOS hides the details of processes that belong to other users. Run
`sudo porthog` to include them.

## Work on it

You need Rust 1.88 or later and Node.js 22 or later.

```
cli/       the command, in Rust. cli/ui holds the built browser view
web/       the website and the source of the browser view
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

The website uses [Keyline icons](https://keylineicons.com) and
[Fluid Functionalism](https://www.fluidfunctionalism.com) components, with
Inter and Geist Mono under the SIL Open Font License.

[@sutharjay0 on X](https://x.com/sutharjay0)
