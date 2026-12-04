#!/usr/bin/env python3
"""Builds the Strax logo as vector files from the original drawing.

The original (`strax-logo-original.webp`, 2000 x 2000 pixels) is the
reference. The mark (page, fold, speed streaks, text lines, cursor) is
rebuilt here from measured shapes, so its edges are clean at every size.
The word "Strax" is traced from the original with potrace.

Writes:
  strax-mark.svg        the mark alone, in the blues of the original
  strax-logo.svg        mark and word for light backgrounds
  strax-logo-dark.svg   the same with a light word, for dark backgrounds
  crates/strax-app/src/logo.rs, between the GENERATED markers: the mark's
                        shapes, which Strax draws in the colours of the theme

and the program icon in assets/icon/, the mark centred on a square:
  strax.svg             the icon as a vector file
  strax.ico             Windows: 16 to 256 pixels; build.rs links it into
                        strax.exe
  strax.icns            macOS: 16 to 1024 pixels, for a future app bundle
  hicolor/              Linux: PNG files and the SVG in the layout of the
                        icon theme, ready to copy to share/icons/
  strax-64.rgba         the 64-pixel icon as raw RGBA bytes, which Strax
                        hands its windows without decoding anything

Below 24 pixels the icon leaves out the text cursor: its stroke would be
a quarter of a pixel and only smudge the page.

Needs Python 3 with Pillow, potrace, rsvg-convert (librsvg) and rustfmt.
Run it from anywhere:
  python3 assets/logo/generate.py
"""

import math
import re
import struct
import subprocess
import tempfile
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
ORIGINAL = HERE / "strax-logo-original.webp"
RUST = ROOT / "crates" / "strax-app" / "src" / "logo.rs"
ICON = ROOT / "assets" / "icon"

# The page leans like italic type: x moves left by SKEW per pixel downwards,
# around the middle of the page.
SKEW = 0.19
PIVOT_Y = 790.0

# Measured on the original, in its pixels, before leaning.
OUTER = (611.0, 332.5, 1527.0, 1248.5)  # left, top, right, bottom
FRAME = 77.0
INNER = (OUTER[0] + FRAME, OUTER[1] + FRAME, OUTER[2] - FRAME, OUTER[3] - FRAME)
TOP_STREAK = (593.5, 669.5)
MIDDLE_STREAK = (772.0, 848.0)
BOTTOM_STREAK = (946.5, 1016.5)
# Each streak fades in from the left: transparent at the first x, fully
# coloured at the second (upright pixels). It starts where it is
# transparent.
STREAK_FADE = {"top": (290.0, 555.0), "middle": (215.0, 475.0), "bottom": (320.0, 555.0)}
# The frame's own stubs of the upper and lower streak start where the
# streaks are fully coloured, so the streaks cover them.
STUB_START = {"top": 600.0, "bottom": 560.0}
# The upper and lower streak end inside the frame's left side; the middle
# one ends round, a little inside the page.
STREAK_END = 650.0
MIDDLE_END = 665.0
# The folded corner, upright: the fold starts on the top edge and runs at
# 45 degrees; the flap hangs down to FLAP_BOTTOM.
FOLD_START_X = 1295.0
FLAP_LEFT_X = 1294.0
FLAP_BOTTOM = 602.0
# Text lines: centre y, left and right end of the line before leaning,
# thickness.
LINES = [(696.0, 826.0, 1315.0), (841.5, 823.0, 1315.0), (987.0, 823.0, 1051.0)]
LINE_WIDTH = 62.0
# The text cursor (I-beam), before leaning.
CURSOR_X = 1153.0
CURSOR_TOP = 928.5
CURSOR_BOTTOM = 1069.5
CURSOR_HALF_WIDTH = 40.0
CURSOR_WIDTH = 22.0

# The mark's own frame in original pixels; one unit is 10 pixels.
MARK_ORIGIN = (210.0, 320.0)
MARK_SIZE = (137.0, 94.0)
SCALE = 0.1

# The word: traced below this line of the original.
WORD_TOP = 1300
# Frame of the whole logo in original pixels.
LOGO_ORIGIN = (200.0, 310.0)
LOGO_SIZE = (159.0, 147.0)

