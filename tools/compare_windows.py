"""Compare installed Windows builds on the same recorded speech. Run from the repo root."""
import _winapi
import argparse
import ctypes as c
from ctypes import wintypes as w
import json
from pathlib import Path
import statistics
import subprocess as sp
import time
import wave

from resource_monitor import SampleSummary, functions, process_tree, sample

ROOT = Path(__file__).resolve().parents[1]
OLD = ROOT / "dist/DeskDict-WindowsStyle"
NEW = ROOT / "dist/Nevisa"
kernel = c.WinDLL("kernel32", use_last_error=True)
user = c.WinDLL("user32", use_last_error=True)
kernel.CreateJobObjectW.restype = w.HANDLE
kernel.AssignProcessToJobObject.argtypes = [w.HANDLE, w.HANDLE]
kernel.QueryInformationJobObject.argtypes = [w.HANDLE, w.INT, w.LPVOID, w.DWORD, w.LPVOID]
kernel.ResumeThread.argtypes = [w.HANDLE]
kernel.ResumeThread.restype = w.DWORD
user.GetWindowThreadProcessId.argtypes = [w.HWND, c.POINTER(w.DWORD)]
user.GetWindowTextW.argtypes = [w.HWND, w.LPWSTR, w.INT]
user.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
user.IsWindowVisible.argtypes = [w.HWND]


def panel(pids):
    result = []
    @c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
    def visit(hwnd, _):
        pid = w.DWORD()
        user.GetWindowThreadProcessId(hwnd, c.byref(pid))
        if pid.value in pids and user.IsWindowVisible(hwnd):
            title = c.create_unicode_buffer(256)
            user.GetWindowTextW(hwnd, title, len(title))
            if title.value in ("Nevisa", "DeskDict"):
                result.append(hwnd)
        return True
    user.EnumWindows(visit, 0)
    return next(iter(result), None)


def idle(folder, seconds):
    api = functions()
    proc = sp.Popen([folder / ("Nevisa.exe" if folder == NEW else "DeskDict.exe")], creationflags=sp.CREATE_NO_WINDOW)
    hwnd = None
    try:
        deadline = time.monotonic() + 15
        while not hwnd:
            if proc.poll() is not None or time.monotonic() > deadline:
                raise RuntimeError(f"No panel from {folder}")
            time.sleep(.1)
            hwnd = panel(process_tree(proc.pid, api))
        time.sleep(1)
        summary = SampleSummary()
        start = time.monotonic()
        while True:
            pids = process_tree(proc.pid, api)
            if not pids:
                raise RuntimeError("Panel exited during measurement")
            summary.add(sample(pids, api))
            elapsed = time.monotonic() - start
            if elapsed >= seconds:
                break
            time.sleep(min(.25, seconds - elapsed))
        return {"processes": len(pids), "cpu_ms": round(summary.cpu_seconds * 1000, 2),
                "peak_tree_working_set_mib": round(summary.peak_working_set / 2**20, 2)}
    finally:
        if hwnd:
            user.PostMessageW(hwnd, 0x10, 0, 0)
        try:
            proc.wait(timeout=5)
        except sp.TimeoutExpired:
            proc.kill()
            proc.wait()


class Accounting(c.Structure):
    _fields_ = [(name, c.c_int64) for name in ("user", "kernel", "period_user", "period_kernel")] + [
        (name, w.DWORD) for name in ("faults", "total", "active", "terminated")]


def decode(args):
    # Start suspended to include even the short-lived bootloader and all children.
    job = kernel.CreateJobObjectW(None, None)
    if not job:
        raise c.WinError(c.get_last_error())
    process = thread = None
    try:
        api = functions()
        process, thread, pid, _ = _winapi.CreateProcess(
            None, sp.list2cmdline(args), None, None, False,
            sp.CREATE_NO_WINDOW | 4, None, None, sp.STARTUPINFO())
        if not kernel.AssignProcessToJobObject(job, process):
            raise c.WinError(c.get_last_error())
        start = time.monotonic()
        if kernel.ResumeThread(thread) == 0xffffffff:
            raise c.WinError(c.get_last_error())
        peak = 0
        while _winapi.WaitForSingleObject(process, 20) == 258:
            if time.monotonic() - start > 120:
                raise TimeoutError("Decode timed out")
            try:
                values = sample(process_tree(pid, api), api)
            except OSError as exc:
                if exc.winerror not in (6, 87, 299):
                    raise
                continue  # A child exited between snapshot and sampling.
            peak = max(peak, sum(memory for cpu, memory in values.values()))
        elapsed = time.monotonic() - start
        if _winapi.GetExitCodeProcess(process):
            raise RuntimeError(f"Decode failed for {args[0]}")
        account = Accounting()
        if not kernel.QueryInformationJobObject(job, 1, c.byref(account), c.sizeof(account), None):
            raise c.WinError(c.get_last_error())
        if not peak or not account.total:
            raise RuntimeError("No samples. Use a longer recording.")
        return {"processes": account.total, "cpu_ms": round((account.user + account.kernel) / 10000, 2),
                "elapsed_ms": round(elapsed * 1000, 2),
                "peak_tree_working_set_mib": round(peak / 2**20, 2)}
    finally:
        if process and _winapi.WaitForSingleObject(process, 0) == 258:
            _winapi.TerminateProcess(process, 1)
        for handle in [thread, process, job]:
            if handle:
                _winapi.CloseHandle(handle)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("wav", type=Path)
    parser.add_argument("--seconds", type=int, default=10)
    parser.add_argument("--runs", type=int, default=3)
    args = parser.parse_args()
    if args.seconds < 2 or args.runs < 1 or c.sizeof(c.c_void_p) != 8:
        parser.error("Use 64-bit Python, at least two idle seconds and at least one run")
    with wave.open(str(args.wav)) as f:
        duration = f.getnframes() / f.getframerate()
    commands = {"python": [OLD / "dictate.exe"], "rust": [NEW / "Nevisa.exe", "--cli"]}
    for command in commands.values():
        command.extend(["--lang", "en", "--wav", args.wav.resolve()])
    texts = [sp.check_output(cmd).strip() for cmd in commands.values()]
    if not texts[0] or texts[0] != texts[1]:
        raise RuntimeError("Expected identical nonempty speech transcripts")
    results = {"idle_seconds": args.seconds, "wav_seconds": duration, "transcripts_match": True}
    for key, folder in [("python", OLD), ("rust", NEW)]:
        results[key] = {"idle": idle(folder, args.seconds), "decode": []}
    for i in range(args.runs):
        for key in list(commands)[::1 if i % 2 == 0 else -1]:
            results[key]["decode"].append(decode(commands[key]))
    for key in commands:
        runs = results[key]["decode"]
        results[key]["median"] = {k: statistics.median(r[k] for r in runs) for k in runs[0]}
    print(json.dumps(results, indent=2))


if __name__ == "__main__":
    main()
