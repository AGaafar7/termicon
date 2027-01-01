#!/bin/sh
# Usage: scripts/update-tap.sh 0.2.0 ../homebrew-tap
# Run after the GitHub release for that version has finished building.
set -eu
version="$1"
tap="$2"
url="https://github.com/agaafar7/termicon/releases/download/v$version/termicon-macOS-universal.tar.gz"
sha=$(curl -fsSL "$url.sha256" | awk '{print $1}')
[ "${#sha}" -eq 64 ] || { echo "no checksum found for v$version" >&2; exit 1; }
mkdir -p "$tap/Formula"
sed -e "s|/download/v[^/]*/|/download/v$version/|" \
    -e "s|sha256 \".*\".*|sha256 \"$sha\"|" \
    "$(dirname "$0")/../Formula/termicon.rb" > "$tap/Formula/termicon.rb"
echo "Wrote $tap/Formula/termicon.rb"
