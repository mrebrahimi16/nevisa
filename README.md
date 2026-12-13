# Nevisa

[فارسی](README.fa.md)

**Dictate in English or Persian without an internet connection.** Nevisa types into the focused text field on Windows and Ubuntu GNOME. [TinyASR](https://github.com/dkaraush/tinyasr) recognizes speech and Silero VAD detects when you speak. Audio stays on your computer.

The repository includes the Rust recognition library and both compressed models. If you have the source code, follow [Build from source](#build-from-source). If you already have the portable folder, follow the instructions for your platform.

## Platform support

| Feature | Windows | Ubuntu GNOME |
| --- | --- | --- |
| Interface | Floating panel or movable dot | Floating GTK panel |
| Transcription | Final phrases are inserted during recording | Transcription starts after Stop |
| Language | Auto, English or Persian | English or Persian |
| Shortcut | Ctrl+Alt+D | Configure a custom shortcut |
| Microphone | Default Windows input | Default PipeWire input |

## Windows

Double-click `Nevisa.exe` (`DeskDict.exe` in source builds) to open the panel. Keep the `models` folder next to it. The portable Windows x64 build runs without a Python or Rust installation. A terminal window may briefly appear when launching from Explorer.

![Windows panel with hover help, dictation controls and Transcribe file](assets/windows-panel.png)

Hover over a control or focus it with the keyboard for help. Language and Pause also show help over their labels and **?** icons.

1. Select the default microphone in **Sound settings** and allow microphone access for desktop apps.
2. Choose **Language** and **Pause** from the dropdowns before recording.
3. Click where you want the text to appear, then press **Ctrl+Alt+D** or click **Start recording**. Keep the same field focused while you speak.
4. Press the shortcut again or click **Stop recording**. Wait for the last phrase to finish before closing the panel.

| Control | What it does |
| --- | --- |
| Language | **Auto** detects English or Persian from speech and can switch during a recording. For short or ambiguous phrases, select **English** or **Persian** directly. |
| Pause | The amount of silence that ends a phrase. Choose 0.5, 1, 2 or 3 seconds. Start with **1 s**. Shorter pauses can split a sentence. Recognition adds processing time. |
| Dot mode | Shrinks the panel to a floating dot. Click to start or stop, drag to move and right-click to restore the panel. Gray means ready, red means listening or a microphone error, blue means transcribing and amber means no speech was heard. |
| Copy | Copies the full transcript. Use it if automatic insertion stops or an editor rejects input. |

Nevisa checks the foreground window and focused control before sending each phrase as Unicode input. If the destination differs or sending fails, automatic insertion stops for that session. Some editors share a single native control across fields and elevated apps can reject input. If Windows reports no microphone, select a default input in **Sound settings** and press **Start recording** again.

### Save an audio recording as text

1. Choose **Auto**, **English** or **Persian** under **Language**. **Pause** applies only to microphone dictation.
2. Click **Transcribe file…** and select one recording. The panel shows how much audio has been processed. Use **Cancel** to stop.
3. When **Save transcript** opens, choose where to save the UTF-8 `.txt` file. For example, `meeting.wav` suggests `meeting.txt`. Windows asks before replacing an existing file. If you dismiss the save dialog, **Copy** still holds the transcript.

File transcription does not type into the active window. The picker offers WAV, MP3, M4A, AAC, FLAC and WMA. Playback codecs available through Windows Media Foundation determine which recordings can be decoded. If there is no speech, no file is written.

### Upgrading from the three-EXE build

| Previous executable | Current Windows build |
| --- | --- |
| `DeskDict.exe` | Opens the native Rust panel. |
| `dictate.exe` | Run `DeskDict.exe --cli` with the same `--lang` and `--wav` options. |
| `deskdict-engine.exe` | The panel and CLI call TinyASR directly in the same process. No separate engine file is required. |

## Ubuntu GNOME

Install a built package with `sudo apt install ./deskdict_0.1.0_amd64.deb`, or run `./DeskDict` from the portable output directory. The Linux frontend requires GNOME, GTK 3, AT-SPI, PipeWire tools, XWayland and system Python. The package declares these runtime dependencies.

Select English or Persian, focus the destination field, record, and press Stop. If insertion fails, use **Copy**. In GNOME keyboard settings create a custom shortcut with the absolute path to the launcher followed by `--toggle` (for the installed package: `/usr/bin/deskdict --toggle`).

The widget runs through XWayland and uses AT-SPI to insert into the focused accessible field, including supported native Wayland apps. Password fields, selections, terminals, custom editors and some sandboxed applications may require copying instead. Other desktop environments can use the CLI.

## Command-line interface

From the portable Windows folder in PowerShell, run

```powershell
.\Nevisa.exe --cli --lang en
.\Nevisa.exe --cli --lang fa --wav speech.wav
.\Nevisa.exe --cli --file "meeting.wav" --output "meeting.txt"
.\Nevisa.exe --help
```

On Linux use `./dictate --lang en` or `./dictate --lang fa --wav speech.wav`.

Without an input file, speak after the prompt and press Enter to finish. Microphone and `--wav` modes default to English and accept `--lang en` or `--lang fa`. The `--wav` option requires mono, 16 kHz, signed 16-bit PCM. The installed Linux command is `deskdict-cli`.

On Windows, `--file` reads one recording through the same decoder as the panel and defaults to `--lang auto`. All Windows CLI modes print to standard output unless you supply `--output` with a new `.txt` path. The CLI refuses to overwrite an existing file.

## Architecture

Windows uses a native Win32 dialog and an event-driven Rust message loop. While recording, WinMM captures mono 16 kHz PCM in 100 ms blocks. A worker feeds them directly to TinyASR. If processing falls about a minute behind, capture stops and reports an error. Models are released after recognition. The file picker and `--file` stream decoded audio into TinyASR in blocks. The CLI microphone and `--wav` modes buffer the recording for full-context decoding.

Linux uses Python, GTK/AT-SPI through PyGObject and `pw-record`. Its frontend passes recorded audio to a separate Rust `deskdict-engine` process. Both platforms read `models/en-fa.tzf` and `models/silero_vad.onnx` relative to the executable and configure up to four TinyASR threads.

## Build from source

Rust must support edition 2024. The repository vendors TinyASR and includes compressed models. `build.py` runs Cargo with `--locked --offline`, so the toolchain and required Rust dependencies must already be present. The build expands the models into the output folder’s `models` directory.

**Linux:** Install Python 3, a Rust toolchain, a C linker and the runtime dependencies noted above. Run:

```sh
python3 build.py
chmod +x dist/DeskDict/DeskDict dist/DeskDict/dictate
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

The portable folder contains the following runtime files, plus both guides, the panel screenshot and the license.

```text
DeskDict-Rust/
├── DeskDict.exe
└── models/
    ├── en-fa.tzf
    └── silero_vad.onnx
```

To share a Windows release, archive the complete output folder. The Git repository excludes `dist/`, so pushing source code alone does not publish binaries.

## Source and licenses

DeskDict and the vendored TinyASR code are GPL-3.0-or-later; see [LICENSE](LICENSE). TinyASR and the bundled model assets originate from upstream commit `e034289132667fa8e87dd8d474a4dc59d447b2dc`. See [the TinyASR README](https://github.com/dkaraush/tinyasr/blob/e034289132667fa8e87dd8d474a4dc59d447b2dc/README.md) for model, dataset and Silero VAD attribution. Distributors should review and satisfy the applicable source distribution and license requirements.
