#!/usr/bin/env bash
# Removes real apps and leftovers, and puts them back. Only for the throwaway machines of the CI.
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

# Takes one place of a scan and puts it back. $1 is "leftovers", "cleanup" or "extensions".
take_and_return() {
  local scan="$1" file="$2" place="$2"
  if [ "$RUNNER_OS" = Windows ]; then place="$(cygpath -w "$2")"; fi
  echo "== $scan: take $place, then put it back"
  # Without --yes nothing may happen.
  "$phu" "$scan" --take "$place" | grep -F "[x] $place"
  test -e "$file"
  "$phu" "$scan" --take "$place" --yes | grep -F "moved  $place"
  if [ -e "$file" ]; then echo "$file is still there"; exit 1; fi
  "$phu" restore "$(last_removal)"
  test -e "$file"
}

# Lists everything, for a person to judge. Then takes what this script has made itself.
look_around() {
  time "$phu" leftovers --expert
  time "$phu" cleanup
  time "$phu" extensions
  time "$phu" startup
}

# Tells what the list says about one startup item: on or off.
startup_state() {
  "$phu" startup --json | NAME="$1" node -e '
    const rows = JSON.parse(require("fs").readFileSync(0, "utf8"));
    const found = rows.filter((row) => row.name === process.env.NAME);
    if (found.length !== 1) throw new Error(`${found.length} items`);
    console.log(found[0].state);'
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

  # What Firefox would have made again after its removal.
  data="$(cygpath "$APPDATA")/Mozilla Firefox"
  dumps="$(cygpath "$LOCALAPPDATA")/CrashDumps"
  mkdir -p "$data" "$dumps"
  echo test > "$data/file"
  echo test > "$dumps/phu-test.dmp"
  look_around
  take_and_return leftovers "$data"
  take_and_return cleanup "$dumps/phu-test.dmp"
  downloads="$(cygpath "$USERPROFILE")/Downloads"
  mkdir -p "$downloads"
  echo test | tee "$downloads/phu-test-setup.exe" > "$downloads/phu-test.txt"
  take_and_return extensions "$downloads/phu-test-setup.exe"
  if "$phu" extensions | grep phu-test.txt; then echo 'A document is listed'; exit 1; fi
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

  data="$HOME/Library/Application Support/Google Chrome"
  settings="$HOME/Library/Preferences/com.example.phu-test.plist"
  cache="$HOME/Library/Caches/com.example.phu-test"
  mkdir -p "$data" "$cache"
  echo test | tee "$data/file" "$cache/file" > "$settings"
  look_around
  take_and_return leftovers "$data"
  take_and_return leftovers "$settings"
  take_and_return cleanup "$cache"
  mkdir -p "$HOME/Downloads"
  echo test > "$HOME/Downloads/phu-test.dmg"
  take_and_return extensions "$HOME/Downloads/phu-test.dmg"
  sudo mkdir -p '/Library/Screen Savers/phu-test.saver/Contents'
  take_and_return extensions '/Library/Screen Savers/phu-test.saver'

  # launchd itself must refuse to start what was switched off.
  agent="$HOME/Library/LaunchAgents/com.example.phu-agent.plist"
  daemon='/Library/LaunchDaemons/com.example.phu-daemon.plist'
  job() {
    cat << END
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>Label</key><string>$1</string>
<key>ProgramArguments</key><array><string>/bin/sleep</string><string>600</string></array>
<key>RunAtLoad</key><true/>
</dict></plist>
END
  }
  mkdir -p "$(dirname "$agent")"
  job com.example.phu-agent > "$agent"
  job com.example.phu-daemon | sudo tee "$daemon" > /dev/null
  switch_and_start() {
    local name="$1" domain="$2" file="$3"
    echo "== $name: off, then on"
    test "$(startup_state "$name")" = on
    "$phu" startup --off "$name"
    test "$(startup_state "$name")" = off
    launchctl print-disabled "$domain" | grep "$name"
    if sudo launchctl bootstrap "$domain" "$file"; then echo 'It started'; exit 1; fi
    "$phu" startup --on "$name"
    test "$(startup_state "$name")" = on
    sudo launchctl bootstrap "$domain" "$file"
    sudo launchctl bootout "$domain/$name"
    test -e "$file"
  }
  switch_and_start com.example.phu-agent "gui/$(id -u)" "$agent"
  switch_and_start com.example.phu-daemon system "$daemon"
fi
