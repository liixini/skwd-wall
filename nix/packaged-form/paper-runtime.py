#!/usr/bin/env python3
import argparse
import ctypes
import json
import os
import re
import struct
import subprocess
import sys
import tempfile
import threading
from collections import namedtuple
from pathlib import Path

MANIFEST = "share/skwd-paper/runtime-capabilities.json"
MANIFEST_FORMAT = 1
RENDERER = "bin/skwd-wall-vk"
PRIVATE_LIBRARIES = "lib/skwd-paper"
FFMPEG = ("libavutil", "libswresample", "libswscale", "libavcodec", "libavformat")
LINKED = re.compile(r"^\s*(lib\w+)\.so\.\d+ => (/\S+)", re.MULTILINE)
CLIPS = Path(__file__).resolve().parent / "clips"
OVERRIDES = ("SKWD_DXC_PATH", "SKWD_PAPER_SHADER_BACKEND", "WAYLAND_DISPLAY", "DISPLAY")
SOFTWARE_DECODE = {"SKWD_VK_DECODE": "sw"}
STREAM_MAGIC = b"SKWP"
STREAM_HEADER = struct.Struct("<4sII")
WIDTH, HEIGHT = 64, 32
PIXEL_BYTES = 4
TOLERANCE = 24
RED, GREEN, BLUE = (255, 0, 0), (0, 255, 0), (0, 0, 255)
CLIP_COLOURS = (RED, BLUE)
SCENE_COLOURS = (BLUE, GREEN)
SCENE_WIDTH, SCENE_HEIGHT = 320, 180
PACKAGE_MAGIC = b"PKGV0023"
CLIP_OPTIONS = ("--seconds", "1", "--fps", "10", "--height", str(SCENE_HEIGHT), "--warmup-seconds", "0")
OUTCOME = re.compile(r"encoder-outcome=([a-z-]+)")
NO_DEVICE = "no-device"
WRITTEN = "written"
TIMEOUT = 120

VERTEX = """attribute vec3 a_Position;
attribute vec2 a_TexCoord;
varying vec2 v_TexCoord;
void main() {
    v_TexCoord = a_TexCoord;
    gl_Position = vec4(a_Position, 1.0);
}
"""
FRAGMENT = """varying vec2 v_TexCoord;
void main() {
    gl_FragColor = vec4(0.0, 1.0, 0.0, step(0.5, v_TexCoord.x));
}
"""
SCENE = {
    "general": {"orthogonalprojection": {"width": SCENE_WIDTH, "height": SCENE_HEIGHT}, "clearcolor": "0 0 1"},
    "objects": [{
        "id": 1, "image": "models/flat.json", "origin": f"{SCENE_WIDTH // 2} {SCENE_HEIGHT // 2} 0",
        "size": f"{SCENE_WIDTH} {SCENE_HEIGHT}", "color": "1 0 0", "effects": [{"file": "effects/half.json"}],
    }],
}
SCENE_FILES = {
    "scene.json": json.dumps(SCENE),
    "models/flat.json": '{"material":"materials/flat.json"}',
    "materials/flat.json": '{"passes":[{"shader":"flat"}]}',
    "effects/half.json": '{"passes":[{"material":"materials/half.json"}]}',
    "materials/half.json": '{"passes":[{"shader":"half"}]}',
    "shaders/half.vert": VERTEX,
    "shaders/half.frag": FRAGMENT,
}

Played = namedtuple("Played", "sides mapped")


class HardwareConfig(ctypes.Structure):
    _fields_ = [("pixel_format", ctypes.c_int), ("methods", ctypes.c_int), ("device", ctypes.c_int)]


def write_scene(folder):
    table, payload = bytearray(), bytearray()
    for name, text in SCENE_FILES.items():
        content = text.encode()
        table += struct.pack("<I", len(name)) + name.encode() + struct.pack("<II", len(payload), len(content))
        payload += content
    header = struct.pack("<I", len(PACKAGE_MAGIC)) + PACKAGE_MAGIC + struct.pack("<I", len(SCENE_FILES))
    folder.mkdir()
    (folder / "scene.pkg").write_bytes(header + table + payload)
    (folder / "project.json").write_text(json.dumps({"type": "scene", "file": "scene.json", "title": "Packaged form"}))
    return folder


