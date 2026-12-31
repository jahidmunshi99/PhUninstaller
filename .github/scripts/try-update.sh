#!/usr/bin/env bash
# Updates an installed PhUninstaller on a throwaway machine, from a server on that machine and with a
# key that is made here and thrown away. A file with another signature must change nothing.
# try-update.sh <folder with the packed build> <installed program> <file that only an update changes>
#
# On Windows that file was deleted and must come back. On macOS it was added and must be gone.
set -euo pipefail
packed="$(realpath "$1")" program="$2" sign_of_old="$3"
work="$(mktemp -d)"
native() { if [ "$RUNNER_OS" = Windows ]; then cygpath -w "$1"; else echo "$1"; fi; }
is_old() {
  if [ "$RUNNER_OS" = Windows ]; then [ ! -e "$sign_of_old" ]; else [ -e "$sign_of_old" ]; fi
}
is_old || { echo 'This is not prepared as an old version'; exit 1; }

cp "$packed"/* "$work/"
if [ "$RUNNER_OS" = Windows ]; then file="$(ls "$work"/*.exe)"; else file="$(ls "$work"/*.app.tar.gz)"; fi
(
  cd app
  for key in right wrong; do
    pnpm --silent tauri signer generate --ci -p '' -w "$(native "$work/$key")" > /dev/null
  done
  TAURI_SIGNING_PRIVATE_KEY="$(cat "$work/right")" TAURI_SIGNING_PRIVATE_KEY_PASSWORD='' \
    pnpm --silent tauri signer sign --app-version 99.0.0 "$(native "$file")" > /dev/null
)
address=http://127.0.0.1:8765
.github/scripts/latest-json.sh 99.0.0 "$address" "$work" > "$work/latest.json"
.github/scripts/latest-json.sh 99.0.1 "$address" "$work" > "$work/other-version.json"
python="$(command -v python3 || command -v python)"
"$python" -m http.server 8765 --bind 127.0.0.1 --directory "$(native "$work")" &
server=$!
trap 'kill "$server" 2> /dev/null || true' EXIT
curl -sf --retry 20 --retry-connrefused --retry-delay 1 "$address/latest.json"

cargo build --locked -p phuninstaller --example try-update
update() { target/debug/examples/try-update "$address/$1" "$(cat "$work/$2.pub")" "$(native "$program")"; }
if update latest.json wrong; then echo 'A wrong signature was accepted'; exit 1; fi
if update other-version.json right; then echo 'A file of another version was accepted'; exit 1; fi
is_old || { echo 'A refused update changed something'; exit 1; }

update latest.json right
for _ in $(seq 90); do
  if ! is_old; then echo 'Updated'; exit 0; fi
  sleep 1
done
echo 'The update did not arrive'
exit 1
