"""The nested derisk session the showcase records, and its input.

Real pointer and keyboard input goes through xdotool; the agent socket says
which windows there are.
"""

import json
import os
import socket
import subprocess
import tempfile
import time

W, H = 1600, 900
DISPLAY = ":77"

runtime = tempfile.mkdtemp(prefix="derisk-showcase-")
os.chmod(runtime, 0o700)
env = dict(os.environ, DISPLAY=DISPLAY, XDG_RUNTIME_DIR=runtime)
agent = os.path.join(runtime, "derisk", "agent.sock")
pointer = [W // 2, H // 2]


def xdo(*args):
    subprocess.run(["xdotool", *map(str, args)], env=env, check=True)


def request(obj):
    with socket.socket(socket.AF_UNIX) as s:
        s.connect(agent)
        s.sendall((json.dumps(obj) + "\n").encode())
        data = b""
        while not data.endswith(b"\n"):
            chunk = s.recv(65536)
            if not chunk:
                raise ConnectionError("agent socket closed before sending a response")
            data += chunk
    return json.loads(data)


def state():
    return request({"method": "state"})["result"]


def windows():
    return state()["windows"]


def focused():
    return next(w for w in windows() if w["focused"])


def wait_for(predicate, timeout=10.0):
    end = time.time() + timeout
    while time.time() < end:
        try:
            if predicate():
                return
        except (OSError, StopIteration, KeyError, ValueError):
            pass
        time.sleep(0.1)
    raise TimeoutError("condition not met")


def glide(x, y, duration=0.7):
    """Moves the pointer smoothly (ease in-out) to x, y."""
    x0, y0 = pointer
    steps = max(1, int(duration * 60))
    for i in range(1, steps + 1):
        t = i / steps
        e = 4 * t * t * t if t < 0.5 else 1 - (-2 * t + 2) ** 3 / 2
        xdo("mousemove", int(x0 + (x - x0) * e), int(y0 + (y - y0) * e))
        time.sleep(duration / steps)
    pointer[:] = [x, y]


def click(x, y, duration=0.6):
    glide(x, y, duration)
    time.sleep(0.15)
    xdo("click", 1)


def drag(x0, y0, x1, y1, duration=1.2):
    glide(x0, y0)
    time.sleep(0.2)
    xdo("mousedown", 1)
    glide(x1, y1, duration)
    time.sleep(0.5)
    xdo("mouseup", 1)


def type_text(text, delay=55):
    xdo("type", "--delay", delay, text)


def key(*combos, pause=0.6):
    for combo in combos:
        xdo("key", combo)
        time.sleep(pause)


def title_bar(win):
    f = win["frame"]
    return f["x"] + f["w"] // 2, f["y"] + 14
