#!/usr/bin/python3
"""Runs a command on the computer, or its shell, in this terminal.

A terminal belongs to one session, and a shell on the computer cannot take it
over while this side holds it. So it is given up first, and Ctrl-C, job
control and the window's size then work as in any terminal.
"""

import fcntl
import os
import signal
import subprocess
import sys
import termios

SHELL = """
# LosOS opens its terminal's shells in a container.
command -v losos-terminal >/dev/null && exec losos-terminal
shell=$(getent passwd "$(id -u)" | cut -d: -f7)
# In a terminal of the computer's own: programs look theirs up by its name.
command -v script >/dev/null && SHELL=$shell exec script -qec "exec $shell -l" /dev/null
exec "$shell" -l
"""

if os.getsid(0) == os.getpid():
    signal.signal(signal.SIGHUP, signal.SIG_IGN)
    fcntl.ioctl(0, termios.TIOCNOTTY)
    signal.signal(signal.SIGHUP, signal.SIG_DFL)
command = sys.argv[1:] or ["sh", "-c", SHELL]
# Not in this one's place: the leader of a session takes a terminal over again
# when it opens one.
sys.exit(subprocess.run(["/app/bin/host-run", *command]).returncode)
