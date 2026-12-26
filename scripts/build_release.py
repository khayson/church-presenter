"""Makes the two versions to hand out, in the release folder:
  "Church Presenter installer": the setup program, and an NVIDIA folder with files that are too big to go inside it.
    The setup program also works alone; then Listen uses the processor.
  "Church Presenter USB": a folder that runs from a stick.

First run scripts/build_kjv.py, scripts/build_twi.py and scripts/get_speech.py. The first build downloads Tauri's
installer maker (NSIS) and Microsoft's WebView2 installer (about 5 MB together).

The installer works without internet, except on a computer without WebView2; Windows 11 always has it. For those,
"offlineInstaller" in src-tauri/release.json puts all of WebView2 in the installer: a 295 MB download, and that much bigger.

Usage: python scripts/build_release.py
"""
import os
import pathlib
import shutil
import subprocess

ROOT = pathlib.Path(__file__).parent.parent
APP = ROOT / "src-tauri"
SPEECH = APP / "speech"
RELEASE = ROOT / "release"
USB = RELEASE / "Church Presenter USB"
INSTALLER = RELEASE / "Church Presenter installer"
NVIDIA = ["whisper.bin", "ggml-cuda.dll", "cublas64_12.dll", "cublasLt64_12.dll", "cudart64_12.dll", "nvrtc64_120_0.dll",
          "nvrtc-builtins64_124.dll"]  # everything else in src-tauri/speech is in src-tauri/release.json
# Microsoft's C++ files, which the speech engine needs and a new computer may not have. They may be handed out with programs.
MICROSOFT = ["msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll", "vcomp140.dll"]
README = """Church Presenter, USB version

1. Copy this whole folder to a USB 3 stick with at least 4 GB free, or to any computer.
2. Open the folder and start "Church Presenter".

Songs, texts, transcripts, the schedule and themes are kept in the "data" folder here, so they go along with the stick.
Keep your pictures and videos on the stick too. The "data" folder is your work: never delete it, and copy it for a backup.

If Windows says "Windows protected your PC", press "More info", then "Run anyway". It says so because the app is not signed.
If the app does not open on an older computer, connect to the internet and start "WebView2 setup" first.
It adds a part of Windows that may be missing.
Close the app and choose "Eject" before you take the stick out.
"""

if not (SPEECH / "small.bin").exists():
    raise SystemExit("The speech files are not here yet. Run: python scripts/get_speech.py")
for name in MICROSOFT:
    shutil.copy2(pathlib.Path(os.environ["SystemRoot"], "System32", name), SPEECH / name)

subprocess.run(["npx", "tauri", "build", "--config", "src-tauri/release.json"], cwd=ROOT, shell=True, check=True)

(INSTALLER / "NVIDIA").mkdir(parents=True, exist_ok=True)
for name in NVIDIA:
    shutil.copy2(SPEECH / name, INSTALLER / "NVIDIA" / name)
installer = max((APP / "target/release/bundle/nsis").glob("*-setup.exe"), key=lambda f: f.stat().st_mtime)
shutil.copy2(installer, INSTALLER / "Church Presenter setup.exe")

# Only the program is replaced; the data folder may already hold somebody's songs.
for folder in ("bibles", "speech"):
    shutil.rmtree(USB / folder, ignore_errors=True)
    shutil.copytree(APP / folder, USB / folder)
shutil.copy2(APP / "target/release/church-presenter.exe", USB / "Church Presenter.exe")
(USB / "data").mkdir(exist_ok=True)
(USB / "Read me first.txt").write_text(README, encoding="utf-8")
webview = list(pathlib.Path(os.environ["LOCALAPPDATA"], "tauri").rglob("MicrosoftEdgeWebview2Setup.exe"))
if webview:
    shutil.copy2(webview[0], USB / "WebView2 setup.exe")
else:
    print("Careful: the WebView2 installer was not found, so it is not in the USB folder.")

for folder in (INSTALLER, USB):
    print(f"{folder}: {sum(f.stat().st_size for f in folder.rglob('*') if f.is_file()) / 1e9:.2f} GB")
