#!/usr/bin/env bash
# Checks `coldframe status` against this Mac's own service list (docs/engineering.md, "Heavy
# tests get their own command"). It needs a Mac with runners on it, so CI does not run it.
# Every runner folder must have one row, and a runner is idle or busy exactly when launchd
# reports a process for its service. It prints counts, never a runner's name.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --locked --quiet
services="$(launchctl list)"
report="$(target/debug/coldframe status)" || [ $? -eq 1 ]

folders=0
wrong=0
for script in "$HOME"/runners/*/config.sh; do
  folder="$(dirname "$script")"
  folders=$((folders + 1))
  label="$(basename "$(cat "$folder/.service")" .plist)"
  pid="$(awk -F'\t' -v label="$label" '$3 == label { print $1 }' <<<"$services")"
  state="$(awk -v name="$(basename "$folder")" '$1 == name { print $3; exit }' <<<"$report")"
  case "$pid/$state" in
    [0-9]*/idle | [0-9]*/busy | -/stopped | -/unregistered | /stopped | /unregistered) ;;
    *) wrong=$((wrong + 1)) ;;
  esac
done
# The table sits between the first and the second blank line, under a line of headings.
rows="$(awk '/^$/ { part++; next } part == 1' <<<"$report" | tail -n +2 | wc -l | tr -d ' ')"

if [ "$folders" -eq 0 ] || [ "$rows" -ne "$folders" ] || [ "$wrong" -ne 0 ]; then
  echo "status-matches-services: $folders runner folders, $rows rows, $wrong states that differ" >&2
  exit 1
fi
echo "status-matches-services: 1 test passed: all $folders runners agree with the service list"
