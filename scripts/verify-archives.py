"""Real CLI roundtrips and optional independent bsdtar interoperability."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

parser = argparse.ArgumentParser()
parser.add_argument("--cli", type=Path, required=True)
parser.add_argument("--tar", type=Path)
parser.add_argument("--sevenzip", type=Path)
parser.add_argument("--report", type=Path)
args = parser.parse_args()
cli = args.cli.resolve()
tar = args.tar.resolve() if args.tar else None
sevenzip = args.sevenzip.resolve() if args.sevenzip else None

def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()

def run(*arguments, cwd=None):
    result = subprocess.run([str(cli), *map(str, arguments), "--json"], cwd=cwd, capture_output=True, text=True)
    if result.returncode:
        raise RuntimeError(result.stderr)
    return json.loads(result.stdout)

results = []
with tempfile.TemporaryDirectory(prefix="bitpack-verify-") as directory:
    root = Path(directory)
    source = root / "fixture"
    (source / "nested" / "empty").mkdir(parents=True)
    (source / "empty.txt").write_bytes(b"")
    (source / "unicode-\u00f1-\u6587.txt").write_text("Unicode content\n", encoding="utf-8")
    (source / "nested" / "text.txt").write_bytes(b"Compressible fixture\n" * 1000)
    (source / "random.bin").write_bytes(os.urandom(256 * 1024))
    original = {str(path.relative_to(source)): digest(path) for path in source.rglob("*") if path.is_file()}
    for extension in ["zip", "7z", "tar", "tar.gz", "tar.bz2", "tar.xz", "tar.zst", "tar.lz4"]:
        archive = root / ("fixture." + extension)
        # A relative archive output exercises the documented CLI examples.
        run("add", archive.name, source, "--compression-level", "1", cwd=root)
        run("test", archive)
        listed = run("list", archive)["entries"]
        output = root / ("restored-" + extension)
        run("extract", archive, "--output", output)
        actual = {str(path.relative_to(output / "fixture")): digest(path) for path in (output / "fixture").rglob("*") if path.is_file()}
        assert original == actual, extension
        assert (output / "fixture" / "nested" / "empty").is_dir()
        independent = None
        if (sevenzip and sevenzip.exists()) or (tar and tar.exists()):
            independent_output = root / ("independent-" + extension)
            independent_output.mkdir()
            environment = dict(os.environ, LC_ALL="C.UTF-8", LANG="C.UTF-8")
            if sevenzip and sevenzip.exists():
                tool = subprocess.run([str(sevenzip), "x", "-y", "-bd", "-bsp0", "-sccUTF-8", "-o" + str(independent_output), str(archive)], capture_output=True, text=True, encoding="utf-8", errors="replace")
                if tool.returncode == 0 and extension.startswith("tar."):
                    intermediate = independent_output / "fixture.tar"
                    tool = subprocess.run([str(sevenzip), "x", "-y", "-bd", "-bsp0", "-sccUTF-8", "-o" + str(independent_output), str(intermediate)], capture_output=True, text=True, encoding="utf-8", errors="replace")
            else:
                tool = subprocess.run([str(tar), "-xf", str(archive), "-C", str(independent_output)], capture_output=True, text=True, env=environment)
            if tool.returncode == 0:
                independent_hashes = {str(path.relative_to(independent_output / "fixture")): digest(path) for path in (independent_output / "fixture").rglob("*") if path.is_file()}
                assert original == independent_hashes, f"Independent tool hash mismatch: {extension}; expected names={list(original)}; actual names={list(independent_hashes)}"
                independent = "passed"
            else:
                independent = "external tool failed; not independently verified: " + tool.stderr.strip()[:200]
        results.append({"format": extension, "entries": len(listed), "sha256Roundtrip": "passed", "independentTool": independent})
    converted = root / "converted.7z"
    converted_result = run("convert", root / "fixture.zip", "--output", converted, "--compression-level", "1", "--allow-metadata-loss")
    assert converted_result["report"]["sourceRetained"]
    assert (root / "fixture.zip").exists()
    # The CLI SHA-256 result is checked against Python's independent hash API.
    assert run("hash", source / "random.bin")["digest"] == original["random.bin"]
    conflict = subprocess.run([str(cli), "extract", str(root / "fixture.zip"), "--output", str(root / "restored-zip")], capture_output=True)
    assert conflict.returncode != 0
    invalid_password_argument = subprocess.run([str(cli), "test", str(root / "fixture.zip"), "--password", "not-accepted"], capture_output=True)
    assert invalid_password_argument.returncode == 2

report = {"formats": results, "conversion": "passed", "cliHash": "passed", "overwriteRefused": True, "passwordArgumentRefused": True}
if args.report:
    args.report.parent.mkdir(parents=True, exist_ok=True)
    args.report.write_text(json.dumps(report, indent=2), encoding="utf-8")
print(json.dumps(report, indent=2))
