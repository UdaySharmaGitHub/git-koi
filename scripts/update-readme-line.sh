#!/usr/bin/env bash
set -euo pipefail

KOI_LINE=$(cat "$KOI_OUTPUT_DIR/koi-line.txt")
export KOI_LINE

if ! awk '
  $0 == "<!-- koi-line:start -->" { start=NR }
  $0 == "<!-- koi-line:end -->"   { end=NR }
  END {
    if (!start) { print "missing <!-- koi-line:start --> marker" > "/dev/stderr"; exit 1 }
    if (!end)   { print "missing <!-- koi-line:end --> marker" > "/dev/stderr"; exit 1 }
    if (end <= start) { print "<!-- koi-line:end --> must come after <!-- koi-line:start -->" > "/dev/stderr"; exit 1 }
  }
' "$KOI_README_PATH"; then
  exit 1
fi

awk '
  $0 == "<!-- koi-line:start -->" { print; in_section=1; print ENVIRON["KOI_LINE"]; next }
  $0 == "<!-- koi-line:end -->"   { in_section=0 }
  !in_section { print }
' "$KOI_README_PATH" > "$KOI_README_PATH.tmp" \
  && mv "$KOI_README_PATH.tmp" "$KOI_README_PATH"
