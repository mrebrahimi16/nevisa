import argparse
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import wave

WINDOWS = sys.platform == "win32"
BASE = Path(sys.executable if getattr(sys, "frozen", False) else __file__).resolve().parent
ENGINE = BASE / ("deskdict-engine.exe" if WINDOWS else "deskdict-engine")


def input_stream(callback):
    import sounddevice as sd
    if sd.default.device[0] == -1:
        # PortAudio caches devices, so refresh after a microphone is connected.
        sd._terminate()
        sd._initialize()
    if sd.default.device[0] == -1:
        raise RuntimeError("No default microphone. Select one in Windows sound settings and try again.")
    return sd.RawInputStream(samplerate=16000, channels=1, dtype="int16", callback=callback)


class Microphone:
    def __init__(self):
        self.audio = tempfile.TemporaryFile()
        self.error = ""
        try:
            if WINDOWS:
                self.stream = input_stream(self.receive)
                self.stream.start()
            else:
                self.process = subprocess.Popen(
                    ["pw-record", "--raw", "--rate", "16000", "--channels", "1",
                     "--format", "s16", "-"], stdout=self.audio, stderr=subprocess.PIPE)
        except BaseException:
            self.audio.close()
            raise

    def receive(self, data, frames, timing, status):
        if status:
            self.error = str(status)
        try:
            self.audio.write(data)
        except OSError as exc:
            self.error = str(exc)

    def stop(self):
        try:
            if WINDOWS:
                try:
                    self.stream.stop()
                finally:
                    self.stream.close()
            else:
                stopping = self.process.poll() is None
                if stopping:
                    self.process.send_signal(signal.SIGINT)
                try:
                    _, errors = self.process.communicate(timeout=4)
                except subprocess.TimeoutExpired:
                    self.process.kill()
                    self.process.communicate()
                    raise RuntimeError("Microphone did not stop")
                normal_interrupt = stopping and self.process.returncode == 1 and not errors and self.audio.tell() > 0
                if self.process.returncode not in (0, -signal.SIGINT) and not normal_interrupt:
                    raise RuntimeError(errors.decode(errors="replace").strip() or "Microphone failed")
            if self.error:
                raise RuntimeError(self.error)
            if self.audio.tell() == 0:
                raise RuntimeError("No samples from microphone. Check the default input device.")
            self.audio.seek(0)
            return self.audio
        except BaseException:
            self.audio.close()
            raise


def recognize(audio, language):
    with audio:
        result = subprocess.run([str(ENGINE), language], stdin=audio, capture_output=True,
                                creationflags=subprocess.CREATE_NO_WINDOW if WINDOWS else 0)
    if result.returncode:
        raise RuntimeError(result.stderr.decode(errors="replace").strip() or "Recognition failed")
    return result.stdout.decode("utf8").strip()


def cli():
    parser = argparse.ArgumentParser(description="Offline English and Persian dictation")
    parser.add_argument("--lang", choices=("en", "fa"), default="en")
    parser.add_argument("--wav", help="transcribe a mono 16 kHz 16-bit PCM WAV")
    args = parser.parse_args()
    if args.wav:
        with wave.open(args.wav, "rb") as wav:
            if (wav.getnchannels(), wav.getframerate(), wav.getsampwidth()) != (1, 16000, 2):
                parser.error("expected mono, 16000 Hz, 16-bit PCM WAV")
            with tempfile.TemporaryFile() as audio:
                audio.write(wav.readframes(wav.getnframes()))
                audio.seek(0)
                print(recognize(audio, args.lang))
    else:
        mic = Microphone()
        try:
            print("Recording. Press Enter to finish.", file=sys.stderr, flush=True)
            sys.stdin.readline()
        finally:
            audio = mic.stop()
        print(recognize(audio, args.lang))


if __name__ == "__main__":
    try:
        cli()
    except (OSError, RuntimeError, wave.Error) as exc:
        sys.exit(str(exc))
