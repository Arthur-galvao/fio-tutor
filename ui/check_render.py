"""Renders the start screen off screen and fails if the backdrop is not drawn or does not move.

Usage: python check_render.py path/to/fio[.exe]   (needs a GPU and Pillow)
"""
import subprocess, sys, tempfile
from pathlib import Path
from PIL import Image, ImageChops, ImageStat


def snap(exe, out, *extra):
    subprocess.run([exe, "--snap", str(out), "--scene", "install", "--size", "980x760",
                    "--scale", "1", "--theme", "dark", *extra], check=True, capture_output=True)
    # The strip left of the glass sheet: backdrop only.
    return Image.open(out).convert("RGB").crop((0, 80, 150, 740))


def main():
    with tempfile.TemporaryDirectory() as d:
        first = snap(sys.argv[1], Path(d) / "a.png", "--at", "1")
        later = snap(sys.argv[1], Path(d) / "b.png", "--at", "4")
        still = [snap(sys.argv[1], Path(d) / f"{t}.png", "--at", t, "--prefer", "reduce-motion") for t in ("1", "4")]
    mean, spread = ImageStat.Stat(first).mean, ImageStat.Stat(first).stddev
    moved = sum(ImageStat.Stat(ImageChops.difference(first, later)).mean)
    held = sum(ImageStat.Stat(ImageChops.difference(*still)).mean)
    assert 10 < sum(mean) / 3 < 110, f"flat or washed out: mean {mean}"
    assert min(spread) > 5, f"no threads: spread {spread}"
    assert moved > 3, f"does not move: {moved}"
    assert held < 0.5, f"moves under reduced motion: {held}"
    print(f"ok: mean {mean}, moved {moved:.1f}, reduced motion {held:.2f}")


main()
