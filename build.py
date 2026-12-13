"""Prepare a self-contained DeskDict folder (Ubuntu desktop or Windows)."""
import gzip
from pathlib import Path
import shutil
import subprocess
import sys

root = Path(__file__).resolve().parent
windows = sys.platform == "win32"
out = root / "dist" / ("DeskDict-Rust" if windows else "DeskDict")
out.mkdir(parents=True, exist_ok=True)
binary = "DeskDict" if windows else "deskdict-engine"
command = ["cargo", "build", "--release", "--locked", "--offline", "--bin", binary]
if windows:
    command.extend(["--features", "windows-app", "--config", 'profile.release.strip="symbols"'])
subprocess.run(command, cwd=root, check=True)
filename = binary + (".exe" if windows else "")
shutil.copy2(root / "target" / "release" / filename, out / filename)
(out / "models").mkdir(exist_ok=True)
for name in ("en-fa.tzf", "silero_vad.onnx"):
    with gzip.open(root / "models" / (name + ".gz"), "rb") as src, (out / "models" / name).open("wb") as dst:
        shutil.copyfileobj(src, dst)
for name in ("README.md", "README.fa.md", "LICENSE"):
    shutil.copy2(root / name, out / name)
(out / "assets").mkdir(exist_ok=True)
shutil.copy2(root / "assets/windows-panel.png", out / "assets")
if not windows:
    for name in ("core.py", "linux_widget.py", "DeskDict", "dictate"):
        shutil.copy2(root / name, out / name)
print(out)
