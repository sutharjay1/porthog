#!/bin/sh
# Installs Porthog: https://porthog.dev
#
#   curl -fsSL https://porthog.dev/install.sh | sh
#
# Set PORTHOG_DIR to install somewhere other than ~/.local/bin.
set -eu

# All of it is in a function, so a download that stops halfway runs nothing.
main() {
  site="${PORTHOG_SITE:-https://porthog.dev}"
  dir="${PORTHOG_DIR:-$HOME/.local/bin}"

  case "$(uname -s)" in
    Darwin) system=macos ;;
    Linux) system=linux ;;
    *) fail "Porthog runs on macOS and Linux." ;;
  esac
  case "$(uname -m)" in
    arm64 | aarch64) processor=arm64 ;;
    x86_64 | amd64) processor=x86_64 ;;
    *) fail "Porthog has no download for the $(uname -m) processor." ;;
  esac
  # A shell under Rosetta calls the machine x86_64, so ask the hardware.
  if [ $system = macos ] && [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ]; then
    processor=arm64
  fi

  temp="$(mktemp -d)"
  trap 'rm -rf "$temp"' EXIT
  file="porthog-$system-$processor.tar.gz"
  if command -v sha256sum >/dev/null; then check=sha256sum; else check="shasum -a 256"; fi
  # After a release, a server on the way can still hold the last download. It
  # has none under an address with the new checksum. The second try is for a
  # release that goes online at this moment.
  good=no
  for again in "" "&again=1"; do
    if [ -n "$again" ]; then sleep 3; fi
    curl -fsSL "$site/download/$file.sha256" -o "$temp/$file.sha256" || fail "Could not download the checksum."
    sum="$(cut -c 1-64 "$temp/$file.sha256" | head -n 1)"
    curl -fsSL "$site/download/$file?sha256=$sum$again" -o "$temp/$file" || fail "Could not download Porthog."
    if (cd "$temp" && $check -c "$file.sha256" >/dev/null 2>&1); then good=yes; break; fi
  done
  [ $good = yes ] || fail "The download is damaged. Run the command again."

  tar -xzf "$temp/$file" -C "$temp" porthog
  mkdir -p "$dir"
  # Moving a new file into place is safe while an old copy still runs.
  mv -f "$temp/porthog" "$dir/porthog"
  echo "Installed $("$dir/porthog" --version) in $dir"

  case ":$PATH:" in
    *":$dir:"*) echo "Run porthog to see your ports, or porthog ui for the browser view." ;;
    *)
      echo "Your shell does not look in $dir yet. Run this once and open a new terminal:"
      case "${SHELL:-}" in
        */fish) echo "  fish_add_path $dir" ;;
        */zsh) echo "  echo 'export PATH=\"$dir:\$PATH\"' >> ~/.zshrc" ;;
        */bash) echo "  echo 'export PATH=\"$dir:\$PATH\"' >> ~/.bashrc" ;;
        *) echo "  echo 'export PATH=\"$dir:\$PATH\"' >> ~/.profile" ;;
      esac
      ;;
  esac
}

fail() {
  echo "$1" >&2
  exit 1
}

main