BLUE_LIGHT = "#00AEFF"
BLUE_DEEP = "#0040DC"
CURSOR_BLUE = "#0063FC"
PAGE_TOP = "#F8FAFF"
PAGE_BOTTOM = "#E8EFFB"
LINE_LIGHT = "#8C9DB8"
LINE_DARK = "#5E7093"
WORD = "#161C2C"
WORD_ON_DARK = "#E8EDF6"


def lean(x, y):
    """An upright point of the page, leaned like italic type."""
    return (x - SKEW * (y - PIVOT_Y), y)


def upright(x, y):
    """The upright point that leans to (x, y)."""
    return (x + SKEW * (y - PIVOT_Y), y)


def rounded_polygon(corners):
    """Path data for a closed polygon of upright (x, y, radius) corners,
    rounded with circular arcs and then leaned. Returns a list of
    ("M"|"L"|"C"|"Z", points) in original pixels."""
    count = len(corners)
    pieces = []
    for index, (x, y, radius) in enumerate(corners):
        px, py, _ = corners[index - 1]
        nx, ny, _ = corners[(index + 1) % count]
        into = unit(x - px, y - py)
        out = unit(nx - x, ny - y)
        if radius == 0:
            pieces.append(((x, y), None, None, (x, y)))
            continue
        turn = math.acos(max(-1.0, min(1.0, into[0] * out[0] + into[1] * out[1])))
        reach = radius * math.tan(turn / 2)
        handle = 4 / 3 * math.tan(turn / 4) * radius
        start = (x - into[0] * reach, y - into[1] * reach)
        end = (x + out[0] * reach, y + out[1] * reach)
        first = (start[0] + into[0] * handle, start[1] + into[1] * handle)
        second = (end[0] - out[0] * handle, end[1] - out[1] * handle)
        pieces.append((start, first, second, end))
    commands = [("M", [lean(*pieces[0][3])])]
    for start, first, second, end in pieces[1:] + pieces[:1]:
        commands.append(("L", [lean(*start)]))
        if first is not None:
            commands.append(("C", [lean(*first), lean(*second), lean(*end)]))
    commands.append(("Z", []))
    return commands


def unit(dx, dy):
    length = math.hypot(dx, dy)
    return (dx / length, dy / length)


def frame_corners():
    left, top, right, bottom = OUTER
    inner_left, inner_top, inner_right, inner_bottom = INNER
    fold_start = upright(FOLD_START_X, top)
    # The 45-degree fold meets the leaning right edge.
    fold_y = (right + SKEW * PIVOT_Y - FOLD_START_X + top) / (1 + SKEW)
    fold_end = upright(FOLD_START_X + fold_y - top, fold_y)
    return [
        (left, top, 165),
        (*fold_start, 20),
        (*fold_end, 40),
        (right, bottom, 140),
        (left, bottom, 190),
        (left, BOTTOM_STREAK[1], 4),
        (*upright(STUB_START["bottom"], BOTTOM_STREAK[1]), 0),
        (*upright(STUB_START["bottom"], BOTTOM_STREAK[0]), 0),
        (inner_left, BOTTOM_STREAK[0], 10),
        (inner_left, inner_bottom, 120),
        (inner_right, inner_bottom, 100),
        (inner_right, FLAP_BOTTOM, 4),
        (*upright(FLAP_LEFT_X, FLAP_BOTTOM), 70),
        (*upright(FLAP_LEFT_X, inner_top), 4),
        (inner_left, inner_top, 100),
        (inner_left, TOP_STREAK[1], 8),
        (*upright(STUB_START["top"], TOP_STREAK[1]), 0),
        (*upright(STUB_START["top"], TOP_STREAK[0]), 0),
        (left, TOP_STREAK[0], 6),
    ]


def page_corners():
    # A little larger than the opening, so no gap shows under the frame.
    grow = 12.0
    left, top, right, bottom = INNER
    left, top, right, bottom = left - grow, top - grow, right + grow, bottom + grow
    flap_left = FLAP_LEFT_X + grow
    flap_bottom = FLAP_BOTTOM - grow
    return [
        (left, top, 100 + grow),
        (*upright(flap_left, top), 0),
        (*upright(flap_left, flap_bottom), 70 - grow),
        (right, flap_bottom, 0),
        (right, bottom, 100 + grow),
        (left, bottom, 120 + grow),
    ]


