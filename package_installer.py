"""Build the application, then package both entry points in one native installer."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parent
DIST = ROOT / "dist"


def write(path, content, mode=0o644):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")
    path.chmod(mode)


def build_deb():
    arch = subprocess.check_output(["dpkg", "--print-architecture"], text=True).strip()
    package = DIST / f"deskdict_0.1.0_{arch}.deb"
    with tempfile.TemporaryDirectory() as stage:
        root = Path(stage)
        app = root / "usr/lib/deskdict"
        app.mkdir(parents=True)
        for name in ("core.py", "linux_widget.py", "deskdict-engine"):
            shutil.copyfile(DIST / "DeskDict" / name, app / name)
        (app / "deskdict-engine").chmod(0o755)
        shutil.copytree(DIST / "DeskDict/models", app / "models")
        for command, script in [("deskdict", "linux_widget.py"), ("deskdict-cli", "core.py")]:
            write(root / "usr/bin" / command,
                  f'#!/bin/sh\nexec /usr/bin/python3 /usr/lib/deskdict/{script} "$@"\n', 0o755)
        desktop = root / "usr/share/applications/deskdict.desktop"
        write(desktop, (ROOT / "packaging/deskdict.desktop").read_text())
        docs = root / "usr/share/doc/deskdict"
        write(docs / "copyright", (ROOT / "LICENSE").read_text())
        for name in ("README.md", "README.fa.md"):
            write(docs / name, (ROOT / name).read_text(encoding="utf-8"))
        (docs / "assets").mkdir()
        shutil.copyfile(ROOT / "assets/windows-panel.png", docs / "assets/windows-panel.png")
        write(root / "DEBIAN/control", f"""Package: deskdict
Version: 0.1.0
Architecture: {arch}
Maintainer: DeskDict contributors
Section: sound
Priority: optional
Depends: libc6 (>= 2.34), libgcc-s1, python3, python3-gi, gir1.2-gtk-3.0, gir1.2-atspi-2.0, pipewire-bin, xwayland
Description: Offline English and Persian dictation
 Floating GNOME dictation widget and microphone CLI with bundled TinyASR models.
""")
        for directory in (root, *root.rglob("*")):
            if directory.is_dir():
                directory.chmod(0o755)
        subprocess.run(["dpkg-deb", "--root-owner-group", "--build", root, package], check=True)
    return package


def build_windows():
    compiler = shutil.which("ISCC")
    for env in ("ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"):
        if compiler or env not in os.environ:
            continue
        folder = Path(os.environ[env])
        if env == "LOCALAPPDATA":
            folder = folder / "Programs"
        candidate = folder / "Inno Setup 6/ISCC.exe"
        if candidate.is_file():
            compiler = str(candidate)
    if not compiler:
        sys.exit("Install Inno Setup 6.3 or later and add ISCC.exe to PATH.")
    subprocess.run([compiler, ROOT / "packaging/windows.iss"], check=True)
    return DIST / "DeskDict-Setup-x64.exe"


if __name__ == "__main__":
    subprocess.run([sys.executable, ROOT / "build.py"], check=True)
    print(build_windows() if os.name == "nt" else build_deb())
