# Windows performance checks

Nevisa uses one process. Compile this optional Rust utility separately from the app. It has no crate dependencies.

```powershell
rustc --edition 2024 -O tools/bench.rs -o target/bench.exe
.\target\bench.exe wav .\dist\Nevisa\Nevisa.exe speech.wav
Get-Process Nevisa
.\target\bench.exe pid 1234 30
```

Replace 1234 with the Nevisa process ID. Run once idle and again while dictating. The PID mode samples every 250 ms. WAV mode starts a fresh CLI process, includes startup and model loading, and samples every 20 ms. Use the same mono 16 kHz 16-bit PCM WAV on the same machine and compare medians of repeated runs. Check transcript quality separately.

CPU time sums user and kernel time across cores. A sampled peak can miss brief spikes. The tool measures only the selected process.

## Streaming check

After preparing the portable folder, use an English recording to verify that automatic language detection delivers text before recording ends.

```powershell
$env:NEVISA_TEST_WAV = 'speech.wav'
cargo test --release --locked --offline -- --include-ignored
```
