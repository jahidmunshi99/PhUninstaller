#!/usr/bin/env bash
# Prints the notes of a release: its part of CHANGELOG.md and what everybody has to know.
set -euo pipefail
version="$1"

changes="$(awk -v start="## [$version]" '
  index($0, "## [") == 1 { inside = index($0, start) == 1; next }
  inside' CHANGELOG.md)"
if [ -z "${changes//[[:space:]]/}" ]; then
  echo "CHANGELOG.md has no part for $version" >&2
  exit 1
fi

cat << END
$changes

### Before you install

- For Windows 11 (x64) and for macOS 15 or later on Apple silicon.
- The files have no paid signature. Windows and macOS warn before the first start. The [user guide](https://github.com/jahidmunshi99/PhUninstaller/blob/v$version/docs/13-USER-GUIDE.md) says what you see and how to go on.
- \`SHA256SUMS.txt\` holds the checksums of the files.
END
