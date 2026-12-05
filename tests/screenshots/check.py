"""Render each case and compare its RGB pixels with the checked-in reference."""

import shutil
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageChops

SUITE = Path(__file__).resolve().parent
ROOT = SUITE.parents[1]
OUTPUT = ROOT / "target" / "screenshots"
CASES = ("text-default", "text-custom", "text-styled", "svg-tiger", "lottie-tiger", "scene")


def check(case):
    actual = OUTPUT / f"{case}.png"
    expected_copy = OUTPUT / f"{case}.expected.png"
    diff = OUTPUT / f"{case}.diff.png"
    for path in (actual, expected_copy, diff):
        path.unlink(missing_ok=True)
    subprocess.run(
        ["cargo", "run", "--quiet", "--locked", "-p", "screenshots", "--", case, actual],
        cwd=ROOT, timeout=90, check=True,
    )
    reference = SUITE / "references" / actual.name
    with Image.open(reference) as expected, Image.open(actual) as rendered:
        if expected.size != rendered.size:
            raise ValueError(f"expected {expected.size}, rendered {rendered.size}")
        delta = ImageChops.difference(expected.convert("RGB"), rendered.convert("RGB"))
    # Ignore a single level of rounding per channel. Highlight every larger difference.
    red, green, blue = delta.split()
    mask = ImageChops.lighter(ImageChops.lighter(red, green), blue).point(
        lambda value: 255 if value > 1 else 0
    )
    changed = mask.histogram()[255]
    if changed:
        mask.save(diff)
        shutil.copyfile(reference, expected_copy)
        raise ValueError(f"changed pixels: {changed} (see {diff.name})")


def main():
    OUTPUT.mkdir(parents=True, exist_ok=True)
    subprocess.run(["cargo", "build", "--locked", "-p", "screenshots"], cwd=ROOT, check=True)
    failed = False
    for case in CASES:
        try:
            check(case)
            print(f"{case}: passed", flush=True)
        except (OSError, ValueError, subprocess.SubprocessError) as error:
            print(f"{case}: {error}", file=sys.stderr, flush=True)
            failed = True
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
