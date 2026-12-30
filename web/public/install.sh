#!/bin/sh
# Installs Porthog: https://porthog.pages.dev
#
#   curl -fsSL https://porthog.pages.dev/install.sh | sh
#
# Set PORTHOG_DIR to install somewhere other than ~/.local/bin.
set -eu

# All of it is in a function, so a download that stops halfway runs nothing.
main() {
  site="${PORTHOG_SITE:-https://porthog.pages.dev}"
  dir="${PORTHOG_DIR:-$HOME/.local/bin}"

  # A shell under Rosetta calls the machine x86_64, so ask the hardware.
  if [ "$(uname -s)" != Darwin ] || [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" != 1 ]; then
    fail "Porthog runs on Macs with Apple silicon only."
  fi

  temp="$(mktemp -d)"
  trap 'rm -rf "$temp"' EXIT
  file=porthog-macos-arm64.tar.gz
  curl -fsSL "$site/download/$file" -o "$temp/$file" || fail "Could not download Porthog."
  curl -fsSL "$site/download/$file.sha256" -o "$temp/$file.sha256" || fail "Could not download the checksum."
  (cd "$temp" && shasum -a 256 -c "$file.sha256" >/dev/null 2>&1) ||
    fail "The download is damaged. Run the command again."

  tar -xzf "$temp/$file" -C "$temp" porthog
  mkdir -p "$dir"
  # Moving a new file into place is safe while an old copy still runs.
  mv -f "$temp/porthog" "$dir/porthog"
  echo "Installed $("$dir/porthog" --version) in $dir"

  case ":$PATH:" in
    *":$dir:"*) echo "Run porthog to see your ports, or porthog ui for the browser view." ;;
    *)
      echo "Your shell does not look in $dir yet. Run this once and open a new terminal:"
      echo "  echo 'export PATH=\"$dir:\$PATH\"' >> ~/.zshrc"
      ;;
  esac
}

fail() {
  echo "$1" >&2
  exit 1
}

main
