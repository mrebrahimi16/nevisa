# DeskDict

A small floating English / فارسی dictation widget for Ubuntu GNOME and Windows. Audio capture, Silero voice detection and TinyASR recognition run on the computer. Windows inserts finalized phrases while recording; Ubuntu inserts the finished text after **Stop**.

## Install both the widget and CLI

**Ubuntu x86-64.** In the directory containing the installer, run:

```sh
sudo apt install ./deskdict_0.1.0_amd64.deb
```

Open **DeskDict** from the applications menu, or run `deskdict`. To test the microphone in a terminal, run `deskdict-cli --lang fa` or `deskdict-cli --lang en`. Press Enter to finish. For the GNOME shortcut use `/usr/bin/deskdict --toggle`. To uninstall, run `sudo apt remove deskdict`.

**Windows x64.** Once built on Windows, run `DeskDict-Setup-x64.exe`. It installs both programs for the current user. Open **DeskDict** from Start for the widget, or **DeskDict CLI** for a command prompt already in the app directory. In that prompt run `dictate.exe --lang fa`. Uninstall via Settings → Apps → Installed apps.

## Run the portable folder on Ubuntu GNOME

1. Open the built `dist/DeskDict` directory, or extract the Linux release archive. Keep the directory together. Run `./DeskDict` from inside it.
2. Click the language button to switch between English and فارسی. Click in the destination text field **after opening the widget** so DeskDict sees its focus event.
3. Click **Record**, speak, then click **Stop**. Keep the same field focused through recognition. **Inserted** confirms that the field accepted the accessibility call. **Use Copy** means the transcript is available on the widget. Click **Copy**, return to the destination and paste normally. The copy button retains the last nonempty transcript until you quit. Hover over the status for the transcript or an error detail.
4. For a global shortcut, open GNOME Settings → Keyboard → View and Customize Shortcuts → Custom Shortcuts. Add a shortcut named DeskDict. Set its command to the **absolute path** to the built launcher followed by `--toggle`, for example `/home/me/apps/DeskDict/DeskDict --toggle`. Quote the path if it contains spaces. Assign a free combination such as Ctrl+Alt+D. Launch the widget once before using the shortcut in an editor.

The Linux bundle uses the Ubuntu system Python and desktop libraries. On a minimal GNOME installation, install the runtime packages once:

```sh
sudo apt install python3-gi gir1.2-gtk-3.0 gir1.2-atspi-2.0 pipewire-bin xwayland
```

### Wayland compatibility

DeskDict detects GNOME through XDG_CURRENT_DESKTOP. The floating GTK 3 window uses XWayland so Mutter can keep it above ordinary windows and honor its non-focusable window hint. The destination can be a **native Wayland application**. DeskDict listens for GNOME AT-SPI focus events, remembers the field at recording start and calls EditableText.InsertText on that field if it is still focused. The widget uses the current caret position. The global shortcut command signals the running widget through the user session bus.

Automatic insertion requires the target to expose an editable text accessibility interface and allow edits. Password fields, fields with selected text, terminals, custom editors, and some browser or sandboxed fields may require **Copy**. If focus tracking is unavailable, check that desktop accessibility is enabled and click back into the field. Window placement and stacking depend on Mutter, particularly for fullscreen windows and separate workspaces. Other Linux desktops can use the microphone CLI.

## Microphone CLI

From inside the built folder:

```sh
./dictate --lang fa
./dictate --lang en --wav speech.wav
```

Speak after the recording prompt and press Enter to finish. The CLI prints the transcript to stdout. Silence can produce an empty line. WAV input must be mono, 16 kHz, signed 16-bit PCM. On Windows use `dictate.exe` with the same options. Select the default microphone in system sound settings. Windows must allow microphone access for desktop applications.

## Build once

The source project includes the TinyASR Rust source and exactly two compressed model assets. No model download is needed. The build unpacks both into the output folder. After building, launch the widget or CLI directly each time. Only builders need Rust.

**Linux** — install a Rust toolchain supporting edition 2024 and a C linker (Ubuntu package `build-essential`). From this project directory:

