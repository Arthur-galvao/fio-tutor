"""Check gemini/fio against the Gemini upload rules and pack it as gemini/fio.zip.

    python tools/build_gemini_skill.py           write the zip
    python tools/build_gemini_skill.py --check   fail if the zip is missing or out of date

Rules read on 2026-12-30: https://support.google.com/gemini/answer/18977944
"""

import io
import re
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SKILL = ROOT / "gemini" / "fio"
ZIP = ROOT / "gemini" / "fio.zip"
STAMP = (2026, 1, 1, 0, 0, 0)  # fixed, so equal content gives an equal zip


def problems(files: dict[str, str]) -> list[str]:
    found = []
    text = files.get("SKILL.md", "")
    head = re.match(r"---\n(.*?)\n---\n(.*)", text, re.S)
    if not head:
        return ["SKILL.md needs frontmatter between two --- lines"]
    fields = dict(line.split(": ", 1) for line in head[1].splitlines() if ": " in line)
    name, description = fields.get("name", ""), fields.get("description", "")
    if not re.fullmatch(r"[a-z0-9]+(-[a-z0-9]+)*", name) or len(name) > 64:
        found.append("name must be kebab-case, up to 64 characters")
    if not 0 < len(description) <= 1024:
        found.append(f"description has {len(description)} characters, the limit is 1024")
    if ": " in description or " #" in description:
        found.append("description would break as plain YAML")
    if not head[2].strip():
        found.append("SKILL.md has no instructions")
    linked = set(re.findall(r"`(referencias/[^`]+)`", head[2]))
    stored = {path for path in files if path != "SKILL.md"}
    found += [f"SKILL.md names {path}, which does not exist" for path in sorted(linked - stored)]
    found += [f"{path} is never named in SKILL.md" for path in sorted(stored - linked)]
    return found


def pack(files: dict[str, str]) -> bytes:
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_STORED) as archive:
        for path in sorted(files):
            info = zipfile.ZipInfo(path, STAMP)
            info.create_system = 3
            info.external_attr = 0o644 << 16
            archive.writestr(info, files[path].encode("utf-8"))
    return out.getvalue()


def main() -> int:
    files = {
        path.relative_to(SKILL).as_posix(): path.read_text(encoding="utf-8")
        for path in SKILL.rglob("*")
        if path.is_file()
    }
    found = problems(files)
    for problem in found:
        print(f"error: {problem}", file=sys.stderr)
    if found:
        return 1
    data = pack(files)
    if "--check" in sys.argv[1:]:
        if not ZIP.exists() or ZIP.read_bytes() != data:
            print("error: gemini/fio.zip is out of date, run this script", file=sys.stderr)
            return 1
        print("fio.zip is up to date")
        return 0
    ZIP.write_bytes(data)
    print(f"{ZIP.relative_to(ROOT).as_posix()}: {len(files)} files, {len(data)} bytes")
    return 0


if __name__ == "__main__":
    sys.exit(main())
