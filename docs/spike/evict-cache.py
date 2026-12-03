"""Drop the files a Strax start reads from the Linux page cache (cold start).

Approximates a first start after boot without root rights: asks the kernel
(posix_fadvise DONTNEED) to forget the cached pages of the binary, the opened
file, all system and user fonts, the shared libraries in /usr/lib (top level
and dri/) and the Vulkan driver manifests. Pages that another process has
mapped stay in memory, as they would on a running desktop. Nothing is written
or deleted.

Used by `cargo xtask bench-startup --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`.
Linux only.
"""
import os
import sys

FONT_DIRS = [
    "/usr/share/fonts",
    "/usr/local/share/fonts",
    os.path.expanduser("~/.local/share/fonts"),
    os.path.expanduser("~/.fonts"),
]
LIBRARY_DIRS = ["/usr/lib", "/usr/lib64", "/usr/lib/x86_64-linux-gnu", "/usr/lib/dri"]
DRIVER_DIRS = ["/usr/share/vulkan/icd.d", "/usr/share/glvnd/egl_vendor.d"]


def evict(path):
    try:
        fd = os.open(path, os.O_RDONLY)
    except OSError:
        return 0
    try:
        os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)
        return 1
    except OSError:
        return 0
    finally:
        os.close(fd)


def files_below(directory):
    for root, _dirs, files in os.walk(directory):
        for name in files:
            yield os.path.join(root, name)


def files_in(directory, matches):
    try:
        names = os.listdir(directory)
    except OSError:
        return
    for name in names:
        path = os.path.join(directory, name)
        if matches(name) and os.path.isfile(path):
            yield path


def main():
    count = sum(evict(path) for path in sys.argv[1:])
    for directory in FONT_DIRS:
        count += sum(evict(path) for path in files_below(directory))
    for directory in LIBRARY_DIRS:
        count += sum(evict(path) for path in files_in(directory, lambda name: ".so" in name))
    for directory in DRIVER_DIRS:
        count += sum(evict(path) for path in files_in(directory, lambda name: True))
    print(f"evict-cache: {count} files", file=sys.stderr)


if __name__ == "__main__":
    main()