STREAKS = {"top": TOP_STREAK, "middle": MIDDLE_STREAK, "bottom": BOTTOM_STREAK}


def streak_corners(name):
    top, bottom = STREAKS[name]
    start = STREAK_FADE[name][0]
    if name == "middle":
        radius = (bottom - top) / 2
        end, top_radius, bottom_radius = MIDDLE_END + radius, radius, radius
    else:
        end, top_radius, bottom_radius = STREAK_END, 0, 0
    return [
        (*upright(start, top), 0),
        (end, top, top_radius),
        (end, bottom, bottom_radius),
        (*upright(start, bottom), 0),
    ]


def line_commands():
    commands = []
    for y, start, end in LINES:
        commands.append(("M", [lean(start, y)]))
        commands.append(("L", [lean(end, y)]))
    return commands


def cursor_commands():
    x, top, bottom, half = CURSOR_X, CURSOR_TOP, CURSOR_BOTTOM, CURSOR_HALF_WIDTH
    return [
        ("M", [lean(x - half, top)]),
        ("L", [lean(x + half, top)]),
        ("M", [lean(x, top)]),
        ("L", [lean(x, bottom)]),
        ("M", [lean(x - half, bottom)]),
        ("L", [lean(x + half, bottom)]),
    ]


def path_data(commands, origin):
    """SVG path data in units of the frame that starts at `origin`."""
    parts = []
    for name, points in commands:
        coordinates = " ".join(
            f"{number((x - origin[0]) * SCALE)} {number((y - origin[1]) * SCALE)}"
            for x, y in points
        )
        parts.append(f"{name}{coordinates}" if coordinates else name)
    return " ".join(parts)


def number(value):
    text = f"{value:.2f}".rstrip("0").rstrip(".")
    return "0" if text in ("-0", "") else text


def x_in(origin, x):
    return number((x - origin[0]) * SCALE)


def shapes(origin):
    """The mark's shapes as path data in the frame at `origin`."""
    return {
        "frame": path_data(rounded_polygon(frame_corners()), origin),
        "streaks": {name: path_data(rounded_polygon(streak_corners(name)), origin) for name in STREAKS},
        "page": path_data(rounded_polygon(page_corners()), origin),
        "lines": path_data(line_commands(), origin),
        "cursor": path_data(cursor_commands(), origin),
    }


def traced_word(origin):
    """The word "Strax" traced from the original as path data."""
    image = Image.open(ORIGINAL).convert("L")
    width, height = image.size
    word = image.crop((0, WORD_TOP, width, height))
    bitmap = word.point(lambda value: 0 if value < 128 else 255).convert("1")
    with tempfile.TemporaryDirectory() as folder:
        source = Path(folder) / "word.pbm"
        target = Path(folder) / "word.svg"
        bitmap.save(source)
        subprocess.run(
            ["potrace", "--svg", "--flat", "--alphamax", "1.0", "--opttolerance", "0.2",
             "--turdsize", "20", "--unit", "10", "--output", str(target), str(source)],
            check=True,
        )
        svg = target.read_text()
    transform = re.search(r'translate\(([-\d.]+),([-\d.]+)\) scale\(([-\d.]+),([-\d.]+)\)', svg)
    shift_x, shift_y, scale_x, scale_y = (float(value) for value in transform.groups())
    data = " ".join(re.findall(r'<path d="([^"]+)"', svg))

    def place(x, y):
        # potrace's frame, then the crop, then the logo frame.
        page_x = shift_x + scale_x * x
        page_y = shift_y + scale_y * y + WORD_TOP
        return ((page_x - origin[0]) * SCALE, (page_y - origin[1]) * SCALE)

    return absolute_path(data, place)


