#!/bin/sh
set -eu
cd "$(dirname "$0")"
asset=liveupdate-android-0.12.2.aar
tmp=$(mktemp)
trap 'rm "$tmp"' EXIT
curl --fail --location --silent --show-error "https://github.com/1eedaegon/liveupdate-rs/releases/download/v0.12.2/$asset" -o "$tmp"
printf '%s  %s\n' 4d8e129598e5d909218fecb20340525c2f24cfef1c6281febbd3138d4b551999 "$tmp" | shasum -a 256 -c -
cp "$tmp" "$asset"
