"""Exercise the release gate without creating a tag or contacting a registry."""
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

script = Path(__file__).resolve().parents[1] / ".github/release.py"
entry = "## 1.2.3 (2026-01-31)\n\nFirst line.\n\n- Second line.\n"


def check(root, changelog, tag="v1.2.3", expected=None):
    (root / "CHANGELOG.md").write_text(changelog, encoding="utf-8")
    run = subprocess.run(
        [sys.executable, script], cwd=root, text=True, capture_output=True,
        env={**os.environ, "GITHUB_REF_NAME": tag},
    )
    if expected is None:
        assert run.returncode != 0, (tag, changelog)
    else:
        assert run.returncode == 0, run.stderr
        assert run.stdout == expected, run.stdout


with TemporaryDirectory() as tmp:
    root = Path(tmp)
    (root / "Cargo.toml").write_text('[package]\nversion = "1.2.3"\n', encoding="utf-8")
    check(root, "# Changelog\n" + entry + "## 1.2.2 (2025-12-31)\nOlder notes.",
          expected="First line.\n\n- Second line.\n")
    check(root, entry, tag="v1.2.4")
    check(root, entry, tag="1.2.3")
    check(root, entry.replace("2026-01-31", "unreleased"))
    check(root, entry.replace("2026-01-31", "2026-02-31"))
    check(root, entry.splitlines()[0])
    check(root, entry + entry)
    check(root, "# Changelog\n")
