#!/bin/sh
# Installs the newest mossflux release for Linux or macOS:
#   curl -fsSL https://mossflux.com/install.sh | sh
# It checks the SHA-256 sum and puts one file, mossflux, in ~/.local/bin, or in
# /usr/local/bin for root. To remove mossflux, delete that file.
set -eu

fail() {
  echo "mossflux: $1" >&2
  exit 1
}

# In a function, so that a download that stops halfway runs nothing.
main() {
  other='Use the Docker image loruorg/mossflux, or build it with Rust: cargo install mossflux-cli'
  system="$(uname -s) $(uname -m)"
  # A shell under Rosetta reports x86_64 on Apple silicon.
  if [ "$system" = 'Darwin x86_64' ] && [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ]; then
    system='Darwin arm64'
  fi
  case "$system" in
    'Linux x86_64')
      grep -qw avx2 /proc/cpuinfo || fail "the binary needs a CPU with AVX2. $other"
      target=x86_64-unknown-linux-gnu ;;
    'Linux aarch64' | 'Linux arm64') target=aarch64-unknown-linux-gnu ;;
    'Darwin arm64') target=aarch64-apple-darwin ;;
    *) fail "there is no binary for $system. $other" ;;
  esac

  if [ "$(id -u)" = 0 ]; then dir=/usr/local/bin; else dir=$HOME/.local/bin; fi
  release=https://github.com/loruorg/mossflux/releases/latest/download
  archive=mossflux-$target.tar.gz
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT

  for file in "$archive" SHA256SUMS; do
    curl -fsSL --retry 3 -o "$tmp/$file" "$release/$file" || fail "could not download $release/$file"
  done
  if command -v sha256sum >/dev/null; then sum=$(sha256sum "$tmp/$archive"); else sum=$(shasum -a 256 "$tmp/$archive"); fi
  grep -qx "${sum%% *}  $archive" "$tmp/SHA256SUMS" || fail "the SHA-256 sum of $archive is wrong, so nothing was installed. Run the command again"

  tar -xzf "$tmp/$archive" -C "$tmp" mossflux
  mkdir -p "$dir"
  new=$dir/.mossflux.new
  cp "$tmp/mossflux" "$new"
  chmod 755 "$new"
  if ! version=$("$new" --version 2>/dev/null); then
    rm -f "$new"
    fail "the binary does not run here. On Linux it needs glibc 2.28 or later, which Alpine does not have. $other"
  fi
  # A rename also replaces a mossflux that runs.
  mv -f "$new" "$dir/mossflux"

  echo "Installed $version in $dir"
  case ":$PATH:" in
    *":$dir:"*) ;;
    *) echo "Add it to your PATH: export PATH=\"$dir:\$PATH\"" ;;
  esac
}

main
