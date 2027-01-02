"""Collect notices and rebuild sources for the macOS bundle."""
import json
import shutil
import subprocess
import sys
from pathlib import Path

dest = Path(sys.argv[1])
rebuild = dest / "rebuild"
(rebuild / "src/bin").mkdir(parents=True)
for path in ["Cargo.toml", "Cargo.lock", "build.rs", "src/bin/runner-mp3.rs"]:
    shutil.copyfile(path, rebuild / path)
data = subprocess.check_output([
    "cargo", "metadata", "--locked", "--no-default-features",
    "--format-version=1", "--filter-platform=aarch64-apple-darwin",
])
listing = []
for pkg in json.loads(data)["packages"]:
    name = pkg["name"]
    if name == "kokoro-en":
        continue
    source = Path(pkg["manifest_path"]).parent
    folder = dest / (name + "-" + pkg["version"])
    listing.append(f"{name} {pkg['version']} {pkg['license'] or 'see package notice'}")
    for p in source.iterdir():
        if p.is_file() and p.name.upper().startswith(("LICENSE", "NOTICE", "COPYING", "UNLICENSE", "COPYRIGHT")):
            folder.mkdir(exist_ok=True)
            shutil.copyfile(p, folder / p.name)
    if name == "epaint_default_fonts":
        folder.mkdir(exist_ok=True)
        for p in source.rglob("*.txt"):
            shutil.copyfile(p, folder / p.name)
        assert len(list(folder.glob("*.txt"))) >= 4
    if name == "shine-rs" or pkg["license"] == "MPL-2.0":
        shutil.copytree(source / "src", folder / "src")
        shutil.copyfile(source / "Cargo.toml", folder / "Cargo.toml")
(dest / "Rust-packages.txt").write_text("\n".join(sorted(listing)) + "\n")
