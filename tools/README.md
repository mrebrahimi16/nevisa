# Windows resource comparison

Use 64-bit Python 3 on Windows with both portable folders from this repository's build history. The previous Python build should be in `dist/DeskDict-WindowsStyle` and the Rust build in `dist/DeskDict-Rust`. Supply a mono, 16 kHz, 16-bit PCM WAV containing English speech. Run from the repository root with other dictation windows closed.

```powershell
python tools/compare_windows.py speech.wav --seconds 20 --runs 5
```

The script verifies equal, nonempty transcripts first. It opens each panel separately, waits for it to be visible, gives it one second to settle and samples the process tree every 250 ms. Only the test windows are closed. The CLI runs then alternate order. Each run starts a fresh process. Windows Job Objects count CPU time for the program and descendants, including processes that exit before the final measurement. During transcription the monitor waits 20 ms between process tree samples.

The JSON includes individual timings and medians. CPU time is the sum of user and kernel time across cores. Elapsed time includes startup, model loading, transcription and exit. Peak working set sums resident pages across the process tree at each sample. It may double-count shared pages or miss short peaks. A CLI job may include Windows console helpers.

Use the same recording and hardware when comparing builds. The WAV comparison exercises full-context decoding. It does not measure continuous microphone capture or streaming performance. PyInstaller extracts the older build into its temporary directory, so set TEMP and TMP to a suitable drive before testing.

## Local measurements

The Windows x64 GNU build was compared with DeskDict-WindowsStyle on this workstation. The WAV contained 13.63 seconds of synthetic English speech. Both CLIs produced identical nonempty text. CPU time and elapsed time include starting each CLI.

| Metric | Python build | Rust build |
| --- | ---: | ---: |
| Idle GUI process count | 2 | 1 |
| Peak sampled working set, idle | 36.12 MiB | 8.16 MiB |
| CPU time, 20 s idle | 15.62 ms | 15.62 ms |
| Median peak sampled working set, WAV | 161.33 MiB | 91.69 MiB |
| Median CPU time, WAV | 2218.75 ms | 1859.38 ms |
| Median elapsed time, WAV | 2000 ms | 1063 ms |

WAV results are medians of five launches per build. The initial Rust panel with an animated default button measured 10.30 MiB and 46.88 ms CPU over 20 seconds. The table uses the follow-up idle reading after changing only that button style. Idle CPU times are close to the timer resolution. No default microphone was available for a live capture benchmark.

## Streaming check

After building the Windows folder, feed recorded English speech into the GUI decoder in 100 ms blocks. This test checks automatic language detection and verifies that the worker delivers text before the end of the stream.

```powershell
$env:DESKDICT_TEST_WAV = 'speech.wav'
cargo test --release --locked --offline --features windows-app -- --include-ignored
```

## Manual microphone comparison

Start a build and run `python tools/resource_monitor.py --pid PID --seconds 60`. Choose the outer DeskDict process so the sample includes the earlier launcher and recognizer. Use the same input, model, language, pause and duration for each build. Compare idle and recording separately. CPU percent is relative to one logical core and may exceed 100%.

This manual monitor samples once per second and excludes CPU consumed before the first sample for each process. Use a long interval and repeat trials. The automated WAV comparison above uses Windows job accounting to capture short-lived CPU work.
