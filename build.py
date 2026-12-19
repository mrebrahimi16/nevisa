"""Prepare a self-contained Nevisa folder (Windows, Linux or macOS)."""
import gzip
from pathlib import Path
import shutil
import subprocess
import sys

root = Path(__file__).resolve().parent
mac = sys.platform == "darwin"
out = root / "dist/Nevisa"
bundle = out / "Nevisa.app/Contents"
bin_dir = bundle / "MacOS" if mac else out
bin_dir.mkdir(parents=True, exist_ok=True)
subprocess.run(["cargo", "build", "--release", "--locked", "--offline",
                "--config", 'profile.release.strip="symbols"'], cwd=root, check=True)
filename = "Nevisa.exe" if sys.platform == "win32" else "Nevisa"
shutil.copy2(root / "target/release" / filename, bin_dir / filename)
models = (bundle / "Resources" if mac else out) / "models"
models.mkdir(parents=True, exist_ok=True)
for name in ("en-fa.tzf", "silero_vad.onnx"):
    with gzip.open(root / "models" / (name + ".gz"), "rb") as src, (models / name).open("wb") as dst:
        shutil.copyfileobj(src, dst)
for name in ("README.md", "README.fa.md", "LICENSE"):
    shutil.copy2(root / name, out / name)
(out / "assets").mkdir(exist_ok=True)
shutil.copy2(root / "assets/windows-panel.png", out / "assets")
if mac:
    import plistlib
    with (bundle / "Info.plist").open("wb") as file:
        plistlib.dump(dict(CFBundleExecutable="Nevisa", CFBundleName="Nevisa",
            CFBundleIdentifier="io.github.nevisa.dictation", CFBundlePackageType="APPL",
            CFBundleVersion="1", CFBundleShortVersionString="0.1.0", LSUIElement=True,
            NSMicrophoneUsageDescription="Nevisa uses the microphone for offline dictation."), file)
    subprocess.run(["codesign", "--force", "--sign", "-", bundle.parent], check=True)
print(out)
