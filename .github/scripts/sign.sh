#!/usr/bin/env bash
# Signs files for the updater of PhUninstaller and checks each signature with the public key that is
# part of the app. The private key comes from TAURI_SIGNING_PRIVATE_KEY and is never printed.
# sign.sh <version> <file>...
set -euo pipefail
version="$1"
shift
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
jq -re .plugins.updater.pubkey app/src-tauri/tauri.conf.json | base64 -d > "$work/key.pub"

for file in "$@"; do
  path="$(realpath "$file")"
  (cd app && pnpm --silent tauri signer sign --app-version "$version" "$path" > /dev/null)
  base64 -d "$path.sig" > "$work/signature"
  minisign -Vq -p "$work/key.pub" -x "$work/signature" -m "$path"
  echo "Signed $file for $version"
done
