"""Downloads the speech engine and models that Listen uses (about 1.5 GB) into src-tauri/speech.

All are free under the MIT licence and run on this computer:
  whisper.cpp for NVIDIA cards, Whisper large-v3-turbo (made smaller), and Silero, which skips silence.
  Computers without an NVIDIA card use Whisper small, or base when the processor is weak too (speech.rs picks).
To try another Whisper model, put its ggml .bin file in src-tauri/speech under the name whisper.bin.

Usage: python scripts/get_speech.py
"""
import hashlib
import pathlib
import time
import urllib.error
import urllib.request
import zipfile

FOLDER = pathlib.Path(__file__).parent.parent / "src-tauri" / "speech"
HF = "https://huggingface.co"
ENGINE = "engine.zip"
UNUSED = ("llama.dll", "parakeet.dll", "SDL2.dll", "nvblas64_12.dll")  # for other programs in the same download
FILES = [  # file, address (fixed versions), SHA-256
    ("silence.bin", f"{HF}/ggml-org/whisper-vad/resolve/9ffd54a1e1ee413ddf265af9913beaf518d1639b/ggml-silero-v6.2.0.bin",
     "2aa269b785eeb53a82983a20501ddf7c1d9c48e33ab63a41391ac6c9f7fb6987"),
    ("whisper.bin", f"{HF}/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-large-v3-turbo-q5_0.bin",
     "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2"),
    ("small.bin", f"{HF}/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-small.en-q5_1.bin",
     "bfdff4894dcb76bbf647d56263ea2a96645423f1669176f4844a1bf8e478ad30"),
    ("base.bin", f"{HF}/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-base.en-q5_1.bin",
     "4baf70dd0d7c4247ba2b81fafd9c01005ac77c2f9ef064e00dcf195d0e2fdd2f"),
    (ENGINE, "https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-win-cuda-12.4.0-x64.zip",
     "34f872ce724ca1ff0a4afca481853e5ee74250f8cb22153e499f953562846039"),
]


def download(file, url, sha256):
    print(f"Downloading {url}", flush=True)
    half = FOLDER / f"{file}.part"
    # A dropped connection carries on where it stopped, also when the script is run again.
    for attempt in range(100):
        have = half.stat().st_size if half.exists() else 0
        request = urllib.request.Request(url, headers={"User-Agent": "speech-setup-script/1.0", "Range": f"bytes={have}-"})
        try:
            with urllib.request.urlopen(request, timeout=60) as response:
                size = int(response.headers["Content-Length"]) + (have if response.status == 206 else 0)
                with open(half, "ab" if response.status == 206 else "wb") as out:
                    while block := response.read(1 << 20):
                        out.write(block)
        except urllib.error.HTTPError as e:
            if e.code != 416:  # 416: nothing is left to download
                raise
            break
        except OSError as e:
            print(f"  connection lost ({e}), trying again", flush=True)
            time.sleep(6)
            continue
        if half.stat().st_size == size:
            break
        print("  connection lost, trying again", flush=True)
    else:
        raise SystemExit("The internet connection keeps dropping. Run this again later; it carries on where it stopped.")
    with open(half, "rb") as f:
        correct = hashlib.file_digest(f, "sha256").hexdigest() == sha256
    if not correct:
        half.unlink()
        raise SystemExit(f"{file} is not the published file, so it was deleted. Try again.")
    half.replace(FOLDER / file)


FOLDER.mkdir(exist_ok=True)
for file, url, sha256 in FILES:
    done = FOLDER / "whisper-server.exe" if file == ENGINE else FOLDER / file
    if not done.exists():
        download(file, url, sha256)

archive = FOLDER / ENGINE
if archive.exists():
    with zipfile.ZipFile(archive) as z:
        # Only the server and the libraries it needs. The server goes last: it marks the job as finished.
        wanted = [n for n in z.namelist() if n.endswith((".dll", "whisper-server.exe")) and not n.endswith(UNUSED)]
        for name in sorted(wanted, key=lambda n: n.endswith(".exe")):
            (FOLDER / pathlib.PurePosixPath(name).name).write_bytes(z.read(name))
    archive.unlink()
print("Ready:", ", ".join(sorted(p.name for p in FOLDER.iterdir())))
