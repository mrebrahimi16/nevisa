"""Measure a Windows process tree while the user operates the application."""
import argparse
import ctypes as c
from ctypes import wintypes as w
import json
import time


class SampleSummary:
    def __init__(self):
        self.previous = {}
        self.cpu_seconds = 0.0
        self.peak_working_set = 0
        self.samples = 0

    def add(self, processes):
        self.peak_working_set = max(self.peak_working_set, sum(memory for _, memory in processes.values()))
        for pid, (cpu, _) in processes.items():
            if pid in self.previous:
                self.cpu_seconds += max(0, cpu - self.previous[pid])
        self.previous = {pid: cpu for pid, (cpu, _) in processes.items()}
        self.samples += 1


class ProcessEntry(c.Structure):
    _fields_ = [("size", w.DWORD), ("usage", w.DWORD), ("pid", w.DWORD),
                ("heap", c.c_size_t), ("module", w.DWORD), ("threads", w.DWORD),
                ("parent", w.DWORD), ("priority", w.LONG), ("flags", w.DWORD),
                ("exe", w.WCHAR * 260)]


class Counters(c.Structure):
    _fields_ = [("size", w.DWORD), ("faults", w.DWORD)] + [
        (name, c.c_size_t) for name in ("peak_working_set", "working_set", "peak_paged_pool",
          "paged_pool", "peak_nonpaged_pool", "nonpaged_pool", "pagefile", "peak_pagefile")]


def functions():
    kernel = c.WinDLL("kernel32", use_last_error=True)
    psapi = c.WinDLL("psapi", use_last_error=True)
    def api(dll, name, result, *args):
        fn = getattr(dll, name)
        fn.restype, fn.argtypes = result, args
        return fn
    return (
        api(kernel, "CreateToolhelp32Snapshot", w.HANDLE, w.DWORD, w.DWORD),
        api(kernel, "Process32FirstW", w.BOOL, w.HANDLE, c.POINTER(ProcessEntry)),
        api(kernel, "Process32NextW", w.BOOL, w.HANDLE, c.POINTER(ProcessEntry)),
        api(kernel, "OpenProcess", w.HANDLE, w.DWORD, w.BOOL, w.DWORD),
        api(kernel, "GetProcessTimes", w.BOOL, w.HANDLE, c.POINTER(w.FILETIME), c.POINTER(w.FILETIME), c.POINTER(w.FILETIME), c.POINTER(w.FILETIME)),
        api(psapi, "GetProcessMemoryInfo", w.BOOL, w.HANDLE, c.POINTER(Counters), w.DWORD),
        api(kernel, "CloseHandle", w.BOOL, w.HANDLE),
    )


def process_tree(root, api):
    snapshot, first, next_entry, _, _, _, close = api
    handle = snapshot(2, 0)
    if handle == c.c_void_p(-1).value:
        raise c.WinError(c.get_last_error())
    parents = {}
    try:
        entry = ProcessEntry()
        entry.size = c.sizeof(entry)
        ok = first(handle, c.byref(entry))
        while ok:
            parents[entry.pid] = entry.parent
            ok = next_entry(handle, c.byref(entry))
    finally:
        close(handle)
    if root not in parents:
        return set()
    found = {root}
    while True:
        extended = found | {pid for pid, parent in parents.items() if parent in found}
        if extended == found:
            return found
        found = extended


def sample(pids, api):
    _, _, _, open_process, get_times, get_memory, close = api
    result = {}
    for pid in pids:
        handle = open_process(0x0410, False, pid)
        if not handle:
            raise c.WinError(c.get_last_error())
        try:
            created, exited, kernel, user = (w.FILETIME() for _ in range(4))
            counters = Counters()
            counters.size = c.sizeof(counters)
            if not get_times(handle, c.byref(created), c.byref(exited), c.byref(kernel), c.byref(user)):
                raise c.WinError(c.get_last_error())
            if not get_memory(handle, c.byref(counters), counters.size):
                raise c.WinError(c.get_last_error())
            def seconds(value):
                return (value.dwHighDateTime * 2**32 + value.dwLowDateTime) / 10_000_000
            result[pid] = (seconds(kernel) + seconds(user), counters.working_set)
        finally:
            close(handle)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pid", type=int, required=True, help="GUI process ID")
    parser.add_argument("--seconds", type=int, default=30)
    args = parser.parse_args()
    if args.seconds < 2:
        parser.error("--seconds must be at least 2")
    api = functions()
    summary = SampleSummary()
    start = time.monotonic()
    while True:
        pids = process_tree(args.pid, api)
        if not pids:
            raise SystemExit("The target process exited; no complete measurement was recorded.")
        summary.add(sample(pids, api))
        elapsed = time.monotonic() - start
        if elapsed >= args.seconds:
            break
        time.sleep(min(1, args.seconds - elapsed))
    print(json.dumps({"pid": args.pid, "elapsed_seconds": round(elapsed, 2),
                      "samples": summary.samples, "cpu_seconds": round(summary.cpu_seconds, 3),
                      "average_cpu_percent_one_core": round(100 * summary.cpu_seconds / elapsed, 2),
                      "peak_tree_working_set_mib": round(summary.peak_working_set / 1048576, 2)}, indent=2))


if __name__ == "__main__":
    main()
