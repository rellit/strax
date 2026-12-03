"""End-to-end check of the spike editor on a virtual X display (Linux).

Opens copies of the test files in the real program (software renderer on
Xvfb), types, clicks and saves with xdotool, then compares the saved bytes
with what the encoding and line endings require.

Needs: Xvfb, xdotool, ImageMagick (`import`) and the generated test files.

    cargo build --release
    cargo xtask gen-testdata
    python3 -I docs/spike/e2e-xvfb.py target/release/strax testdata/generated /tmp/strax-e2e

Screenshots of each case end up in the work directory.
"""
import os
import shutil
import subprocess
import sys
import time

strax, fixtures, work = sys.argv[1:4]
os.makedirs(work, exist_ok=True)
display = ":77"
env = dict(os.environ, DISPLAY=display, ICED_BACKEND="tiny-skia")
env.pop("WAYLAND_DISPLAY", None)

xvfb = subprocess.Popen(["Xvfb", display, "-screen", "0", "1280x900x24", "-nolisten", "tcp"],
                        stderr=subprocess.DEVNULL)
time.sleep(1.0)


def xdo(*args):
    return subprocess.run(["xdotool", *args], env=env, capture_output=True, text=True).stdout.strip()


def window_title(win):
    return xdo("getwindowname", win)


def run_case(name, keys, expected):
    path = os.path.join(work, name)
    shutil.copyfile(os.path.join(fixtures, name), path)
    app = subprocess.Popen([strax, path], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    try:
        win = xdo("search", "--sync", "--name", name).splitlines()[0]
        xdo("windowfocus", "--sync", win)
        time.sleep(0.8)
        for kind, value in keys:
            if kind == "type":
                xdo("type", "--delay", "40", value)
            elif kind == "click":
                x, y = value
                xdo("mousemove", "--window", win, str(x), str(y), "click", "1")
            else:
                xdo("key", "--delay", "40", value)
            time.sleep(0.2)
        dirty_title = window_title(win)
        xdo("key", "ctrl+s")
        time.sleep(0.6)
        saved_title = window_title(win)
        shot = os.path.join(work, name + ".png")
        subprocess.run(["import", "-display", display, "-window", "root", shot], env=env)
        data = open(path, "rb").read()
        ok = data == expected
        print(f"{name}: {'OK' if ok else 'MISMATCH'}; title while dirty {dirty_title!r}, after save {saved_title!r}")
        if not ok:
            print("  expected", expected[:80].hex(" "))
            print("  got     ", data[:80].hex(" "))
        return ok
    finally:
        app.kill()
        err = app.communicate()[1].decode(errors="replace").strip()
        if err:
            print("  stderr:", err[:500])


ok = True
try:
    # UTF-8 without BOM, LF: umlauts and emoji typed at the start, Enter keeps LF.
    original = open(os.path.join(fixtures, "utf8-100k.txt"), "rb").read()
    ok &= run_case("utf8-100k.txt",
                   [("type", "Grüße 👍"), ("key", "Return")],
                   "Grüße 👍\n".encode() + original)

    # Windows-1252 with CRLF: Enter must insert CRLF, ü must be written as 0xFC.
    original = open(os.path.join(fixtures, "windows-1252.txt"), "rb").read()
    ok &= run_case("windows-1252.txt",
                   [("key", "ctrl+End"), ("type", "Müller"), ("key", "Return"), ("type", "x"),
                    ("key", "BackSpace")],
                   original + "Müller\r\n".encode("cp1252"))

    # UTF-16 LE with BOM: typed text is written as UTF-16, BOM kept.
    original = open(os.path.join(fixtures, "utf16le-bom.txt"), "rb").read()
    ok &= run_case("utf16le-bom.txt",
                   [("key", "Delete"), ("key", "Delete"), ("type", "ß"), ("key", "ctrl+z"),
                    ("key", "ctrl+y")],
                   original[:2] + "ß".encode("utf-16-le") + original[6:])

    # Mouse click: line 3, a bit right of column 10 (JetBrains Mono 15.5 px:
    # 9.3 px per cell; four-digit line numbers, 16 px padding, 24 px gap).
    cell = 15.5 * 0.6
    text_left = 16 + 4 * cell + 24
    original = open(os.path.join(fixtures, "utf8-100k.txt"), "rb").read()
    lines = original.split(b"\n")
    lines[2] = lines[2][:10] + b"Z" + lines[2][10:]
    ok &= run_case("utf8-100k.txt",
                   [("click", (round(text_left + 10.2 * cell), 16 + 2 * 29 + 14)), ("type", "Z")],
                   b"\n".join(lines))

    # End on a line of one megabyte scrolls sideways; typing appends there.
    original = open(os.path.join(fixtures, "long-line-1mb.txt"), "rb").read()
    ok &= run_case("long-line-1mb.txt", [("key", "End"), ("type", "END")],
                   original[:-1] + b"END\n")
finally:
    xvfb.kill()

sys.exit(0 if ok else 1)
