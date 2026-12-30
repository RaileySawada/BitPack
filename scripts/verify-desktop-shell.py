"""Verify real desktop Explorer extraction using owned temporary fixtures."""
from pathlib import Path
import argparse, ctypes, json, os, subprocess, tempfile, time, zipfile
parser = argparse.ArgumentParser()
parser.add_argument('--exe', type=Path, required=True)
parser.add_argument('--report', type=Path, required=True)
args = parser.parse_args()
fixture = tempfile.TemporaryDirectory(prefix='bitpack-desktop-shell-')
base = Path(fixture.name)
exe = args.exe.resolve()
user32 = ctypes.WinDLL('user32', use_last_error=True)
callback_type = ctypes.WINFUNCTYPE(ctypes.c_bool, ctypes.c_void_p, ctypes.c_void_p)
user32.GetWindowThreadProcessId.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_ulong)]
user32.PostMessageW.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_size_t, ctypes.c_ssize_t]
results = []
for action in ['extract-here', 'extract-folder']:
    folder = base / action
    folder.mkdir()
    archive = folder / 'Workspace & notes.zip'
    with zipfile.ZipFile(archive, 'w', compression=zipfile.ZIP_DEFLATED) as output:
        output.writestr('notice.txt', 'BitPack shell launch test.')
    environment = dict(os.environ)
    environment['WEBVIEW2_USER_DATA_FOLDER'] = str(folder / 'WebViewProfile')
    startup = subprocess.STARTUPINFO()
    startup.dwFlags |= subprocess.STARTF_USESHOWWINDOW
    startup.wShowWindow = 0
    process = subprocess.Popen([str(exe), '--shell-action', action, '--', str(archive)], env=environment, startupinfo=startup)
    expected = folder / ('Workspace & notes/notice.txt' if action == 'extract-folder' else 'notice.txt')
    try:
        deadline = time.monotonic() + 30
        while time.monotonic() < deadline and not expected.exists() and process.poll() is None:
            time.sleep(0.15)
        assert expected.exists(), f'{action}: no extraction output; process exit={process.poll()}'
        assert expected.read_text() == 'BitPack shell launch test.'
        results.append({'action': action, 'pid': process.pid, 'output': str(expected), 'passed': True})
    finally:
        @callback_type
        def close_window(window, unused):
            owner = ctypes.c_ulong()
            user32.GetWindowThreadProcessId(window, ctypes.byref(owner))
            if owner.value == process.pid:
                user32.PostMessageW(window, 0x0010, 0, 0)
            return True
        user32.EnumWindows(close_window, None)
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.terminate()
            process.wait(timeout=5)
args.report.parent.mkdir(parents=True, exist_ok=True)
args.report.write_text(json.dumps(results, indent=2), encoding='utf-8')
print(json.dumps({'results': results, 'evidence': str(args.report)}))
fixture.cleanup()