def linked_ffmpeg(renderer):
    listing = subprocess.run(["ldd", renderer], capture_output=True, text=True, check=True).stdout
    found = dict(LINKED.findall(listing))
    return {name: Path(found[name]) for name in FFMPEG if name in found}


class Ffmpeg:
    def __init__(self, paths):
        handles = {name: ctypes.CDLL(str(path), ctypes.RTLD_GLOBAL) for name, path in paths.items()}
        self.util, self.codec, self.format = (handles[name] for name in ("libavutil", "libavcodec", "libavformat"))
        for library, function, result, arguments in (
            (self.codec, "avcodec_find_decoder_by_name", ctypes.c_void_p, [ctypes.c_char_p]),
            (self.codec, "avcodec_find_encoder_by_name", ctypes.c_void_p, [ctypes.c_char_p]),
            (self.codec, "avcodec_get_hw_config", ctypes.POINTER(HardwareConfig), [ctypes.c_void_p, ctypes.c_int]),
            (self.format, "av_guess_format", ctypes.c_void_p, [ctypes.c_char_p] * 3),
            (self.util, "av_hwdevice_get_type_name", ctypes.c_char_p, [ctypes.c_int]),
        ):
            getattr(library, function).restype = result
            getattr(library, function).argtypes = arguments

    def hardware(self, decoder):
        found, index = set(), 0
        while config := self.codec.avcodec_get_hw_config(decoder, index):
            found.add(self.util.av_hwdevice_get_type_name(config.contents.device).decode())
            index += 1
        return found

    def missing(self, manifest):
        problems = []
        for codec, decoders in manifest["decoders"].items():
            for name, wanted in decoders.items():
                decoder = self.codec.avcodec_find_decoder_by_name(name.encode())
                absent = sorted(set(wanted) - self.hardware(decoder)) if decoder else []
                if not decoder:
                    problems.append(f"no {name} decoder for {codec}")
                elif absent:
                    problems.append(f"the {name} decoder has no {', '.join(absent)} hardware path")
        problems += [f"no {name} encoder" for name in manifest["encoders"]
                     if not self.codec.avcodec_find_encoder_by_name(name.encode())]
        problems += [f"no {name} muxer" for name in manifest["muxers"]
                     if not self.format.av_guess_format(name.encode(), None, None)]
        return problems


class Renderer:
    def __init__(self, path, work):
        self.path = path
        self.work = work
        self.environment = {name: value for name, value in os.environ.items() if name not in OVERRIDES}
        self.environment |= SOFTWARE_DECODE
        for variable, name in (("HOME", "home"), ("XDG_RUNTIME_DIR", "runtime"), ("TMPDIR", "temporary")):
            (work / name).mkdir(mode=0o700)
            self.environment[variable] = str(work / name)

    def play(self, source, *options):
        log = self.work / f"{source.name}.log"
        command = [self.path, "--video-stream", source, "--stream-size", f"{WIDTH}x{HEIGHT}", *options]
        size = STREAM_HEADER.size + WIDTH * HEIGHT * PIXEL_BYTES
        with log.open("wb") as errors:
            with subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=errors,
                                  env=self.environment) as process:
                deadline = threading.Timer(TIMEOUT, process.kill)
                deadline.start()
                data = process.stdout.read(size)
                mapped = mapped_files(process.pid) if len(data) == size else set()
                deadline.cancel()
                process.kill()
        if len(data) != size or STREAM_HEADER.unpack_from(data) != (STREAM_MAGIC, WIDTH, HEIGHT):
            raise RuntimeError(f"{source.name} gave no frame: {last_line(log.read_text(errors='replace'))}")
        return Played(sides(data[STREAM_HEADER.size:]), mapped)

    def scene_clip(self, scene, output):
        result = subprocess.run([self.path, "scene-clip", scene, "--out", output, *CLIP_OPTIONS],
                                capture_output=True, text=True, env=self.environment, timeout=TIMEOUT)
        (self.work / "scene-clip.log").write_text(result.stderr)
        if result.returncode == 0 and output.is_file():
            return WRITTEN
        outcome = OUTCOME.search(result.stderr)
        return outcome.group(1) if outcome else f"exit {result.returncode}: {last_line(result.stderr)}"


