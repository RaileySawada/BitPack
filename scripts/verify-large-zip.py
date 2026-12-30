"""Exercise ZIP64 with one file larger than 4 GiB, using only owned temp files."""
import argparse
import ctypes
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time
import zipfile

parser = argparse.ArgumentParser()
parser.add_argument('--cli', required=True, type=Path)
parser.add_argument('--report', required=True, type=Path)
args = parser.parse_args()
cli = args.cli.resolve()
size = 4 * 1024**3 + 1024**2
if shutil.disk_usage(tempfile.gettempdir()).free < size * 3 + 1024**3:
    parser.error('This test requires at least 14 GiB free in the temp volume.')

def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()

def run(*arguments):
    started = time.perf_counter()
    subprocess.run([str(cli), *map(str, arguments), '--quiet'], check=True, timeout=600)
    return time.perf_counter() - started

with tempfile.TemporaryDirectory(prefix='bitpack-zip64-') as temporary:
    root = Path(temporary)
    source = root / 'large.bin'
    with source.open('wb') as stream:
        if os.name == 'nt':
            # Mark our fixture sparse before extending it. No system settings change.
            import msvcrt
            kernel = ctypes.WinDLL('kernel32', use_last_error=True)
            kernel.DeviceIoControl.argtypes = [ctypes.c_void_p, ctypes.c_ulong, ctypes.c_void_p, ctypes.c_ulong,
                                               ctypes.c_void_p, ctypes.c_ulong, ctypes.c_void_p, ctypes.c_void_p]
            returned = ctypes.c_ulong()
            if not kernel.DeviceIoControl(msvcrt.get_osfhandle(stream.fileno()), 0x900C4, None, 0, None, 0,
                                           ctypes.byref(returned), None):
                raise ctypes.WinError(ctypes.get_last_error())
        stream.write(b'BitPack ZIP64 fixture start')
        ending = b'end of deterministic ZIP64 data!!'
        stream.seek(size - len(ending))
        stream.write(ending)
    assert source.stat().st_size == size
    original = digest(source)
    archive = root / 'large.zip'
    create = run('add', archive, source, '--compression-level', '1')
    assert archive.stat().st_size < 256 * 1024**2, 'Fixture should compress below 256 MiB'
    with zipfile.ZipFile(archive) as zipped:
        entry = zipped.getinfo('large.bin')
        assert entry.file_size == size and entry.extract_version >= 45
        # Python independently streams and hashes the ZIP64 entry.
        with zipped.open(entry) as stream:
            assert hashlib.file_digest(stream, 'sha256').hexdigest() == original
    report = {'format': 'ZIP64 Deflate (level 1)', 'fileBytes': size, 'archiveBytes': archive.stat().st_size,
              'createAndVerifySeconds': create, 'sha256': original,
              'engineCreateAndVerify': True, 'pythonZip64ReadVerified': True, 'engineRoundtripVerified': False}
    args.report.parent.mkdir(parents=True, exist_ok=True)
    try:
        report['extractSeconds'] = run('extract', archive, '--output', root / 'restored')
        assert digest(root / 'restored' / 'large.bin') == original
        report['engineRoundtripVerified'] = True
    except Exception as error:
        report['extractionError'] = str(error)
        report['finalDestinationExistsBeforeCleanup'] = (root / 'restored').exists()
        raise
    finally:
        args.report.write_text(json.dumps(report, indent=2), encoding='utf-8')
        print(json.dumps(report, indent=2))
