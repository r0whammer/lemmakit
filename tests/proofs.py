"""Run inside the pinned shell with lemmakit on PATH and warmed sample dependencies."""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile


def check(*args, code=0, message=""):
    result = subprocess.run(args, capture_output=True, text=True, cwd=root)
    output = result.stdout + result.stderr
    if result.returncode != code or message not in output:
        raise RuntimeError(f"{args} returned {result.returncode}, expected {code} {message}\n{output}")
    print("ok", *args, message, flush=True)
    return result.stdout


for config in ("sample/lemma.json", "sample/alternate/check.json"):
    subprocess.run([shutil.which("lemmakit"), "validate", config], env={"PATH": ""}, check=True)


with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp) / "copy"
    shutil.copytree("sample", root, ignore=shutil.ignore_patterns(".lake", "target"))
    lake = root / "proofs/.lake"
    lake.mkdir()
    (lake / "packages").symlink_to(Path("sample/proofs/.lake/packages").resolve())
    check("git", "init", "-q")
    check("git", "add", "ledger.json")
    check("git", "-c", "user.name=Test", "-c", "user.email=test@example.invalid",
          "commit", "-qm", "baseline")
    check("lemmakit", "compare", "lemma.json", "HEAD")
    unchanged = check("lemmakit", "compare", "lemma.json", "HEAD", "--json")
    assert json.loads(unchanged) == []
    for flags in ([], ["--json"]):
        failed = check("lemmakit", "compare", "lemma.json", "missing-base", *flags, code=1)
        assert not failed
    rule = root / "src/lib.rs"
    original = rule.read_text()
    rule.write_text(original.replace("10", "11"))
    check("lemmakit", "model", "lemma.json", code=1, message="stale")
    rule.write_text(original)
    proof = root / "proofs/Bounds.lean"
    prefix = proof.read_text().split(" := by")[0]
    proof.write_text(prefix + " := by sorry\n")
    check("lemmakit", "audit", "lemma.json", code=1, message="forbidden proof token")
    proof.write_text(prefix + " := by exact sorryAx _ true\n")
    check("lemmakit", "audit", "lemma.json", code=1, message="unexpected axioms")
    proof.write_text(prefix.split(" : Bounds.cap")[0] + " : n = n := rfl\n")
    check("lemmakit", "audit", "lemma.json", code=1, message="must directly mention")
    proof.write_text(prefix.split(" = ok")[0] + " = Bounds.cap n := rfl\n")
    check("lemmakit", "ledger", "lemma.json", code=1, message="stale ledger")
    check("lemmakit", "ledger", "lemma.json", "--write")
    check("lemmakit", "compare", "lemma.json", "HEAD", code=3, message="changed guarantee")
    report = json.loads(check("lemmakit", "compare", "lemma.json", "HEAD", "--json", code=3))
    assert report[0]["property_id"] == "counter.upper-limit"
    assert report[0]["old"]["theorem"]["statement"] != report[0]["new"]["theorem"]["statement"]
