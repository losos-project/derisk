#!/usr/bin/env python3
"""Records a showcase video of a derisk session.

Runs `derisk session` nested in a virtual X server (Xvfb), drives it with
real input through xdotool and the agent socket, and records the screen
with ffmpeg. Needs: Xvfb, xdotool, ffmpeg, foot, neofetch, htop,
and a `derisk` built with `--features host` on PATH.

    scripts/showcase.py [OUTPUT.mp4]
"""

import os
import shutil
import subprocess
import sys
import time

from showcase_session import (
    DISPLAY, H, W, click, drag, env, focused, key, request, runtime, title_bar, type_text,
    wait_for, windows, xdo)

OUT = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else "derisk-showcase.mp4")


def main():
    procs = []
    try:
        procs.append(subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", f"{W}x{H}x24"], env=env))
        time.sleep(1.0)
        log = open(os.path.join(runtime, "session.log"), "w")
        recorder = subprocess.Popen(
            ["ffmpeg", "-loglevel", "error", "-y", "-f", "x11grab", "-draw_mouse", "0",
             "-framerate", "30", "-video_size", f"{W}x{H}", "-i", DISPLAY,
             "-c:v", "libx264", "-preset", "veryfast", "-crf", "20", "-pix_fmt", "yuv420p",
             "-movflags", "+faststart", OUT],
            env=env, stdin=subprocess.PIPE)
        procs.append(subprocess.Popen(
            ["derisk", "session", "--size", f"{W}x{H}", "--launch", "foot"],
            env=env, stdout=log, stderr=subprocess.STDOUT))
        wait_for(lambda: len(windows()) == 1)
        time.sleep(2.5)  # startup animation
        xdo("windowfocus", "--sync", subprocess.run(
            ["xdotool", "search", "--name", "^derisk$"], env=env,
            capture_output=True, text=True).stdout.split()[0])

        # 1. A real Wayland app, with derisk's title bar (buttons on the left).
        type_text("neofetch\n")
        time.sleep(2.5)

        # 2. Agent-first: from the terminal, ask the session for the Files app
        #    (an app in a process of its own) on the right half.
        type_text("derisk do open files and snap it right\n")
        wait_for(lambda: len(windows()) == 2)
        time.sleep(1.5)

        # 3. Snap Assist offers the other half: pick the terminal.
        click(W // 4, H // 2)
        time.sleep(1.0)
        type_text("htop\n")
        time.sleep(2.0)

        # 4. Browse files: click into the Files window and open a folder.
        files = next(w for w in windows() if w["app_id"] == "org.derisk.files")
        f = files["frame"]
        click(f["x"] + 300, f["y"] + 66)
        key("ctrl+a", pause=0.2)
        type_text("/usr/share\n", 45)
        time.sleep(2.0)

        # 5. The overview: workspaces, exposé, widgets; ask for the calculator.
        key("super", pause=1.5)
        type_text("open calculator and snap it top right", 40)
        key("Return", pause=2.0)
        type_text("12*(3+4)\n", 90)
        time.sleep(1.8)

        # 6. Drag a title bar to the top edge to maximize, then to a corner.
        x, y = title_bar(focused())
        drag(x, y, W // 2, 2, 1.3)
        time.sleep(1.4)
        x, y = title_bar(focused())
        drag(x, y, 3, H - 3, 1.5)
        time.sleep(1.4)

        # 7. Windows-style keyboard snapping and tiling layouts.
        key("super+Right", "super+Up", pause=1.0)
        key("super+m", pause=1.4)
        key("super+shift+m", pause=1.4)

        # 8. Settings on workspace 2, the text editor and system monitor.
        request({"method": "ask", "text": "open settings and move it to workspace 2"})
        time.sleep(1.0)
        key("super+2", pause=2.5)
        request({"method": "ask", "text": "open editor and snap it left"})
        time.sleep(1.2)
        type_text("Hello from derisk: apps, tiling and an assistant.", 40)
        time.sleep(1.0)
        request({"method": "ask", "text": "open monitor"})
        time.sleep(2.5)
        key("super+1", pause=1.5)

        # 9. The global menu lives in the top bar.
        click(200, 14)
        time.sleep(1.5)
        key("Escape", pause=0.8)

        # 10. Overview again, then pick a window from the exposé grid.
        key("super", pause=1.8)
        click(420, 420)
        time.sleep(2.0)
    finally:
        if "recorder" in locals():
            recorder.communicate(b"q", timeout=30)
        for p in reversed(procs):
            p.terminate()
            p.wait(timeout=10)
        shutil.rmtree(runtime, ignore_errors=True)
    print(OUT)


if __name__ == "__main__":
    main()
