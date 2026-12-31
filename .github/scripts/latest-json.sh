#!/usr/bin/env bash
# Prints latest.json, which an installed PhUninstaller reads to find the newest version.
# latest-json.sh <version> <address of the folder> <folder with the files and their .sig>
set -euo pipefail
version="$1" address="$2" folder="$3"

platforms='{}'
for pair in windows-x86_64:windows-x64.exe darwin-aarch64:macos-apple-silicon.app.tar.gz; do
  for signature in "$folder"/*"${pair#*:}".sig; do
    [ -e "$signature" ] || continue
    name="$(basename "$signature" .sig)"
    platforms="$(jq --arg target "${pair%%:*}" --arg url "$address/$name" \
      --rawfile signature "$signature" \
      '.[$target] = { url: $url, signature: ($signature | gsub("\\s"; "")) }' <<< "$platforms")"
  done
done
jq -n --arg version "$version" --argjson platforms "$platforms" '{ $version, $platforms }'
