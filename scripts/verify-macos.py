#!/usr/bin/env python3
"""Check the native binary or the extracted Universal application on macOS."""
import argparse
import csv
import json
import os
import pathlib
import platform
import plistlib
import struct
import subprocess
import tempfile
import zipfile


def launch(executable, reports, working):
    export = subprocess.run(
        [str(executable), "--export-data"], cwd=working,
        capture_output=True, text=True, timeout=30, check=True,
    )
    with (working / "data/bodies.csv").open(encoding="utf-8") as stream:
        rows = list(csv.DictReader(stream))
    assert len(rows) == 24
    assert any(row["name"] == "哈雷彗星" for row in rows)
    screenshot = reports / "halley.png"
    result = subprocess.run(
        [str(executable), "--case=halley", f"--screenshot={screenshot}"],
        cwd=working, capture_output=True, text=True, timeout=90,
        env={**os.environ, "WGPU_BACKEND": "metal"},
    )
    (reports / "stdout.log").write_text(export.stdout + result.stdout, encoding="utf-8")
    (reports / "stderr.log").write_text(export.stderr + result.stderr, encoding="utf-8")
    if result.returncode:
        raise RuntimeError(f"Application exit {result.returncode}: {result.stderr[-4000:]}")
    image = screenshot.read_bytes()
    assert image[:8] == b"\x89PNG\r\n\x1a\n"
    width, height = struct.unpack(">II", image[16:24])
    assert width >= 1060 and height >= 700
    summary = {
        "machine": platform.machine(),
        "macOS": platform.mac_ver()[0],
        "exported_bodies": len(rows),
        "Metal_GUI_screenshot": [width, height],
    }
    (reports / "validation.json").write_text(
        json.dumps(summary, ensure_ascii=False, indent=2), encoding="utf-8"
    )
    print(json.dumps(summary, ensure_ascii=False))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--native", type=pathlib.Path)
    args = parser.parse_args()
    root = pathlib.Path(__file__).resolve().parent.parent
    reports = root / "reports/macos"
    reports.mkdir(parents=True, exist_ok=True)
    dependency = pathlib.Path(os.environ.get(
        "CHATGPT_DEPENDENCE", pathlib.Path.home() / "Library/Caches/stellar-frames/dependence"
    ))
    dependency.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="macos-check-", dir=dependency) as directory:
        working = pathlib.Path(directory)
        if args.native:
            launch(args.native.resolve(), reports, working)
            return
        archives = list((root / "dist").glob("StellarFrames-v*-macOS-Universal.zip"))
        assert len(archives) == 1
        with zipfile.ZipFile(archives[0]) as archive:
            assert archive.testzip() is None
            binaries = [entry for entry in archive.infolist()
                        if entry.filename.endswith(".app/Contents/MacOS/stellar-frames")]
            assert len(binaries) == 1
            assert (binaries[0].external_attr >> 16) & 0o111, "Executable mode lost in ZIP"
        subprocess.run(["ditto", "-x", "-k", str(archives[0]), str(working)], check=True)
        apps = list(working.glob("*/*.app"))
        assert len(apps) == 1
        app = apps[0]
        with (app / "Contents/Info.plist").open("rb") as stream:
            info = plistlib.load(stream)
        assert info["CFBundleIdentifier"] == "io.github.duyingg.stellar-frames"
        assert info["CFBundleName"] == "星心说"
        assert (app / "Contents/Resources/AppIcon.icns").read_bytes()[:4] == b"icns"
        binary = app / "Contents/MacOS" / info["CFBundleExecutable"]
        architectures = subprocess.check_output(["lipo", "-archs", str(binary)], text=True)
        assert set(architectures.split()) == {"arm64", "x86_64"}
        subprocess.run(["codesign", "--verify", "--deep", "--strict", str(app)], check=True)
        launch(binary, reports, working)
        print("ZIP CRC, executable permissions, Universal slices, ICNS, plist and signature verified")


if __name__ == "__main__":
    main()
