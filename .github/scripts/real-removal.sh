#!/usr/bin/env bash
# Removes real apps and puts them back. Only for the throwaway machines of the CI.
set -euo pipefail

if [ "${GITHUB_ACTIONS:-}" != true ] || [ "${RUNNER_ENVIRONMENT:-}" != github-hosted ]; then
  echo 'This removes apps, so it runs only on the machines of GitHub.' >&2
  exit 1
fi
phu="$1"

# Git for Windows and macOS have different ones.
if command -v sha256sum > /dev/null; then sha=(sha256sum); else sha=(shasum -a 256); fi

# Every file with its size and its hash, to compare before and after.
contents() { (cd "$1" && find . -type f -print0 | sort -z | xargs -0 "${sha[@]}"); }

is_listed() { "$phu" info "$1" > /dev/null 2>&1; }

last_removal() {
  "$phu" history --json | node -e '
    const { entries } = JSON.parse(require("fs").readFileSync(0, "utf8"));
    console.log(entries[0].id);'
}

# Removes the files without the uninstaller, puts everything back and compares.
there_and_back() {
  local app="$1" folder="$2"
  echo "== $app: remove, then put back"
  contents "$folder" > before.txt
  test -s before.txt
  # Without --yes nothing may happen.
  "$phu" remove "$app" --skip-uninstaller
  contents "$folder" | cmp before.txt -
  # Windows keeps a key of its own inside those of Chrome, which even administrators cannot delete.
  # Then the whole key has to stay, and everything else goes.
  "$phu" remove "$app" --yes --skip-uninstaller | tee removed.txt || true
  if grep '^left' removed.txt | grep -v '^left   HKEY_.* (denied)'; then exit 1; fi
  grep -q '^moved' removed.txt
  if [ -e "$folder" ]; then echo "$folder is still there"; exit 1; fi
  "$phu" history
  "$phu" restore "$(last_removal)"
  contents "$folder" > after.txt
  cmp before.txt after.txt
  "$phu" history
}

if [ "$RUNNER_OS" = Windows ]; then
  programs="$(cygpath "$PROGRAMFILES")"
  there_and_back 'Google Chrome' "$programs/Google/Chrome"
  "$programs/Google/Chrome/Application/chrome.exe" --version || true

  # Both uninstallers copy themselves, start the copy and end at once.
  # The slash is added in PowerShell, because Git Bash would make a path of it.
  silent() {
    WANTED="$1" SILENT="$2" pwsh -NoProfile -Command '
      $places = "HKLM:/SOFTWARE/Microsoft/Windows/CurrentVersion/Uninstall/*",
        "HKLM:/SOFTWARE/WOW6432Node/Microsoft/Windows/CurrentVersion/Uninstall/*"
      $keys = @(Get-ItemProperty $places | Where-Object DisplayName -like $env:WANTED)
      if ($keys.Count -ne 1) { throw "Not one entry for $env:WANTED" }
      $text = "$($keys[0].UninstallString) /$env:SILENT"
      Set-ItemProperty $keys[0].PSPath UninstallString $text
      $keys[0].DisplayName' | tr -d '\r'
  }
  for app in 'Mozilla Firefox*|S' 'R for Windows*|VERYSILENT'; do
    name="$(silent "${app%%|*}" "${app#*|}")"
    echo "== $name: its own uninstaller, then the leftovers"
    "$phu" remove "$name" --yes
    if is_listed "$name"; then echo "$name is still listed"; exit 1; fi
    "$phu" history
  done
else
  # The machine has nobody who could type a password.
  sudo security authorizationdb write system.privilege.admin allow
  # Something that only the helper can move.
  sudo mkdir -p '/Library/Application Support/org.mozilla.firefox'
  echo test | sudo tee '/Library/Application Support/org.mozilla.firefox/file' > /dev/null
  there_and_back 'Firefox' '/Applications/Firefox.app'
  codesign --verify --deep --strict /Applications/Firefox.app
  cat '/Library/Application Support/org.mozilla.firefox/file'
  "$phu" remove 'Google Chrome' --yes
  if is_listed 'Google Chrome'; then echo 'Chrome is still listed'; exit 1; fi
  ls "$HOME/.Trash"
  "$phu" history
fi
