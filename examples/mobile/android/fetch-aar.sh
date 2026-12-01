#!/bin/sh
set -eu
cd "$(dirname "$0")"
asset=liveupdate-android-0.12.3.aar
tmp=$(mktemp)
trap 'rm "$tmp"' EXIT
curl --fail --location --silent --show-error "https://github.com/1eedaegon/liveupdate-rs/releases/download/v0.12.3/$asset" -o "$tmp"
printf '%s  %s\n' 53ffd40d306a8b814c9134a9fcf38f14289ba0e7408b1b9dd9192b613486407d "$tmp" | shasum -a 256 -c -
cp "$tmp" "$asset"
