"""Prepare a self-contained DeskDict folder (Ubuntu desktop or Windows)."""
import gzip
from pathlib import Path
import shutil
import subprocess
import sys

root = Path(__file__).resolve().parent
out = root / "dist" / "DeskDict"
out.mkdir(parents=True, exist_ok=True)
windows = sys.platform == "win32"
suffix = ".exe" if windows else ""
engine = "deskdict-engine" + suffix
subprocess.run(["cargo", "build", "--release", "--locked", "--offline"], cwd=root, check=True)
shutil.copy2(root / "target" / "release" / engine, out / engine)
(out / "models").mkdir(exist_ok=True)
for name in ("en-fa.tzf", "silero_vad.onnx"):
    with gzip.open(root / "models" / (name + ".gz"), "rb") as src, (out / "models" / name).open("wb") as dst:
        shutil.copyfileobj(src, dst)
for name in ("README.md", "README.fa.md", "LICENSE"):
    shutil.copy2(root / name, out / name)
if windows:
    for name, source, mode in [("DeskDict", "windows_widget.py", "--windowed"),
                               ("dictate", "core.py", "--console")]:
        subprocess.run([sys.executable, "-m", "PyInstaller", "--noconfirm", "--onefile",
                        mode, "--icon", str(root / "assets" / "deskdict.ico"),
                        "--collect-all", "sounddevice", "--collect-all", "_sounddevice_data",
                        "--distpath", str(out), "--name", name, source], cwd=root, check=True)
else:
    for name in ("core.py", "linux_widget.py", "DeskDict", "dictate"):
        shutil.copy2(root / name, out / name)
print(out)
