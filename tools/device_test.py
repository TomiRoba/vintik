#!/usr/bin/env python3
"""Plays the game on a connected device or emulator and saves screenshots.

    python tools/build_apk.py --version 0.1.0 --update-url http://10.0.2.2:8123/latest.json --out build/old.apk
    python tools/build_apk.py --version 0.1.1 --update-url http://10.0.2.2:8123/latest.json --out build/new.apk
    python tools/device_test.py play build/old.apk build/new.apk shots
    python tools/device_test.py update build/old.apk build/new.apk shots

"update" offers the new package on a local server and lets the app update
itself. 10.0.2.2 is how an emulator sees its host.
"""

import hashlib
import http.server
import json
import re
import subprocess
import sys
import threading
import time
from pathlib import Path

APP = "io.github.tomiroba.vintik"
PORT = 8123
asked = []


def adb(*args, binary=False, check=True):
    r = subprocess.run(["adb", *map(str, args)], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=120)
    if check and r.returncode:
        sys.exit(f"adb {args}: {r.stdout.decode(errors='replace')}")
    return r.stdout if binary else r.stdout.decode(errors="replace").replace("\r", "").strip()


def shell(cmd, **kw):
    return adb("shell", cmd, **kw)


class Device:
    def __init__(self, out):
        self.out = out
        out.mkdir(parents=True, exist_ok=True)
        self.api = int(shell("getprop ro.build.version.sdk"))
        self.w, self.h = map(int, re.findall(r"(\d+)x(\d+)", shell("wm size"))[-1])
        self.density = int(re.findall(r"(\d+)", shell("wm density"))[-1]) / 160
        print(f"Android API {self.api}, {self.w}x{self.h}, density {self.density}")

    def shot(self, name):
        remote = "/data/local/tmp/shot.png"
        shell(f"screencap -p {remote}")
        adb("pull", remote, self.out / f"{name}.png")

    def tap(self, x, y):
        shell(f"input tap {int(x)} {int(y)}")

    def nodes(self):
        """Texts and positions of everything on screen."""
        shell("uiautomator dump /data/local/tmp/ui.xml", check=False)
        xml = shell("cat /data/local/tmp/ui.xml", check=False)
        found = []
        for n in re.findall(r"<node [^>]*>", xml):
            a = dict(re.findall(r'([\w-]+)="([^"]*)"', n))
            b = list(map(int, re.findall(r"-?\d+", a.get("bounds", ""))))
            if len(b) == 4:
                found.append((a.get("text") or a.get("content-desc") or "", (b[0] + b[2]) / 2, (b[1] + b[3]) / 2))
        return found

    def press(self, *labels, tries=6, required=True):
        for _ in range(tries):
            for text, x, y in self.nodes():
                if text.lower() in [l.lower() for l in labels]:
                    self.tap(x, y)
                    time.sleep(1.5)
                    return True
            time.sleep(1)
        if required:
            self.shot("failed")
            self.check()
            sys.exit(f"{labels} not found, on screen: {[n[0] for n in self.nodes() if n[0]]}")
        return False

    def start(self):
        shell(f"am start -W -n {APP}/.MainActivity")

    def version(self):
        return re.search(r"versionName=(\S+)", shell(f"dumpsys package {APP}"))[1]

    def check(self):
        log = adb("logcat", "-d")
        (self.out / "logcat.txt").write_text(log, "utf-8")
        ours = [l for l in log.splitlines() if re.search(r"FATAL EXCEPTION|Fatal signal|E/Repair|E Repair|AndroidRuntime: ", l)]
        crashed = [l for l in ours if APP in l or "Repair" in l or "FATAL" in l]
        if crashed:
            sys.exit("Errors in the log:\n" + "\n".join(ours[:40]))


def serve(apk, version):
    data = apk.read_bytes()
    info = {
        "tag_name": f"v{version}",
        "assets": [{
            "name": "repair.apk", "size": len(data), "digest": "sha256:" + hashlib.sha256(data).hexdigest(),
            "browser_download_url": f"http://10.0.2.2:{PORT}/repair.apk",
        }],
    }

    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            if self.path.endswith("/update.json"):
                # Missing at first, then the app has to ask the other address.
                asked.append(self.path)
                if len(asked) == 1:
                    self.send_error(403)
                    return
            body = json.dumps(info).encode() if self.path.endswith(".json") else data
            self.send_response(200)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            # Slow enough to see the animation.
            step = len(body) if self.path.endswith(".json") else len(body) // 40 + 1
            for i in range(0, len(body), step):
                self.wfile.write(body[i:i + step])
                time.sleep(0 if step == len(body) else 0.2)

        def log_message(self, *a):
            print("server:", a[1])

    s = http.server.ThreadingHTTPServer(("0.0.0.0", PORT), Handler)
    threading.Thread(target=s.serve_forever, daemon=True).start()


