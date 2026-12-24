#!/usr/bin/env python3
"""Plays Termpire's Delve in a tmux pane, for the catalog preview and for tests.

  python3 -I asciiverse/drive.py SOCKET SESSION SECONDS

Walks a wide loop, the way to kite a swarm, and takes a boon when offered one.
"""
import re
import subprocess
import sys
import time

SOCKET, SESSION, SECONDS = sys.argv[1], sys.argv[2], float(sys.argv[3])
LOOP = ["d", "d", "ds", "s", "s", "sa", "a", "a", "aw", "w", "w", "wd"]


def tmux(*args):
    return subprocess.run(["tmux", "-L", SOCKET, *args], capture_output=True, text=True)


def main():
    end, step, picked = time.time() + SECONDS, 0, 0
    while time.time() < end:
        screen = tmux("capture-pane", "-p", "-t", SESSION)
        if screen.returncode:
            return
        if re.search(r"boon", screen.stdout, re.I) and re.search(r"level", screen.stdout, re.I) \
                and re.search(r"1.{0,12}3|choose", screen.stdout, re.I):
            time.sleep(1.2)  # time to read the cards
            tmux("send-keys", "-t", SESSION, str(1 + picked % 3))
            time.sleep(0.4)
            tmux("send-keys", "-t", SESSION, "Enter")
            picked += 1
            continue
        for key in LOOP[step // 3 % len(LOOP)]:
            tmux("send-keys", "-t", SESSION, key)
        step += 1
        time.sleep(0.12)


main()
