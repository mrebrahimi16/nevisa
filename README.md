# DeskDict

[?????](README.fa.md)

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

Keep `DeskDict.exe`, `dictate.exe`, `deskdict-engine.exe`, and the `models` directory together. Double-click `DeskDict.exe`. Recipients of the portable build do not need to install Python or Rust. Alternatively, use the Windows installer and open DeskDict from Start.

Choose the default microphone in Windows sound settings and allow microphone access for desktop apps. Choose a language and pause, focus the destination field, then press Record or Ctrl+Alt+D. Keep the field focused. Click **Dot** for a compact button: drag to move it, left-click to record or stop, and right-click to reopen the panel. **Copy** retains the session transcript when insertion is unavailable.

Windows uses Unicode input events. Elevated applications may reject input from a non-elevated DeskDict; some editors and controls handle input differently. The panel does not reserve desktop space. The packaged Python application may extract temporary files to the system drive when it starts.

## Ubuntu GNOME

Install a built package with `sudo apt install ./deskdict_0.1.0_amd64.deb`, or run `./DeskDict` from the portable output directory. The Linux frontend requires GNOME, GTK 3, AT-SPI, PipeWire tools, XWayland and system Python. The package declares these runtime dependencies.

Select English or Persian, focus the destination field, record, and press Stop. If insertion fails, use **Copy**. In GNOME keyboard settings create a custom shortcut with the absolute path to the launcher followed by `--toggle` (for the installed package: `/usr/bin/deskdict --toggle`).

The widget runs through XWayland and uses AT-SPI to insert into the focused accessible field, including supported native Wayland apps. Password fields, selections, terminals, custom editors and some sandboxed applications may require copying instead. Other desktop environments can use the CLI.

## Command-line interface

From the portable folder run `dictate.exe` on Windows or `./dictate` on Linux:

```text
dictate --lang en
dictate --lang fa --wav speech.wav
```

Without `--wav`, speak after the prompt and press Enter to finish. Results are printed to standard output. WAV input must be mono, 16 kHz, signed 16-bit PCM. The CLI accepts English or Persian and defaults to English. The installed Linux command is `deskdict-cli`.

## Architecture

Python handles the interface, microphone and text insertion. Windows uses Tk, PortAudio through `sounddevice`, and Windows APIs. Linux uses GTK/AT-SPI through PyGObject and `pw-record`. The frontend starts the Rust `deskdict-engine` as a separate process. The engine loads `models/en-fa.tzf` and `models/silero_vad.onnx` relative to its executable, runs TinyASR, and uses at most four worker threads. Windows sends framed 16 kHz PCM for streaming recognition; the Linux widget and CLI send recorded PCM for one-shot transcription. Models load when the engine starts.

## Build from source

Rust must support edition 2024. The repository vendors TinyASR and includes compressed models. `build.py` runs Cargo with `--locked --offline`, so the toolchain and required Rust dependencies must already be present. The build expands the models into `dist/DeskDict/models`.

**Linux:** Install Python 3, a Rust toolchain, a C linker and the runtime dependencies noted above. Run:

```sh
python3 build.py
./dist/DeskDict/DeskDict
```

For a Debian package, also install `dpkg-deb` and run `python3 package_installer.py`. The portable Linux folder still requires system Python and desktop libraries. Build for the target CPU architecture and a compatible glibc.

**Windows:** Install Python 3 with Tcl/Tk, Rust and a compatible C linker. Install `pyinstaller` and `sounddevice` into the Python environment, then run:

```powershell
.\.venv\Scripts\python build.py
.\dist\DeskDict\DeskDict.exe
```

The Rust target and linker must match, such as MSVC Rust with MSVC build tools or GNU Rust with a compatible MinGW linker. For an installer, install Inno Setup 6.3 or later and run `.\.venv\Scripts\python package_installer.py`. These dependency installations are separate from the offline build itself. PyInstaller may use `TEMP` and `TMP`; choose a drive with enough free space before building.

## Source and licenses

DeskDict and the vendored TinyASR code are GPL-3.0-or-later; see [LICENSE](LICENSE). TinyASR and the bundled model assets originate from upstream commit `e034289132667fa8e87dd8d474a4dc59d447b2dc`. See [the vendored TinyASR README](vendor/tinyasr/README.md) for model, dataset and Silero VAD attribution. Distributors should review and satisfy the applicable source distribution and license requirements.
