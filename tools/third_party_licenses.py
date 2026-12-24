"""Writes the license texts of every crate linked into the app for one target.

Usage: python tools/third_party_licenses.py --target TRIPLE --output FILE
"""
import argparse
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PATTERNS = ("LICENSE*", "LICENCE*", "COPYING*", "NOTICE*", "UNLICENSE*")


def linked_packages(metadata):
    """Packages reachable through normal dependencies; proc macros run only while building."""
    packages = {p["id"]: p for p in metadata["packages"]}
    nodes = {n["id"]: n for n in metadata["resolve"]["nodes"]}
    root = metadata["resolve"]["root"]
    seen, queue = set(), [root]
    while queue:
        for dep in nodes[queue.pop()]["deps"]:
            key = dep["pkg"]
            normal = any(kind["kind"] is None for kind in dep["dep_kinds"])
            macro = any("proc-macro" in t["kind"] for t in packages[key]["targets"])
            if normal and not macro and key not in seen:
                seen.add(key)
                queue.append(key)
    return sorted((packages[key] for key in seen), key=lambda p: (p["name"], p["version"]))


def license_files(package):
    folder = Path(package["manifest_path"]).parent
    # assets/ holds the licenses of bundled fonts.
    found = {path for place in (folder, folder / "assets") for pattern in (*PATTERNS, "*-LICENSE*")
             for path in place.glob(pattern) if path.is_file()}
    if package.get("license_file"):
        found.add((folder / package["license_file"]).resolve())
    return sorted(found)


def rune_root(packages):
    rune = next(p for p in packages if p["name"] == "rune")
    for folder in Path(rune["manifest_path"]).parents:
        if (folder / "THIRD_PARTY_NOTICES.md").is_file():
            return folder
    raise SystemExit("Rune's THIRD_PARTY_NOTICES.md was not found")


def section(title, path):
    return f"\n{'=' * 78}\n{title}\n{'=' * 78}\n\n{path.read_text(encoding='utf-8', errors='replace').strip()}\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", required=True)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    metadata = json.loads(subprocess.run(
        ["cargo", "metadata", "--locked", "--format-version", "1",
         "--filter-platform", args.target, "--manifest-path", str(ROOT / "ui" / "Cargo.toml")],
        check=True, capture_output=True, encoding="utf-8").stdout)
    packages = linked_packages(metadata)

    rune = rune_root(packages)
    text = [f"Third-party software in Fio ({args.target})\n"]
    text += [section(f"Rune: {name}", rune / name) for name in ("LICENSE", "THIRD_PARTY_NOTICES.md")]
    without_file = []
    for package in packages:
        spdx = package["license"] or "see license file"
        files = license_files(package)
        if not files:
            without_file.append(f"{package['name']} {package['version']}: {spdx}")
        text += [section(f"{package['name']} {package['version']} ({spdx}): {path.name}", path)
                 for path in files]
    text.append(f"\n{'=' * 78}\nCrates published without a license file\n{'=' * 78}\n\n")
    text.append("\n".join(without_file) + "\n")
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text("".join(text), encoding="utf-8", newline="\n")
    print(f"{args.output}: {len(packages)} crates, {len(without_file)} without a license file")


main()