def main():
    part, (old, new, out) = sys.argv[1], map(Path, sys.argv[2:5])
    d = Device(out)
    adb("uninstall", APP, check=False)
    adb("install", old)
    # Android explains full screen apps once, on top of the game.
    shell("settings put secure immersive_mode_confirmations confirmed", check=False)
    adb("logcat", "-c")
    {"play": play, "update": update}[part](d, new)
    d.check()
    print("Everything works, version", d.version())


def to_title(d):
    """Skips the film and leaves the first customer."""
    d.tap(d.w - 34 * d.density, d.h * .06)
    time.sleep(12)
    d.shot("1-customer")
    shell("input keyevent 4")
    time.sleep(8)
    d.shot("1-title")


def play(d, _):
    """The game is a single surface: it is played by position, in dp from the edges."""
    k = d.density
    # From the touch of the icon to the title.
    shell(f"am start -n {APP}/.MainActivity")
    for i in range(8):
        d.shot(f"0-start-{i}")
    time.sleep(8)
    # The first start asks who travels and shows a film, then the story begins.
    d.shot("1-hero")
    d.tap(d.w * .5, d.h - 47 * k)
    for i in range(4):
        time.sleep(3)
        d.shot(f"1-film-{i}")
    to_title(d)
    blank = (d.out / "1-title.png").stat().st_size
    if blank < 60_000:
        sys.exit(f"The title screen looks empty, {blank} bytes")
    # Start the story, skip the talk, ask for a hint.
    d.tap(d.w * .5, d.h - 118 * k)
    # The emulator draws slowly, and the customer has to walk up and put the lantern down.
    time.sleep(16)
    d.shot("2-talk")
    # The note, and its button.
    d.tap(d.w - 34 * k, d.h * .06)
    time.sleep(10)
    d.shot("2-note")
    d.tap(d.w * .5, d.h - 55 * k)
    time.sleep(10)
    d.shot("3-work")
    d.tap(d.w * .5, d.h * .45)
    time.sleep(1)
    shell(f"input swipe {d.w * .2:.0f} {d.h * .7:.0f} {d.w * .8:.0f} {d.h * .7:.0f} 600")
    time.sleep(2)
    d.shot("4-turned")
    # The back button opens the menu, then closes it.
    shell("input keyevent 4")
    time.sleep(2)
    d.shot("5-pause")
    shell("input keyevent 4")
    time.sleep(1)
    shell("input keyevent 3")
    time.sleep(2)
    d.start()
    time.sleep(3)
    d.shot("6-returned")
    shell(f"am force-stop {APP}")
    d.start()
    time.sleep(9)
    d.shot("7-restarted")
    if not shell(f"pidof {APP} || ps | grep {APP}"):
        sys.exit("The game is not running")


def update(d, new):
    serve(new, "0.1.1")
    if d.api >= 26:
        shell(f"appops set {APP} REQUEST_INSTALL_PACKAGES allow")
    else:
        shell("settings put secure install_non_market_apps 1")
        shell("settings put global install_non_market_apps 1", check=False)
    d.start()
    for i in range(3):
        time.sleep(3)
        d.shot(f"8-update-{i}")
    time.sleep(6)
    d.shot("9-install")
    for _ in range(6):
        if d.version() == "0.1.1":
            break
        d.press("Next", "Install", "Update", tries=2, required=False)
        time.sleep(3)
    if d.version() != "0.1.1":
        d.shot("failed")
        d.check()
        sys.exit("The app did not update itself")
    d.start()
    time.sleep(9)
    d.shot("10-updated")
    # The settings have a button that looks for updates.
    k = d.density
    d.tap(d.w * .5, d.h - 47 * k)
    time.sleep(5)
    to_title(d)
    d.tap(d.w - 50 * k, d.h - 56 * k)
    time.sleep(4)
    d.shot("10-settings")
    before = len(asked)
    d.tap(d.w * .5, d.h * .5 + 239 * k)
    time.sleep(5)
    d.shot("11-checked")
    if len(asked) != before + 1 or before < 2:
        sys.exit("The button did not look for updates")


if __name__ == "__main__":
    main()