def absolute_path(data, place):
    """Rewrites potrace's path data (M, m, c, l, z) as absolute M, C, L, Z
    through `place`."""
    tokens = re.findall(r"[MmCcLlZz]|-?\d+(?:\.\d+)?", data)
    out = []
    x = y = start_x = start_y = 0.0
    command = None
    index = 0
    while index < len(tokens):
        token = tokens[index]
        if token in "MmCcLlZz":
            command = token
            index += 1
            if command in "Zz":
                out.append("Z")
                x, y = start_x, start_y
            continue
        values = []
        needed = 6 if command in "Cc" else 2
        while len(values) < needed:
            values.append(float(tokens[index]))
            index += 1
        if command in "Mm":
            if command == "m":
                x, y = x + values[0], y + values[1]
            else:
                x, y = values
            start_x, start_y = x, y
            out.append("M" + pair(place(x, y)))
            command = "l" if command == "m" else "L"
        elif command in "Ll":
            x, y = (x + values[0], y + values[1]) if command == "l" else values
            out.append("L" + pair(place(x, y)))
        else:
            if command == "c":
                points = [(x + values[i], y + values[i + 1]) for i in (0, 2, 4)]
            else:
                points = [(values[i], values[i + 1]) for i in (0, 2, 4)]
            x, y = points[2]
            out.append("C" + " ".join(pair(place(*point)) for point in points))
    return "".join(out)


def pair(point):
    return f"{number(point[0])} {number(point[1])}"


def mark_svg_body(origin, cursor=True):
    """The mark's shapes with the colours of the original, for SVG; without
    the text cursor if `cursor` is false."""
    shape = shapes(origin)
    left, top, right, bottom = OUTER
    fades = "".join(
        f"""    <linearGradient id="{name}-fade" gradientUnits="userSpaceOnUse" x1="{x_in(origin, start)}" y1="0" x2="{x_in(origin, end)}" y2="0">
      <stop offset="0" stop-color="#000"/>
      <stop offset="1" stop-color="#FFF"/>
    </linearGradient>
    <mask id="{name}-mask" maskUnits="userSpaceOnUse" x="-10" y="-10" width="200" height="200">
      <rect x="-10" y="-10" width="200" height="200" fill="url(#{name}-fade)"/>
    </mask>
"""
        for name, (start, end) in STREAK_FADE.items()
    )
    streaks = "".join(
        f"""  <path d="{data}" fill="url(#blue)" mask="url(#{name}-mask)"/>\n"""
        for name, data in shape["streaks"].items()
    )
    cursor_path = (
        f"""  <path d="{shape['cursor']}" fill="none" stroke="{CURSOR_BLUE}" stroke-width="{number(CURSOR_WIDTH * SCALE)}" stroke-linecap="round"/>\n"""
        if cursor
        else ""
    )
    return f"""  <defs>
    <linearGradient id="blue" gradientUnits="userSpaceOnUse" x1="{x_in(origin, 650)}" y1="{number((330 - origin[1]) * SCALE)}" x2="{x_in(origin, 1500)}" y2="{number((1250 - origin[1]) * SCALE)}">
      <stop offset="0" stop-color="{BLUE_LIGHT}"/>
      <stop offset="1" stop-color="{BLUE_DEEP}"/>
    </linearGradient>
    <linearGradient id="page" gradientUnits="userSpaceOnUse" x1="0" y1="{number((top - origin[1]) * SCALE)}" x2="0" y2="{number((bottom - origin[1]) * SCALE)}">
      <stop offset="0" stop-color="{PAGE_TOP}"/>
      <stop offset="1" stop-color="{PAGE_BOTTOM}"/>
    </linearGradient>
    <linearGradient id="lines" gradientUnits="userSpaceOnUse" x1="{x_in(origin, 780)}" y1="0" x2="{x_in(origin, 1350)}" y2="0">
      <stop offset="0" stop-color="{LINE_LIGHT}"/>
      <stop offset="1" stop-color="{LINE_DARK}"/>
    </linearGradient>
{fades}  </defs>
  <path d="{shape['page']}" fill="url(#page)"/>
  <path d="{shape['lines']}" fill="none" stroke="url(#lines)" stroke-width="{number(LINE_WIDTH * SCALE)}" stroke-linecap="round"/>
{cursor_path}  <path d="{shape['frame']}" fill="url(#blue)"/>
{streaks}"""


