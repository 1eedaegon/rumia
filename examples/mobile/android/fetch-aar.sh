#!/bin/sh
set -eu
cd "$(dirname "$0")"
asset=liveupdate-android-1.1.3.aar
tmp=$(mktemp)
trap 'rm "$tmp"' EXIT
curl --fail --location --silent --show-error "https://github.com/1eedaegon/liveupdate-rs/releases/download/v1.1.3/$asset" -o "$tmp"
printf '%s  %s\n' aade7ce5f1f833c0ca62cd1942453d3fbe146bca9c958a6f523038e42cb48c94 "$tmp" | shasum -a 256 -c -
cp "$tmp" "$asset"
