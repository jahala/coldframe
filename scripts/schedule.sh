#!/usr/bin/env bash
# Runs coldframe every day at 09:00 in the owner's session: prune, then status, which posts a
# notification when the runners or the prune are not healthy. macOS runs a missed time when the
# Mac wakes.
#
#   scripts/schedule.sh on     installs this checkout's coldframe, and the schedule
#   scripts/schedule.sh off    stops the schedule and moves its file to the Trash
#   scripts/schedule.sh run    runs it now, as the schedule would, and shows what it wrote
set -euo pipefail
cd "$(dirname "$0")/.."

label="ai.plotplot.coldframe"
plist="$HOME/Library/LaunchAgents/$label.plist"
log="$HOME/Library/Logs/coldframe/daily.log"
session="gui/$(id -u)"

stop() {
  if launchctl print "$session/$label" >/dev/null 2>&1; then
    launchctl bootout "$session/$label"
  fi
}

case "${1:-}" in
  on)
    cargo install --locked --path . --root "$HOME/.local"
    mkdir -p "$(dirname "$plist")" "$(dirname "$log")"
    stop
    # The log holds the latest run only, so it never grows.
    cat >"$plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>$label</string>
  <key>ProgramArguments</key>
  <array>
    <string>/bin/sh</string>
    <string>-c</string>
    <string>exec &gt;"$log" 2&gt;&amp;1; "$HOME/.local/bin/coldframe" prune; "$HOME/.local/bin/coldframe" status --notify</string>
  </array>
  <key>StartCalendarInterval</key>
  <dict><key>Hour</key><integer>9</integer><key>Minute</key><integer>0</integer></dict>
  <key>ProcessType</key><string>Background</string>
</dict>
</plist>
PLIST
    plutil -lint "$plist" >/dev/null
    launchctl bootstrap "$session" "$plist"
    echo "schedule: coldframe runs every day at 09:00"
    ;;
  off)
    stop
    if [ -e "$plist" ]; then trash "$plist"; fi
    echo "schedule: off"
    ;;
  run)
    # The deadline (10 minutes) only catches a hang. macOS runs this behind all other work, so
    # on a busy Mac it takes minutes. ps, since the process first belongs to root, which kill -0
    # may not ask about.
    pid="$(launchctl kickstart -p "$session/$label")"
    for _ in $(seq 1 600); do
      ps -p "$pid" >/dev/null || break
      sleep 1
    done
    if ps -p "$pid" >/dev/null; then
      echo "schedule: still running as process $pid; it writes to $log" >&2
      exit 1
    fi
    cat "$log"
    ;;
  *)
    echo "usage: scripts/schedule.sh on | off | run" >&2
    exit 2
    ;;
esac
