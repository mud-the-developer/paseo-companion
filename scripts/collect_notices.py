"""Collect notices for the locked Windows application, using the build toolchain."""

import json
from pathlib import Path
import shutil
import subprocess


ROOT = Path(__file__).resolve().parents[1]
TARGET = "x86_64-pc-windows-msvc"


def windows_dependencies():
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", TARGET],
        cwd=ROOT,
    ))
    # Metadata also lists optional dependencies that are not enabled for this binary.
    tree = subprocess.check_output(
        ["cargo", "tree", "--locked", "-p", "paseo-companion", "--target", TARGET,
         "--edges", "normal,no-proc-macro", "--prefix", "none", "--format", "{p}"],
        cwd=ROOT, encoding="utf-8",
    )
    selected = {tuple(line.split()[:2]) for line in tree.splitlines()}
    workspace = set(metadata["workspace_members"])
    for package in metadata["packages"]:
        key = (package["name"], "v" + package["version"])
        if key in selected:
            selected.remove(key)
            if package["id"] not in workspace:
                yield package
    if selected:
        raise SystemExit(f"Missing package metadata: {sorted(selected)}")


def collect():
    texts = {}
    for package in sorted(windows_dependencies(), key=lambda p: (p["name"], p["version"])):
        directory = Path(package["manifest_path"]).parent
        files = {p for p in directory.iterdir() if p.is_file() and p.name.upper().startswith(
            ("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE", "UNLICENSE", "AUTHORS"))}
        if package["license_file"]:
            files.add(directory / package["license_file"])
        label = f"{package['name']} {package['version']} ({package['license'] or 'see license file'})"
        if not files:
            raise SystemExit(f"Missing third-party notices: {label}")
        for path in sorted(files):
            body = path.read_bytes()
            if not body.strip():
                raise SystemExit(f"Empty notice: {label} / {path.name}")
            texts.setdefault(body, []).append(f"{label} / {path.name}")

    dest = ROOT / "dist"
    dest.mkdir(exist_ok=True)
    shutil.copyfile(ROOT / "LICENSE", dest / "LICENSE.txt")
    sysroot = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
    shutil.copyfile(sysroot / "share/doc/rust/COPYRIGHT-library.html", dest / "RUST-COPYRIGHT.html")
    with (dest / "THIRD_PARTY_NOTICES.txt").open("wb") as out:
        out.write(b"paseo-companion | Windows x64 runtime dependencies\n"
                  b"Identical texts are grouped under all applicable packages.\n"
                  b"See LICENSE.txt for the application and RUST-COPYRIGHT.html for Rust.\n")
        for body, labels in texts.items():
            out.write(b"\n" + b"=" * 72 + b"\n")
            out.write("\n".join(labels).encode("utf-8") + b"\n\n")
            out.write(body + b"\n")


if __name__ == "__main__":
    collect()
