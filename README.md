# DeskDict

[فارسی](README.fa.md)

DeskDict is an offline English and Persian dictation application for Windows and Ubuntu GNOME. It uses [TinyASR](https://github.com/dkaraush/tinyasr) for recognition and Silero VAD for voice activity detection. Audio and recognition stay on the device.

## Platform support

| Feature | Windows | Ubuntu GNOME |
| --- | --- | --- |
| Interface | Floating panel or movable dot | Floating GTK panel |
| Transcription | Final phrases are inserted during recording | Transcription starts after Stop |
| Language | Auto, English or Persian | English or Persian |
| Shortcut | Ctrl+Alt+D | Configure a custom shortcut |
| Microphone | Default Windows input | Default PipeWire input |

Windows automatic detection chooses English or Persian from speech and can change during a recording. Short or ambiguous speech can be misidentified. The Windows pause setting ranges from 0.2 to 3 seconds: shorter pauses can split sentences, and processing adds delay. Processing progress is shown when audio remains after Stop.

## Windows

Double-click `DeskDict.exe` to open the panel. Keep its adjacent `models` folder when moving the portable build. The same x64 executable provides the GUI, CLI and recognizer. Users need neither Python nor Rust. A console window may briefly appear on launch because the executable supports standard terminal input and output.

Choose the default microphone in Sound settings and allow microphone access for desktop apps. Click the language button to cycle through Auto, English and فارسی. Click the pause value to cycle through 0.2, 0.3, 0.5, 1, 2 and 3 seconds. The default is 1 second.

Focus the destination field and press **Record** or **Ctrl+Alt+D**. Click **Dot** for a compact button. Drag to move it, left-click to start or stop recording, and right-click to reopen the panel. Teal means ready, red means recording and amber means finishing.

DeskDict checks the foreground window and focused control before sending each phrase as Unicode input. If they differ from the original destination or sending fails, automatic insertion stops for that session. **Copy** retains the full transcript. Some editors share a single native control across fields and elevated apps can reject input. Stop flushes pending speech. Wait for the result before closing.

## Ubuntu GNOME

Install a built package with `sudo apt install ./deskdict_0.1.0_amd64.deb`, or run `./DeskDict` from the portable output directory. The Linux frontend requires GNOME, GTK 3, AT-SPI, PipeWire tools, XWayland and system Python. The package declares these runtime dependencies.

Select English or Persian, focus the destination field, record, and press Stop. If insertion fails, use **Copy**. In GNOME keyboard settings create a custom shortcut with the absolute path to the launcher followed by `--toggle` (for the installed package: `/usr/bin/deskdict --toggle`).

The widget runs through XWayland and uses AT-SPI to insert into the focused accessible field, including supported native Wayland apps. Password fields, selections, terminals, custom editors and some sandboxed applications may require copying instead. Other desktop environments can use the CLI.

## Command-line interface

From the portable Windows folder in PowerShell, run

```powershell
.\DeskDict.exe --cli --lang en
.\DeskDict.exe --cli --lang fa --wav speech.wav
.\DeskDict.exe --help
```

On Linux use `./dictate --lang en` or `./dictate --lang fa --wav speech.wav`.

Without `--wav`, speak after the prompt and press Enter to finish. Results are printed to standard output. WAV input must be mono, 16 kHz, signed 16-bit PCM. The CLI accepts English or Persian and defaults to English. The installed Linux command is `deskdict-cli`.

## Architecture

Windows uses a native Win32 dialog and an event-driven Rust message loop. While recording, WinMM captures mono 16 kHz PCM in 100 ms blocks. A worker feeds them directly to TinyASR. If processing falls about a minute behind, capture stops and reports an error. Models are released after recognition. The CLI uses full-context decoding and buffers the recording in memory.

Linux uses Python, GTK/AT-SPI through PyGObject and `pw-record`. Its frontend passes recorded audio to a separate Rust `deskdict-engine` process. Both platforms read `models/en-fa.tzf` and `models/silero_vad.onnx` relative to the executable and configure up to four TinyASR threads.

## Build from source

Rust must support edition 2024. The repository vendors TinyASR and includes compressed models. `build.py` runs Cargo with `--locked --offline`, so the toolchain and required Rust dependencies must already be present. The build expands the models into `dist/DeskDict/models`.

**Linux:** Install Python 3, a Rust toolchain, a C linker and the runtime dependencies noted above. Run:

```sh
python3 build.py
./dist/DeskDict/DeskDict
```

For a Debian package, also install `dpkg-deb` and run `python3 package_installer.py`. The portable Linux folder still requires system Python and desktop libraries. Build for the target CPU architecture and a compatible glibc.

**Windows x64** requires Rust with a matching linker and resource compiler on PATH. The GNU build uses MinGW GCC and windres. The MSVC configuration uses link.exe and rc.exe. The packaging script uses only the Python 3 standard library.

```powershell
python build.py
.\dist\DeskDict-Rust\DeskDict.exe
cargo test --locked --offline --features windows-app
```

The portable output is `dist/DeskDict-Rust`. For an optional installer use Inno Setup 6.3+ and `python package_installer.py`. The source repository includes instructions in `tools/README.md` for CPU and memory measurements against the earlier Python build.

## Source and licenses

DeskDict and the vendored TinyASR code are GPL-3.0-or-later; see [LICENSE](LICENSE). TinyASR and the bundled model assets originate from upstream commit `e034289132667fa8e87dd8d474a4dc59d447b2dc`. See [the TinyASR README](https://github.com/dkaraush/tinyasr/blob/e034289132667fa8e87dd8d474a4dc59d447b2dc/README.md) for model, dataset and Silero VAD attribution. Distributors should review and satisfy the applicable source distribution and license requirements.
