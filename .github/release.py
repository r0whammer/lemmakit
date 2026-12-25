"""Validate a stable release tag and print its dated changelog section."""
from datetime import date
import os
from pathlib import Path
import re
import tomllib

version = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
tag = os.environ["GITHUB_REF_NAME"]
if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version) or tag != f"v{version}":
    raise SystemExit(f"Expected a stable release tag matching Cargo.toml (v{version}), got {tag}")

changelog = Path("CHANGELOG.md").read_text(encoding="utf-8")
sections = re.split(r"^## ", changelog, flags=re.MULTILINE)
matches = [section for section in sections[1:] if section.startswith(f"{version} ")]
if len(matches) != 1:
    raise SystemExit(f"Expected one changelog entry for {version}")
heading, _, notes = matches[0].partition("\n")
match = re.fullmatch(rf"{re.escape(version)} \(([0-9]{{4}}-[0-9]{{2}}-[0-9]{{2}})\)", heading)
if not match or not notes.strip():
    raise SystemExit(f"Expected '## {version} (YYYY-MM-DD)' and release notes")
date.fromisoformat(match[1])
print(notes.strip())