def write_svgs():
    mark = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {number(MARK_SIZE[0])} {number(MARK_SIZE[1])}">
  <title>Strax</title>
{mark_svg_body(MARK_ORIGIN)}</svg>
"""
    (HERE / "strax-mark.svg").write_text(mark)
    word = traced_word(LOGO_ORIGIN)
    for name, color in (("strax-logo.svg", WORD), ("strax-logo-dark.svg", WORD_ON_DARK)):
        logo = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {number(LOGO_SIZE[0])} {number(LOGO_SIZE[1])}">
  <title>Strax</title>
{mark_svg_body(LOGO_ORIGIN)}  <path d="{word}" fill="{color}"/>
</svg>
"""
        (HERE / name).write_text(logo)


def write_rust():
    shape = shapes(MARK_ORIGIN)
    streaks = "".join(
        f"""    Streak {{
        path: "{shape['streaks'][name]}",
        fade: ({float_literal((start - MARK_ORIGIN[0]) * SCALE)}, {float_literal((end - MARK_ORIGIN[0]) * SCALE)}),
    }},
"""
        for name, (start, end) in STREAK_FADE.items()
    )
    block = f"""// GENERATED by assets/logo/generate.py; do not edit by hand.
/// Width of the mark's frame in path units.
pub const WIDTH: f32 = {float_literal(MARK_SIZE[0])};
/// Height of the mark's frame in path units.
pub const HEIGHT: f32 = {float_literal(MARK_SIZE[1])};
/// The frame of the page with the fold.
pub const FRAME: &str = "{shape['frame']}";
/// The speed streaks, top to bottom.
pub const STREAKS: [Streak; 3] = [
{streaks}];
/// The page inside the frame; the frame covers its edge.
pub const PAGE: &str = "{shape['page']}";
/// The three lines of text, drawn as strokes of [`LINE_WIDTH`].
pub const LINES: &str = "{shape['lines']}";
/// The text cursor, drawn as strokes of [`CURSOR_WIDTH`].
pub const CURSOR: &str = "{shape['cursor']}";
/// Stroke width of the lines of text.
pub const LINE_WIDTH: f32 = {float_literal(LINE_WIDTH * SCALE)};
/// Stroke width of the text cursor.
pub const CURSOR_WIDTH: f32 = {float_literal(CURSOR_WIDTH * SCALE)};
// END GENERATED
"""
    text = RUST.read_text()
    start = text.index("// GENERATED by assets/logo/generate.py")
    end = text.index("// END GENERATED\n") + len("// END GENERATED\n")
    RUST.write_text(text[:start] + block + text[end:])
    subprocess.run(["rustfmt", "--edition", "2024", str(RUST)], check=True)


def float_literal(value):
    text = number(value)
    return text if "." in text else f"{text}.0"


# Pixel sizes of the program icon. Windows picks from the .ico by display
# scale (small icon 16 to 32, large icon 32 to 64, Explorer up to 256).
ICO_SIZES = (16, 20, 24, 32, 40, 48, 64, 256)
HICOLOR_SIZES = (16, 24, 32, 48, 64, 128, 256, 512)
# The .icns entries: type and pixel size; ic11 to ic14 and ic10 are the
# double-resolution forms of 16, 32, 128, 256 and 512.
ICNS_TYPES = (
    (b"icp4", 16), (b"icp5", 32), (b"ic07", 128), (b"ic08", 256), (b"ic09", 512),
    (b"ic10", 1024), (b"ic11", 32), (b"ic12", 64), (b"ic13", 256), (b"ic14", 512),
)
WINDOW_ICON_SIZE = 64
# From this pixel size on the icon shows the text cursor.
CURSOR_FROM = 24


