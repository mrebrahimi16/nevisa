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
    package = DIST / f"nevisa_0.1.0_{arch}.deb"
    with tempfile.TemporaryDirectory() as stage:
        root = Path(stage)
        app = root / "usr/lib/nevisa"
        app.mkdir(parents=True)
        shutil.copy2(DIST / "Nevisa/Nevisa", app / "Nevisa")
        shutil.copytree(DIST / "Nevisa/models", app / "models")
        (root / "usr/bin").mkdir(parents=True)
        (root / "usr/bin/nevisa").symlink_to("../lib/nevisa/Nevisa")
        desktop = root / "usr/share/applications/nevisa.desktop"
        write(desktop, (ROOT / "packaging/nevisa.desktop").read_text())
        docs = root / "usr/share/doc/nevisa"
        write(docs / "copyright", (ROOT / "LICENSE").read_text())
        for name in ("README.md", "README.fa.md"):
            write(docs / name, (ROOT / name).read_text(encoding="utf-8"))
        (docs / "assets").mkdir()
        shutil.copyfile(ROOT / "assets/windows-panel.png", docs / "assets/windows-panel.png")
        write(root / "DEBIAN/control", f"""Package: nevisa
Version: 0.1.0
Architecture: {arch}
Maintainer: Nevisa contributors <noreply@users.noreply.github.com>
Section: sound
Priority: optional
Depends: libc6 (>= 2.34), libgcc-s1, libgtk-3-0, libatspi2.0-0, libpulse0, xwayland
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
    return DIST / "Nevisa-Setup-x64.exe"


if __name__ == "__main__":
    subprocess.run([sys.executable, ROOT / "build.py"], check=True)
    if sys.platform == "darwin":
        print(DIST / "Nevisa/Nevisa.app")
        sys.exit(0)
    print(build_windows() if os.name == "nt" else build_deb())
