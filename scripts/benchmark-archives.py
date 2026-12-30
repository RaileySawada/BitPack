"""Repeatable release ZIP comparison on an owned, reproducible fixture.

All create timings include a separate integrity check for external tools because
BitPack always verifies creation. Timings include process startup and filesystem
cache effects. They are not claims about equivalent codec implementations.
"""
import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import platform
import random
import statistics
import subprocess
import tempfile
import time
import zipfile

parser = argparse.ArgumentParser()
parser.add_argument('--cli', required=True, type=Path)
parser.add_argument('--sevenzip', type=Path)
parser.add_argument('--winrar', type=Path)
parser.add_argument('--runs', type=int, default=5)
parser.add_argument('--report', required=True, type=Path)
args = parser.parse_args()
if not 5 <= args.runs <= 20:
    parser.error('Use 5 to 20 repetitions.')
cli = args.cli.resolve()

def run(command, cwd):
    result = subprocess.run([str(value) for value in command], cwd=cwd, capture_output=True, timeout=180)
    if result.returncode:
        raise RuntimeError(f'{command[0]} failed: {result.stderr.decode(errors="replace")[:300]}')

def hashes(directory):
    return {str(p.relative_to(directory)): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in directory.rglob('*') if p.is_file()}

with tempfile.TemporaryDirectory(prefix='bitpack-benchmark-') as temporary:
    root = Path(temporary)
    fixture = root / 'fixture'
    fixture.mkdir()
    # 32 MiB total: 16 MiB of structured text and 16 MiB deterministic noise.
    phrase = b'BitPack reproducible archive fixture: item=12345 status=ready\n'
    text = (phrase * ((1024 * 1024 // len(phrase)) + 1))[:1024 * 1024]
    noise = random.Random(20261230)
    for i in range(16):
        (fixture / f'text-{i:02}.txt').write_bytes(text)
        (fixture / f'binary-{i:02}.bin').write_bytes(noise.randbytes(1024 * 1024))
    (fixture / 'empty').mkdir()
    original = hashes(fixture)
    tools = [('BitPack', cli)]
    if args.sevenzip:
        tools.append(('7-Zip', args.sevenzip.resolve()))
    if args.winrar:
        tools.append(('WinRAR', args.winrar.resolve()))
    results = {name: [] for name, _ in tools}
    # Rotate tool order to reduce a fixed ordering bias; no cold-cache claim.
    for repetition in range(args.runs):
        order = tools[repetition % len(tools):] + tools[:repetition % len(tools)]
        for name, executable in order:
            archive = root / f'{name}-{repetition}.zip'
            destination = root / f'{name}-{repetition}'
            started = time.perf_counter()
            if name == 'BitPack':
                run([executable, 'add', archive, fixture, '--compression-level', '6', '--quiet'], root)
            elif name == '7-Zip':
                run([executable, 'a', '-tzip', '-mm=Deflate', '-mx=5', '-mmt=1', '-bd', archive, 'fixture'], root)
                run([executable, 't', '-bd', archive], root)
            else:
                run([executable, 'a', '-afzip', '-m3', '-mt1', '-ibck', '-inul', archive, 'fixture'], root)
                run([executable, 't', '-ibck', '-inul', archive], root)
            create = time.perf_counter() - started
            with zipfile.ZipFile(archive) as zipped:
                methods = dict(Counter(entry.compress_type for entry in zipped.infolist() if not entry.is_dir()))
                if set(methods) - {zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED}:
                    raise RuntimeError(f'{name} used an unexpected ZIP method: {methods}')
            started = time.perf_counter()
            if name == 'BitPack':
                run([executable, 'extract', archive, '--output', destination, '--quiet'], root)
            elif name == '7-Zip':
                run([executable, 'x', '-y', '-bd', '-o' + str(destination), archive], root)
            else:
                destination.mkdir()
                run([executable, 'x', '-ibck', '-inul', archive, str(destination) + os.sep], root)
            extract = time.perf_counter() - started
            if hashes(destination / 'fixture') != original:
                raise RuntimeError(f'{name} failed SHA-256 comparison')
            if not (destination / 'fixture' / 'empty').is_dir():
                raise RuntimeError(f'{name} lost empty directory')
            results[name].append({'createAndVerifySeconds': create, 'extractSeconds': extract,
                                  'archiveBytes': archive.stat().st_size, 'zipMethodCounts': methods, 'sha256RoundtripVerified': True})
    summary = {}
    for name, measurements in results.items():
        summary[name] = {'runs': measurements}
        for key in ('createAndVerifySeconds', 'extractSeconds', 'archiveBytes'):
            values = [r[key] for r in measurements]
            summary[name][key] = {'median': statistics.median(values), 'min': min(values), 'max': max(values)}
    report = {'platform': platform.platform(), 'architecture': platform.machine(),
              'processor': platform.processor(), 'logicalProcessors': os.cpu_count(), 'python': platform.python_version(),
              'inputBytes': 32 * 1024 * 1024, 'files': 32, 'seed': 20261230,
              'datasetSha256': original, 'format': 'ZIP Deflate', 'workers': 1,
              'presets': {'BitPack': 6, '7-Zip': 5, 'WinRAR': 3},
              'notes': 'Warm/unspecified OS cache; startup included; different codec implementations/presets; no speed superiority claim.',
              'peakMemoryBytes': None, 'cpuSeconds': None, 'results': summary}
    args.report.parent.mkdir(parents=True, exist_ok=True)
    args.report.write_text(json.dumps(report, indent=2), encoding='utf-8')
    print(json.dumps({name: {k: v for k, v in value.items() if k != 'runs'} for name, value in summary.items()}, indent=2))