def mapped_files(process):
    lines = Path(f"/proc/{process}/maps").read_text().splitlines()
    return {Path(line.split(maxsplit=5)[5]) for line in lines if "/" in line}


def last_line(text):
    return text.strip().rpartition("\n")[2] or "it printed nothing"


def sides(pixels):
    middle = HEIGHT // 2 * WIDTH
    return tuple(tuple(pixels[(middle + column) * PIXEL_BYTES:][:3]) for column in (WIDTH // 8, WIDTH * 7 // 8))


def alike(found, wanted):
    return all(abs(a - b) <= TOLERANCE for left, right in zip(found, wanted) for a, b in zip(left, right))


def attempt(report, name, check):
    try:
        problems = check()
    except (KeyError, OSError, RuntimeError, subprocess.SubprocessError) as error:
        problems = [f"{type(error).__name__}: {error}"]
    report[name] = problems or "ok"


class Checks:
    def __init__(self, prefix, work, shared_ffmpeg):
        self.prefix = prefix
        self.shared_ffmpeg = shared_ffmpeg
        self.work = work
        self.manifest = json.loads((prefix / MANIFEST).read_text())
        if self.manifest["format"] != MANIFEST_FORMAT:
            raise ValueError(f"unknown capability manifest format {self.manifest['format']}")
        self.renderer = Renderer(prefix / RENDERER, work)
        self.scene = write_scene(work / "scene")
        self.clip_outcome = None

    def ffmpeg(self):
        paths = linked_ffmpeg(self.prefix / RENDERER)
        private = (self.prefix / PRIVATE_LIBRARIES).resolve()
        strays = [] if self.shared_ffmpeg else [path for path in paths.values() if path.resolve().parent != private]
        return [f"loads {path} instead of the private build" for path in strays] + Ffmpeg(paths).missing(self.manifest)

    def codec(self, codec):
        found = self.renderer.play(CLIPS / f"{codec}.mp4").sides
        return [] if alike(found, CLIP_COLOURS) else [f"decoded {found}, not {CLIP_COLOURS}"]

    def scene_picture(self):
        found, mapped = self.renderer.play(self.scene, "--scene")
        compiler = (self.prefix / self.manifest["shader_compiler"]).resolve()
        problems = [] if alike(found, SCENE_COLOURS) else [f"rendered {found}, not {SCENE_COLOURS}"]
        return problems + ([] if compiler in mapped else [f"the scene was drawn without {compiler}"])

    def scene_clip(self):
        output = self.work / "clip.mp4"
        self.clip_outcome = self.renderer.scene_clip(self.scene, output)
        if self.clip_outcome == NO_DEVICE:
            return []
        if self.clip_outcome != WRITTEN:
            return [f"encoder-outcome: {self.clip_outcome}"]
        found = self.renderer.play(output).sides
        return [] if alike(found, SCENE_COLOURS) else [f"the clip shows {found}, not {SCENE_COLOURS}"]

    def run(self):
        report = {}
        attempt(report, "ffmpeg", self.ffmpeg)
        for codec in self.manifest["decoders"]:
            attempt(report, f"decode {codec}", lambda: self.codec(codec))
        attempt(report, "scene", self.scene_picture)
        attempt(report, "scene clip", self.scene_clip)
        return report


def main():
    parser = argparse.ArgumentParser(description="Check the renderer of an installed Skwd Paper against its capability manifest")
    parser.add_argument("prefix", type=Path)
    parser.add_argument("--shared-ffmpeg", action="store_true")
    arguments = parser.parse_args()
    with tempfile.TemporaryDirectory() as work:
        checks = Checks(arguments.prefix, Path(work), arguments.shared_ffmpeg)
        report = checks.run()
    for name, result in report.items():
        print(f"{name}: {result if isinstance(result, str) else '; '.join(result)}")
    print(f"scene clip outcome: {checks.clip_outcome}")
    return any(result != "ok" for result in report.values())


if __name__ == "__main__":
    sys.exit(main())