```sh
python3 build.py
./dist/DeskDict/DeskDict
```

To produce the Ubuntu installer, run `python3 package_installer.py` on the target Ubuntu architecture with `dpkg-deb` installed. The output is under `dist/`.

Distribute the entire `dist/DeskDict` folder to compatible Linux desktops of the same CPU architecture and compatible glibc version. It includes the compiled recognizer, launchers, frontend, models and license.

**Windows x64** — build on Windows with x64 Python 3 (including Tcl/Tk), stable x64 Rust MSVC, and Visual Studio C++ Build Tools with a Windows SDK. From the project directory in PowerShell:

```powershell
py -m venv .venv
.\.venv\Scripts\python -m pip install pyinstaller sounddevice
.\.venv\Scripts\python build.py
.\dist\DeskDict\DeskDict.exe
```

To produce one Windows installer, install **Inno Setup 6.3 or later** on the Windows build machine. Run `.\.venv\Scripts\python package_installer.py` in place of the build command above. It builds both programs and writes `dist\DeskDict-Setup-x64.exe`.

For portable distribution, copy the entire output folder, including `deskdict-engine.exe` and `models`, to the Windows user. PyInstaller packages the Python frontends and PortAudio. End users launch DeskDict.exe or dictate.exe directly.

The Windows widget opens near the right edge of the primary desktop and requests topmost, non-activating behavior. It is a floating panel and does not reserve desktop space. Click **Dot** to switch to a small circle: drag it to move it, left-click it to start or stop recording, and right-click to reopen the panel. The dot retains its position while the app is open. Teal means idle, red means recording and amber means processing. Ctrl+Alt+D starts or stops recording in either view. If that shortcut is taken, use the button. Use **Windows sound settings** to select a default input device. If no default microphone is found, the app refreshes the device list when you try to record again. In Auto mode, the recognizer selects Persian or English from the speech itself and can change languages during recording. Auto recognition needs more processing and can mistake short or ambiguous speech. Click the language button to choose English or فارسی manually. Choose the pause length before recording (0.2, 0.3, 0.5, 1, 2 or 3 seconds; default 1). Short pauses can split phrases and affect accuracy. While recording, finalized phrases are sent as they are recognized; Stop sends any remaining speech. Recognition adds processing time, and a long recording can take time to finish if the computer falls behind; the status shows the audio still being processed. Keep the destination focused throughout. If focus changes or insertion fails, remaining text is kept for **Copy**, which contains the full session transcript. The widget checks the foreground window and focused control before sending UTF-16 keyboard input. Elevated applications may reject input from a normal-privilege widget. Some editors handle Unicode input differently, and multiple logical fields can share a native window handle. **Sent** means Windows accepted the input events.

## Sources and license

The application is GPL-3.0-or-later. Vendored TinyASR source and model archives come from commit `e034289132667fa8e87dd8d474a4dc59d447b2dc`. The build uses only `en-fa.tzf.gz` and `silero_vad.onnx.gz`. See LICENSE and the upstream README in vendor/tinyasr for model and dataset attribution. Distribute the corresponding source with binary releases under the applicable licenses. [TinyASR upstream](https://github.com/dkaraush/tinyasr/tree/e034289132667fa8e87dd8d474a4dc59d447b2dc)

## Verification on Ubuntu 26.04.1 x86-64

Built the release engine offline and exercised the packaged widget on GNOME Shell 50.1, Wayland. The CLI completed a two-second default PipeWire microphone capture and decode with no recognized speech. Separate synthetic WAVs produced English and Persian text, with transcription errors. For the desktop tests, a fixture supplied the same audio in place of the microphone. The real widget decoded it and inserted the results in a separate, native Wayland GTK entry. English used two invocations of the shortcut command. Persian used the language and recording buttons via accessibility actions. A physical keyboard binding, real spoken accuracy, and insertion in other applications were not verified.

A Windows GNU-target build was attempted on Linux and stopped because the target standard library was missing. No MinGW linker or Windows packaging environment was available. A Windows executable still needs a native build and testing on Windows.
