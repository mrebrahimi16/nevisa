# Nevisa (نویسا)

[English](README.md) | [فارسی](README.fa.md)

[![Download latest release](https://img.shields.io/badge/Download-latest%20release-00756c)](https://github.com/mrebrahimi16/nevisa/releases/latest)
[![Desktop CI](https://github.com/mrebrahimi16/nevisa/actions/workflows/desktop.yml/badge.svg?event=push)](https://github.com/mrebrahimi16/nevisa/actions/workflows/desktop.yml)
![Platforms](https://img.shields.io/badge/Platforms-Windows%20%7C%20Linux%20%7C%20macOS-2563eb)
![Language](https://img.shields.io/badge/Language-Rust-b7410e)
![Offline](https://img.shields.io/badge/Offline-100%25-00756c)
[![License](https://img.shields.io/badge/License-GPL--3.0--or--later-6454ab)](LICENSE)

**Your voice. Your words. Your device.**

**Dictate in English or Persian without an internet connection.** Nevisa types into the focused text field on Windows, Linux and macOS. [TinyASR](https://github.com/dkaraush/tinyasr) recognizes speech and [Silero VAD](https://github.com/snakers4/silero-vad) detects when you speak. Audio stays on your computer.

The repository includes the Rust recognition library and both compressed models. If you have the source code, follow [Build from source](#build-from-source). If you already have the portable folder, follow the instructions for your platform.

## Platform support

| Platform | Desktop integration | Verification |
| --- | --- | --- |
| Windows x64 | Win32, WinMM, Ctrl+Alt+D, floating dot and audio file picker | Built and tested on Windows |
| Ubuntu GNOME | GTK 3, AT-SPI, PulseAudio or PipeWire with PulseAudio support | New native port awaiting Linux testing |
| macOS | AppKit, Audio Queue and Accessibility | Experimental. **I have not tested the macOS app.** |

All three share the Rust CLI, model loader and live recognition worker. The desktop apps offer Auto, English and Persian, configurable silence duration and Copy. Building, packaging and running Nevisa require no Python.

## Windows

Double-click `Nevisa.exe` to open the panel. Keep the `models` folder next to it. The portable Windows x64 build runs without a Python or Rust installation. A terminal window may briefly appear when launching from Explorer.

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
| Dot mode | Hover to expand the dot. Click the microphone to start or the red square to stop. The bars show the microphone level during recording. A blue spinner appears while the last phrase is processed. Drag to move, or click the window icon or right-click to restore the panel. |
| Copy | Copies the full transcript. Use it if automatic insertion stops or an editor rejects input. |

Nevisa checks the foreground window and focused control before sending each phrase as Unicode input. If the destination differs or sending fails, automatic insertion stops for that session. Some editors share a single native control across fields and elevated apps can reject input. If Windows reports no microphone, select a default input in **Sound settings** and press **Start recording** again.

### Save an audio recording as text

1. Choose **Auto**, **English** or **Persian** under **Language**. **Pause** applies only to microphone dictation.
2. Click **Transcribe file…** and select one recording. The panel shows how much audio has been processed. Use **Cancel** to stop.
3. When **Save transcript** opens, choose where to save the UTF-8 `.txt` file. For example, `meeting.wav` suggests `meeting.txt`. Windows asks before replacing an existing file. If you dismiss the save dialog, **Copy** still holds the transcript.

File transcription does not type into the active window. The picker offers WAV, MP3, M4A, AAC, FLAC and WMA. Playback codecs available through Windows Media Foundation determine which recordings can be decoded. If there is no speech, no file is written.

## Ubuntu GNOME

Extract the Linux archive and run `./Nevisa` inside the extracted folder. Alternatively install the Debian package with `sudo apt install ./nevisa_0.1.2_amd64.deb` and run `nevisa`. Use a working PulseAudio service or PipeWire with pipewire-pulse. The GTK panel defaults to X11 and requires XWayland on Wayland sessions.

For a global shortcut, bind `/usr/bin/nevisa --toggle` in GNOME Settings, or use the absolute path to the portable binary followed by `--toggle`. Focus the destination after launching Nevisa. AT-SPI must expose an editable field with no selection. If insertion fails, use Copy. Test short and long dictation, both languages, focus changes and microphone disconnects before relying on this port.

## macOS

Open `Nevisa.app`. Allow microphone access. For automatic insertion, enable Nevisa under System Settings → Privacy & Security → Accessibility. Some editors do not support insertion. Copy is available as a fallback. The build uses a local ad hoc signature and has no Apple notarization. Gatekeeper may block downloaded builds. For public distribution use Developer ID signing and notarization.

## Command-line interface

Run the binary from its folder. On Windows use `.\\Nevisa.exe`, on Linux `./Nevisa`, and on macOS `./Nevisa.app/Contents/MacOS/Nevisa`.

```sh
./Nevisa --cli --lang en
./Nevisa --cli --lang fa --wav speech.wav
./Nevisa --cli --file speech.wav --lang auto --output transcript.txt
```

Microphone mode stops on Enter. Microphone and `--wav` use English by default. Supply mono 16 kHz 16-bit PCM WAV on every platform. Windows `--file` also supports audio formats provided by Windows codecs. Output goes to stdout or a new UTF-8 text file. Existing files are protected.

## Architecture

`src/main.rs`, `src/live.rs`, `src/files.rs` and `src/lib.rs` implement the shared CLI, streaming, file handling and model loading. TinyASR uses up to four CPU threads. The Windows adapter is in `src/windows`. The Rust controller in `src/desktop` connects to thin C (GTK) and Objective-C (AppKit) adapters. Live recognition runs off the UI thread. The Linux and macOS interfaces use the standard panel. Dot mode, the theme selector and the graphical file picker are Windows features.

## Build from source

Use Rust with edition 2024 support. On Windows use Git Bash with MinGW and windres or an MSVC environment with rc.exe. On Ubuntu install `build-essential pkg-config libgtk-3-dev libatspi2.0-dev libpulse-dev`. On macOS use Xcode Command Line Tools.

From the repository root, run `cargo build --release` to compile. The complete sequence below also tests the build and unpacks both bundled models beside the executable. Close any running copy in the output folder first.

```bash
set -e
cargo build --release --locked --offline
cargo test --release --locked --offline
out=dist/Nevisa
mkdir -p "$out/assets" "$out/models"
cp README.md README.fa.md LICENSE "$out/"
cp assets/windows-panel.png "$out/assets/"
for model in en-fa.tzf silero_vad.onnx; do
  gzip -dc "models/$model.gz" > "$out/models/$model.tmp"
  mv "$out/models/$model.tmp" "$out/models/$model"
done
if [ -f target/release/Nevisa.exe ]; then
  cp target/release/Nevisa.exe "$out/"
else
  cp target/release/Nevisa "$out/"
fi
```

Distribute the full `dist/Nevisa` folder. For an optional Windows installer, run `ISCC.exe packaging/windows.iss` with Inno Setup 6.3+ on PATH. See [resource measurements](tools/README.md) for the optional Rust benchmark.

### Optional Debian package

```sh
set -e
pkg=$(mktemp -d)
chmod 755 "$pkg"
mkdir -p "$pkg/DEBIAN" "$pkg/usr/lib/nevisa" "$pkg/usr/bin" "$pkg/usr/share/doc/nevisa"
cp -R dist/Nevisa/Nevisa dist/Nevisa/models "$pkg/usr/lib/nevisa/"
ln -s ../lib/nevisa/Nevisa "$pkg/usr/bin/nevisa"
install -Dm644 packaging/nevisa.desktop "$pkg/usr/share/applications/nevisa.desktop"
cp -R README.md README.fa.md dist/Nevisa/assets "$pkg/usr/share/doc/nevisa/"
cp LICENSE "$pkg/usr/share/doc/nevisa/copyright"
arch=$(dpkg --print-architecture)
sed "s/@ARCH@/$arch/" packaging/debian.control > "$pkg/DEBIAN/control"
dpkg-deb --root-owner-group --build "$pkg" "dist/nevisa_0.1.0_$arch.deb"
rm -r -- "$pkg"
```

### macOS app with an ad hoc signature

```sh
set -e
app=dist/Nevisa/Nevisa.app
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp packaging/Info.plist "$app/Contents/"
mv dist/Nevisa/Nevisa "$app/Contents/MacOS/"
mkdir -p "$app/Contents/Resources/models"
mv dist/Nevisa/models/* "$app/Contents/Resources/models/"
rmdir dist/Nevisa/models
codesign --force --sign - "$app"
codesign --verify --strict "$app"
```

Push a version tag such as `v0.1.2` to build Windows, Linux and macOS. After all three jobs pass, GitHub publishes four packages, generated release notes and `SHA256SUMS.txt` on the [Releases page](https://github.com/mrebrahimi16/nevisa/releases). Tags such as `v0.2.0-beta.1` and `v0.2.0-rc.1` create prereleases. Other tags build artifacts only. Branch pushes alone skip the workflow.

## Source and licenses

Nevisa and the vendored TinyASR code are GPL-3.0-or-later; see [LICENSE](LICENSE). TinyASR and the bundled model assets originate from upstream commit `e034289132667fa8e87dd8d474a4dc59d447b2dc`. See [the TinyASR README](https://github.com/dkaraush/tinyasr/blob/e034289132667fa8e87dd8d474a4dc59d447b2dc/README.md) for model, dataset and [Silero VAD](https://github.com/snakers4/silero-vad) attribution. Distributors should review and satisfy the applicable source distribution and license requirements.
