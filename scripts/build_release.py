"""Makes the versions to hand out, in the release folder:
  "Celer installer": one setup program for every computer. It adds the large speech model only where there is an NVIDIA card
    (src-tauri/installer.nsh).
  "Celer USB": a folder that runs from a stick.
  "Celer USB small": the same without the files for NVIDIA cards; Listen always uses the processor.

First run scripts/build_kjv.py, scripts/build_english.py, scripts/build_twi.py and scripts/get_speech.py. The first build downloads Tauri's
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
USB = RELEASE / "Celer USB"
SMALL = RELEASE / "Celer USB small"
INSTALLER = RELEASE / "Celer installer"
NVIDIA = ["whisper.bin", "ggml-cuda.dll", "cublas64_12.dll", "cublasLt64_12.dll", "cudart64_12.dll", "nvrtc64_120_0.dll",
          "nvrtc-builtins64_124.dll"]  # everything else in src-tauri/speech is in src-tauri/release.json
# Microsoft's C++ files, which the speech engine needs and a new computer may not have. They may be handed out with programs.
MICROSOFT = ["msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll", "vcomp140.dll"]
README = """Celer, USB version

1. Copy this whole folder to a USB 3 stick with at least {room} GB free, or to any computer.
2. Open the folder and start "Celer".

Songs, texts, transcripts, the schedule and themes are kept in the "data" folder here, so they go along with the stick.
Keep your pictures and videos on the stick too. The "data" folder is your work: never delete it, and copy it for a backup.

If Windows says "Windows protected your PC", press "More info", then "Run anyway". It says so because the app is not signed.
If the app does not open on an older computer, connect to the internet and start "WebView2 setup" first.
It adds a part of Windows that may be missing.
Close the app and choose "Eject" before you take the stick out.
"""

if not (SPEECH / "small.bin").exists():
    raise SystemExit("The speech files are not here yet. Run: python scripts/get_speech.py")

# An installer can't hold more than 2 GB before packing, so the NVIDIA files are packed first, by the same program. This takes
# some minutes, so it is only done again when one of them has changed.
def pack_nvidia():
    packed = APP / "target/nvidia.exe"
    if packed.exists() and packed.stat().st_mtime > max((SPEECH / name).stat().st_mtime for name in NVIDIA):
        return
    makensis = next(pathlib.Path(os.environ["LOCALAPPDATA"], "tauri").glob("NSIS*/makensis.exe"), None)
    if not makensis:
        raise SystemExit("Tauri's installer maker is not here yet. Run once: npx tauri build")
    script = APP / "target/nvidia.nsi"
    files = "\n".join(f'  File "{SPEECH / name}"' for name in NVIDIA)
    script.write_text(f"""Unicode true
SetCompressor /SOLID lzma
SetCompressorDictSize 32
RequestExecutionLevel user
SilentInstall silent
OutFile "{packed.with_suffix('.part')}"
Section
  SetOutPath $INSTDIR
{files}
SectionEnd
""", encoding="utf-8-sig")
    subprocess.run([makensis, "/V2", script], check=True)
    packed.with_suffix(".part").replace(packed)  # only a finished one gets the name

for name in MICROSOFT:
    shutil.copy2(pathlib.Path(os.environ["SystemRoot"], "System32", name), SPEECH / name)

pack_nvidia()
subprocess.run(["npx", "tauri", "build", "--config", "src-tauri/release.json"], cwd=ROOT, shell=True, check=True)

INSTALLER.mkdir(parents=True, exist_ok=True)
shutil.rmtree(INSTALLER / "NVIDIA", ignore_errors=True)  # from when these files were beside the installer
installer = max((APP / "target/release/bundle/nsis").glob("*-setup.exe"), key=lambda f: f.stat().st_mtime)
shutil.copy2(installer, INSTALLER / "Celer setup.exe")

# Only the program is replaced; the data folder may already hold somebody's songs.
webview = list(pathlib.Path(os.environ["LOCALAPPDATA"], "tauri").rglob("MicrosoftEdgeWebview2Setup.exe"))
if not webview:
    print("Careful: the WebView2 installer was not found, so it is not in the USB folders.")
for usb, leave_out, room in ((USB, [], 4), (SMALL, NVIDIA, 1)):
    for folder in ("bibles", "speech"):
        shutil.rmtree(usb / folder, ignore_errors=True)
        shutil.copytree(APP / folder, usb / folder, ignore=shutil.ignore_patterns(*leave_out))
    shutil.copy2(APP / "target/release/church-presenter.exe", usb / "Celer.exe")
    (usb / "data").mkdir(exist_ok=True)
    (usb / "Read me first.txt").write_text(README.format(room=room), encoding="utf-8")
    if webview:
        shutil.copy2(webview[0], usb / "WebView2 setup.exe")

for folder in (INSTALLER, USB, SMALL):
    print(f"{folder}: {sum(f.stat().st_size for f in folder.rglob('*') if f.is_file()) / 1e9:.2f} GB")