def icon_svg(cursor=True):
    """The mark centred on a square, for the program icon."""
    side = MARK_SIZE[0]
    top = (MARK_SIZE[1] - side) / 2
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 {number(top)} {number(side)} {number(side)}">
  <title>Strax</title>
{mark_svg_body(MARK_ORIGIN, cursor)}</svg>
"""


def render(svg, size, folder):
    """The SVG text as a square RGBA image of `size` pixels."""
    source = folder / "icon.svg"
    target = folder / f"icon-{size}.png"
    source.write_text(svg)
    subprocess.run(
        ["rsvg-convert", "--width", str(size), "--height", str(size), "--output", str(target), str(source)],
        check=True,
    )
    with Image.open(target) as image:
        return image.convert("RGBA")


def png_bytes(image):
    with tempfile.SpooledTemporaryFile() as buffer:
        image.save(buffer, "PNG", optimize=True)
        buffer.seek(0)
        return buffer.read()


def bitmap_bytes(image):
    """An icon image as Windows stores small icons: a bitmap header, the
    BGRA rows bottom-up, then a 1-bit mask that is set where the image is
    transparent (read only by programs that ignore the alpha channel)."""
    size = image.width
    red, green, blue, alpha = image.split()
    flipped = Image.merge("RGBA", (blue, green, red, alpha)).transpose(Image.Transpose.FLIP_TOP_BOTTOM)
    colors = flipped.tobytes()
    alphas = flipped.getchannel("A").tobytes()
    row_bytes = (size + 31) // 32 * 4
    mask = bytearray(row_bytes * size)
    for y in range(size):
        for x in range(size):
            if alphas[y * size + x] == 0:
                mask[y * row_bytes + x // 8] |= 0x80 >> (x % 8)
    header = struct.pack("<IiiHHIIiiII", 40, size, 2 * size, 1, 32, 0, len(colors) + len(mask), 0, 0, 0, 0)
    return header + colors + bytes(mask)


def ico(images):
    """A Windows icon file: bitmaps below 256 pixels, which every part of
    Windows reads, PNG at 256 pixels, as Windows Vista introduced it."""
    blobs = [png_bytes(image) if image.width >= 256 else bitmap_bytes(image) for image in images]
    offset = 6 + 16 * len(images)
    entries = b""
    for image, blob in zip(images, blobs):
        # Width and height 0 mean 256.
        entries += struct.pack("<BBBBHHII", image.width % 256, image.height % 256, 0, 0, 1, 32, len(blob), offset)
        offset += len(blob)
    return struct.pack("<HHH", 0, 1, len(images)) + entries + b"".join(blobs)


def icns(images):
    """A macOS icon file of PNG images, with the table of contents that
    Apple's iconutil writes too."""
    entries = [(kind, png_bytes(images[size])) for kind, size in ICNS_TYPES]
    toc = b"TOC " + struct.pack(">I", 8 + 8 * len(entries))
    toc += b"".join(kind + struct.pack(">I", 8 + len(data)) for kind, data in entries)
    body = toc + b"".join(kind + struct.pack(">I", 8 + len(data)) + data for kind, data in entries)
    return b"icns" + struct.pack(">I", 8 + len(body)) + body


def write_icons():
    full, small = icon_svg(), icon_svg(cursor=False)
    sizes = {*ICO_SIZES, *HICOLOR_SIZES, *(size for _, size in ICNS_TYPES), WINDOW_ICON_SIZE}
    with tempfile.TemporaryDirectory() as folder:
        images = {size: render(full if size >= CURSOR_FROM else small, size, Path(folder)) for size in sorted(sizes)}
    ICON.mkdir(exist_ok=True)
    (ICON / "strax.ico").write_bytes(ico([images[size] for size in ICO_SIZES]))
    (ICON / "strax.icns").write_bytes(icns(images))
    (ICON / f"strax-{WINDOW_ICON_SIZE}.rgba").write_bytes(images[WINDOW_ICON_SIZE].tobytes())
    for size in HICOLOR_SIZES:
        folder = ICON / "hicolor" / f"{size}x{size}" / "apps"
        folder.mkdir(parents=True, exist_ok=True)
        images[size].save(folder / "strax.png", optimize=True)
    scalable = ICON / "hicolor" / "scalable" / "apps"
    scalable.mkdir(parents=True, exist_ok=True)
    (scalable / "strax.svg").write_text(full)


if __name__ == "__main__":
    write_svgs()
    if RUST.exists():
        write_rust()
    write_icons()
