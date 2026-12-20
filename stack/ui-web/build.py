# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Build the browser counter with rustc, without Cargo or external packages."""

from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent


def build(app, output, *, native=False):
    with tempfile.TemporaryDirectory() as work:
        flags = ["rustc", "--edition=2024", "-Dwarnings", "-L", work]
        if not native:
            flags.extend(["--target=wasm32-unknown-unknown", "-Copt-level=z", "-Cpanic=abort"])
        # Rust embeds source locations in panic messages, even after stripping.
        flags.append(f"--remap-path-prefix={HERE.parent}=stack")
        for folder in ["ui", "ui-state", "json", "ui-web"]:
            name = folder.replace("-", "_")
            target = Path(work) / f"lib{name}.rlib"
            source = HERE.parent / folder / "src/lib.rs"
            subprocess.run([*flags, "--crate-type=rlib", "--crate-name", name,
                            source, "-o", target], check=True)
            flags.extend(["--extern", f"{name}={target}"])
        if not native:
            flags.extend(["--crate-type=cdylib", "-Clto", "-Cstrip=symbols"])
        subprocess.run([*flags, app, "-o", output], check=True)


def counter(directory):
    directory.mkdir(parents=True, exist_ok=True)
    build(HERE / "examples/counter.rs", directory / "counter.wasm")
    shutil.copyfile(HERE / "examples/index.html", directory / "index.html")
    shutil.copyfile(HERE / "ui.js", directory / "ui.js")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("usage: python3 build.py OUTPUT_DIRECTORY")
    counter(Path(sys.argv[1]))
