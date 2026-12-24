#!/bin/sh
# Records the 100x30 catalog preview, asciiverse/termpire.cast
# (hub/RECORDING.md): the camp, then a Delve played by asciiverse/drive.py.
# asciinema records a tmux pane (own socket, no status line, no user config)
# that drive.py reads and plays into. Ten
# frames a second and castthin.py keep the file small. Needs asciinema 3 and tmux.
#   asciiverse/record-preview.sh target/release/termpire [out.cast] [seconds]
set -eu
binary=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
here=$(cd "$(dirname "$0")" && pwd)
out=${2:-$here/termpire.cast}
seconds=${3:-40}
home=$(mktemp -d)
sock=avrec$$
trap 'tmux -L $sock kill-server 2>/dev/null; rm -rf "$home"' EXIT
mkdir "$home/bin" && cp "$binary" "$home/bin/termpire"
cd "$home"  # nothing in the recording names a local path
export HOME="$home" XDG_STATE_HOME="$home/state" PATH="$home/bin:$PATH" \
  USER=player LOGNAME=player TERM=xterm-256color COLORTERM=truecolor LANG=C.UTF-8
TERMPIRE_FPS=10 tmux -L "$sock" -f /dev/null new-session -d -s rec -x 100 -y 30 \
  "termpire" \; set -g status off \; set -g escape-time 0 \; \
  set -ga terminal-overrides ",*:Tc"
sleep 1
(sleep 3.5
 tmux -L "$sock" send-keys -t rec Enter
 sleep 1
 python3 -I "$here/drive.py" "$sock" rec "$seconds"
 tmux -L "$sock" kill-server) &
drive=$!
asciinema rec --headless --overwrite -q --window-size 100x30 --idle-time-limit 2 \
  --capture-env "TERM,COLORTERM,LANG" --title "Termpire" \
  --command "tmux -L $sock attach -t rec" "$home/raw.cast" || true
wait "$drive" || true
python3 -I "$here/castthin.py" "$home/raw.cast" "$out"
