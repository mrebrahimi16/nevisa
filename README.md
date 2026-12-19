# Nevisa

[فارسی](README.fa.md)

**Dictate in English or Persian without an internet connection.** Nevisa types into the focused text field on Windows, Linux and macOS. [TinyASR](https://github.com/dkaraush/tinyasr) recognizes speech and Silero VAD detects when you speak. Audio stays on your computer.

The repository includes the Rust recognition library and both compressed models. If you have the source code, follow [Build from source](#build-from-source). If you already have the portable folder, follow the instructions for your platform.

## Platform support

| Platform | Desktop integration | Verification |
| --- | --- | --- |
| Windows x64 | Win32, WinMM, Ctrl+Alt+D, floating dot and audio file picker | Built and tested on Windows |
| Ubuntu GNOME | GTK 3, AT-SPI, PulseAudio or PipeWire with PulseAudio support | New native port awaiting Linux testing |
| macOS | AppKit, Audio Queue and Accessibility | Experimental. **I have not tested the macOS app.** |

All three share the Rust CLI, model loader and live recognition worker. The desktop apps offer Auto, English and Persian, configurable silence duration and Copy. Python is only used for build and development tools. No Python runtime is needed to dictate.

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

Extract the Linux archive and run `./Nevisa` inside the extracted folder. Alternatively install the Debian package with `sudo apt install ./nevisa_0.1.0_amd64.deb` and run `nevisa`. Use a working PulseAudio service or PipeWire with pipewire-pulse. The GTK panel defaults to X11 and requires XWayland on Wayland sessions.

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

Use Rust with edition 2024 support and Python 3 for packaging. Models and TinyASR are included. Cargo runs offline with the lockfile. On Windows install a matching linker and resource compiler (MinGW GCC and windres or MSVC and rc.exe). On macOS use Xcode Command Line Tools. On Ubuntu install `build-essential pkg-config libgtk-3-dev libatspi2.0-dev libpulse-dev`.

```sh
python3 build.py
cargo test --release --locked --offline
```

On Windows use `python` instead of `python3`. Distribute the complete `dist/Nevisa` folder, including its models. The macOS bundle stores the models in Contents/Resources. For an optional installer run `python3 package_installer.py` with dpkg-deb on Linux or Inno Setup on Windows.

Once the workflow is on the default GitHub branch, choose **Actions → Build desktop ports → Run workflow** and download the Linux or macOS artifact. The workflow builds on hosted runners and runs automated tests. Microphone, desktop permissions and text insertion still need testing on each OS.

## Source and licenses

Nevisa and the vendored TinyASR code are GPL-3.0-or-later; see [LICENSE](LICENSE). TinyASR and the bundled model assets originate from upstream commit `e034289132667fa8e87dd8d474a4dc59d447b2dc`. See [the TinyASR README](https://github.com/dkaraush/tinyasr/blob/e034289132667fa8e87dd8d474a4dc59d447b2dc/README.md) for model, dataset and Silero VAD attribution. Distributors should review and satisfy the applicable source distribution and license requirements.
