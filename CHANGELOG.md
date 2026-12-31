# Changelog

New in Porthog, newest first. The page at
[porthog.dev/changelog](https://porthog.dev/changelog) is made from this file.
[CONTRIBUTING.md](CONTRIBUTING.md#changelog) shows how to add a release.

## 0.8.1: Two small fixes

2026-12-31

- **Upgrade.** `porthog upgrade` asks you to restart `porthog ui` only when it
  installed a new version.
- **Install.** The install line tries the download a second time when a release
  goes online at that moment.

## 0.8.0: Upgrade with one command

2026-12-31

`porthog upgrade` replaces Porthog with the newest version. It works on macOS,
Linux and Windows.

Version 0.7.0 and older do not have this command yet. To get it, run the install
line from [porthog.dev](https://porthog.dev) one more time.

- **Safe.** Porthog checks the download and starts the new version once before it
  replaces the old one. If anything goes wrong, you keep the version you have.
- **Clear.** It tells you when you already have the newest version, when there is no
  network, and what to run when you may not change the folder.
- **Private.** Porthog asks porthog.dev for a new version only when you run this
  command, and sends nothing about you or your ports. There are still no
  automatic update checks.
- **Installing right after a release.** The install line no longer fails when a
  server still holds the previous download.

## 0.7.0: Your ports as blocks

2026-12-31

The browser view now opens with blocks. The bigger the block, the more memory the
process takes, and the largest is orange.

- **Blocks or table.** Two buttons next to the search field switch between them.
  Your browser remembers which one you picked.
- **Logos.** Each block shows what runs there, such as Next.js or Cloudflare. On a
  Mac, an installed app shows its own icon. There are 12 new logos, also in the
  table.
- **Size by.** Size the blocks by memory or by CPU.
- **Search with `/`.** Press it anywhere on the page to go to the search field.
- **Faster buttons.** The buttons of an open port no longer wait half a second when
  the port is a website. For other ports, placeholders show where they will be.

## 0.6.0: Buttons in an open row

2026-12-31

Open a row in the browser view to do something with a port, not only read about
it.

- **Open in browser.** For a port that is a website.
- **Open folder.** In Finder, Files or File Explorer, or in a terminal or editor
  that you have installed.
- **Copy stop command and Copy PID.** Porthog only copies them. You run the
  command yourself.
- **Open on phone.** Turn it on in the new settings, next to the theme button. It
  shows a QR code for a phone on the same Wi-Fi. For a phone elsewhere, it can
  make a public link with Cloudflare's `cloudflared`, if you have that installed.
- **A little colour.** Icons, charts and the network warning have soft colours,
  each with one meaning.

Porthog draws the QR code on your own system. A public link is off until you
make one. While it is on, anyone who has it can open that port, and its traffic
passes through Cloudflare.

## 0.5.0: Who is using a port

2026-12-31

Open a row in the browser view to see who is connected to a port, and which
other devices can reach it.

- **Open connections.** The number of connections to each port right now, and
  how many of them come from outside your system.
- **A clearer network warning.** A port that is open to your network shows the
  addresses other devices can try, ready to copy. VPN addresses are marked. A
  firewall may still block them.
- **Same project.** Jump to the other ports of a project, such as its database
  or Storybook. Porthog links only what it can tell from the Git repository or
  the project folder.

Porthog reads all of this from your own system and asks no outside service. For
scripts, `porthog --json` has a new field per process: `network`.

## 0.4.0: More in an open row

2026-12-31

Click a row in the browser view to see where a process comes from and what it
has been doing.

- **Memory and CPU over time.** Two charts show both since you opened the page.
  Point at one to read an earlier value. The history stays in the page and is
  gone when you close it.
- **Idle time.** The row says how long the process has been idle and how much
  memory it holds meanwhile.
- **The real total.** See its share of your system's memory, and its memory
  together with all child processes.
- **Git branch.** Tell two worktrees of one project apart.
- **Start.** See the exact time, and what started the process, such as VS Code,
  Terminal or Claude.
- **Script and runtime.** See `pnpm dev` and Node.js 22.24.0 instead of only
  `next-server`.

Porthog leaves out what it cannot tell. For scripts, `porthog --json` has three
new fields per process: `cpuTime`, `children` and `origin`.

## 0.3.0: Windows

2026-12-31

Porthog now runs on Windows 10 and 11, on x86-64 and ARM64. Paste this into
PowerShell: `irm https://porthog.dev/install.ps1 | iex`

- **Every port.** Windows tells Porthog who uses each port, so none are left out.
- **Memory.** The number is the one that Task Manager shows.

## 0.2.0: Linux and Intel Macs

2026-12-31

Porthog now runs on Linux and on every Mac. The install command is the same on
all of them.

- **Linux.** It works on x86-64 and ARM64, on any distribution.
- **Macs.** Intel Macs work too, on macOS 11 or later.
- **Ports of other users.** On Linux, Porthog lists the ports it cannot see
  into, such as those of a database that runs as its own user. Run it with
  `sudo` to see what is behind them.

## 0.1.4: Every process shows its own icon

2026-12-31

You can now find a process in the browser view by its icon.

- **Apps.** An installed app shows the icon it has on your Mac.
- **Tools.** Tools such as Next.js, Vite, Docker, PostgreSQL and Redis show
  their logo.
- **Rows.** An open row and its details are now one block, and a port is
  underlined when you point at it.

Porthog also has a license now. It is open source under
[MIT](https://github.com/sutharjay1/porthog/blob/main/LICENSE).

## 0.1.3: A new logo

2026-12-31

The pig is gone. The new logo is the colon from `localhost:3000`, turned on its
side. It still looks a little like a pig's nose.

## 0.1.2: Rounded corners

2026-12-31

The browser view has rounded corners and softer icons.

## 0.1.1: An icon for each kind of process

2026-12-31

The browser view now has an icon beside each process, so you can tell a dev
server, a database, a cloud tool and an app apart. The tabs above the list have
icons too.

## 0.1.0: The first release

2026-12-31

One command shows every localhost port in use, what runs on it, and how much
memory and CPU it takes.

- `porthog` lists every port, with the largest memory first.
- `porthog 3000` shows what runs on one port.
- `porthog ui` opens the same list in your browser and keeps it current.
- `porthog --sort cpu` sorts by memory, CPU or port.
- `porthog --dev` leaves out macOS and installed apps.
- `porthog --json` prints the list for a script.
