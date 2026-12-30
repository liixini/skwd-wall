#!/usr/bin/env python3
import argparse
import json
import os
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCENE_ROWS = ROOT / "scripts" / "render-scene-rows.json"
PICTURE_SIZE = "1280x720"
PICTURE_COUNT = 26
HUES = 12
KINDS = ("static", "video", "we")
BOARD_PICTURES = ("dp1.jpg", "dp3.jpg")
SCREENSHOTS = 6
OUTPUTS = (
    "SKWD_BIAS_OUT",
    "SKWD_BROWSER_OUT",
    "SKWD_CALM_OUT",
    "SKWD_FACETS_OUT",
    "SKWD_FILM_OUT",
    "SKWD_FLOATS_OUT",
    "SKWD_HANDOVER_OUT",
    "SKWD_OPEN_OUT",
    "SKWD_PERF_OUT",
    "SKWD_PREPARE_OUT",
    "SKWD_REACH_OUT",
    "SKWD_SCENE_FRAMES_OUT",
    "SKWD_SCENE_OUT",
    "SKWD_SENTENCE_OUT",
    "SKWD_SETTINGS_OUT",
    "SKWD_STRAND_OUT",
    "SKWD_STUDIO_OUT",
)
SETTINGS = {
    "SKWD_NEAR_POOL_BENCH_MODE": "candidate",
    "SKWD_PERF_MODE": "bias",
    "SKWD_PERF_SIZE": PICTURE_SIZE,
    "SKWD_PERF_RUNS": "1",
}


def pictures(folder):
    source = f"testsrc2=size={PICTURE_SIZE}:rate=1"
    subprocess.run(
        ["ffmpeg", "-v", "error", "-nostdin", "-f", "lavfi", "-i", source,
         "-frames:v", str(PICTURE_COUNT), folder / "wall-%02d.jpg"],
        check=True,
    )
    return sorted(folder.glob("wall-*.jpg"))


def listing(path, rows):
    path.write_text("".join("\t".join(map(str, row)) + "\n" for row in rows), encoding="utf-8")
    return path


def inputs(folder):
    found = pictures(folder)
    for name, picture in zip(BOARD_PICTURES, found):
        (folder / name).hardlink_to(picture)
    library = [
        (picture, picture.name, KINDS[at % len(KINDS)], at % HUES)
        for at, picture in enumerate(found)
    ]
    shelf = [(picture, picture.name, picture) for picture in found]
    return {
        "SKWD_BIAS_FILES": listing(folder / "library.tsv", library),
        "SKWD_REACH_FILES": listing(folder / "shelf.tsv", shelf),
        "SKWD_BOARD_ART": folder,
        "SKWD_BROWSER_IMAGES": ":".join(map(str, found[:SCREENSHOTS])),
        "SKWD_STRAND_IMAGE": found[0],
        "SKWD_STUDIO_IMAGE": found[0],
        **dict.fromkeys(
            ("SKWD_SCENE_ROWS", "SKWD_SCENE_INPUT_ROWS", "SKWD_SCENE_PRESET_ROWS"), SCENE_ROWS
        ),
    }


def outputs(folder):
    for name in OUTPUTS:
        (folder / name).mkdir(parents=True, exist_ok=True)
    return {name: folder / name for name in OUTPUTS} | {"SKWD_HAND_SNAPSHOT": folder / "hand.txt"}


def main():
    parser = argparse.ArgumentParser(
        description="Run a command with the pictures and folders the ignored render tests need"
    )
    parser.add_argument("--keep", type=Path, help="write the renders to this folder and keep them")
    parser.add_argument("command", nargs=argparse.REMAINDER)
    arguments = parser.parse_args()
    if not arguments.command:
        parser.error("give a command")
    with tempfile.TemporaryDirectory(prefix="wall-renders-") as directory:
        scratch = Path(directory)
        kept = arguments.keep.absolute() if arguments.keep else scratch / "out"
        values = {**SETTINGS, **inputs(scratch), **outputs(kept)}
        environment = os.environ | {name: str(value) for name, value in values.items()}
        return subprocess.run(arguments.command, env=environment).returncode


if __name__ == "__main__":
    raise SystemExit(main())
