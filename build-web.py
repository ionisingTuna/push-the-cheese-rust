#!/usr/bin/env python3
"""Build the Rust game and stage a local, self-contained web directory."""
import json
import os
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parent
TARGET = "wasm32-unknown-unknown"


def main():
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", TARGET],
        cwd=ROOT, text=True,
    ))
    sources = {p["name"]: Path(p["manifest_path"]).parent for p in metadata["packages"]}
    environment = os.environ.copy()
    # Quad-snd's browser audio symbols are supplied by its pinned JS plugin.
    flags = [environment.get("RUSTFLAGS", ""), "-Clink-arg=--allow-undefined"]
    environment["RUSTFLAGS"] = " ".join(filter(None, flags))
    subprocess.run(["cargo", "build", "--locked", "--release", "--target", TARGET],
                   cwd=ROOT, env=environment, check=True)
    target = Path(metadata["target_directory"])
    binary = target / TARGET / "release" / "push-the-cheese-rust.wasm"
    output = ROOT / "dist"
    output.mkdir(exist_ok=True)
    shutil.copyfile(binary, output / "push_the_cheese_rust.wasm")
    for crate, script in [("miniquad", "gl.js"), ("quad-snd", "audio.js")]:
        source = sources[crate]
        shutil.copyfile(source / "js" / script, output / script)
        for license in source.glob("LICENSE*"):
            if license.is_file():
                shutil.copyfile(license, output / f"{crate}-{license.name}")
    shutil.copyfile(ROOT / "index.html", output / "index.html")
    print("Built dist/. Serve locally with python3 -m http.server --bind 127.0.0.1 --directory dist 8000.")


if __name__ == "__main__":
    main()
