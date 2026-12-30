<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" width="112" alt="Celer logo">
</p>

<h1 align="center">Celer</h1>

<p align="center">
  <b>Free church presentation software that puts the verse on the wall as the preacher says it.</b><br>
  Bibles in English and Twi, songs and slides, all running on your own computer.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2011-0F1412" alt="Windows 11">
  <img src="https://img.shields.io/badge/Tauri%202-Rust%20%2B%20Svelte-0F1412" alt="Tauri 2, Rust and Svelte">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-GPL--3.0-0F1412" alt="GPL-3.0"></a>
</p>

> **Status:** in development. There is no public download yet; build it from source below.
> The repository keeps the project's first name, `church-presenter`.

## What it does

- **Finds verses fast.** Type a loose or misspelt reference, a phrase, or a passage's name. Book names work in English, Twi (Asante and Akuapem) and Fante.
- **Listens to the preacher.** Speech recognition runs on your computer and suggests the verses it hears. The operator approves each one, or switches to Auto.
- **Shows two languages together**, such as Asante Twi with English.
- **Drives two screens:** Live for the projector, and Stage for the preacher and singers.
- **Handles songs and slides.** It comes with 129 public-domain hymns, imports from EasyWorship and Word, and has a slide designer with templates.
- **Protects your library.** Every library is backed up daily, and a damaged file is replaced from its backup.

## Bibles

| Language | Translations | Terms |
|---|---|---|
| English | KJV, BSB, WEB, ASV, YLT | Public domain |
| Asante Twi, Akuapem Twi | Biblica Open Twi Contemporary Bibles | © Biblica, Inc., CC BY-SA 4.0 |

Bible text can't be edited in the app; only its look can.

## Build from source

You need Windows 11, Rust 1.94 or later, Node.js and Python 3. An NVIDIA card makes listening faster, but isn't required.

```powershell
npm install
npm --prefix ui install

# Bibles (not stored in git)
python scripts/build_kjv.py
python scripts/build_english.py
python scripts/build_twi.py

# Speech engine and models, about 1.5 GB
python scripts/get_speech.py

npm run tauri dev
```

`python scripts/build_release.py` makes the installer and the USB versions in `release/`.

### Tests

```powershell
npm --prefix ui test
npm --prefix ui run check
cargo test --manifest-path src-tauri/Cargo.toml
```

## Where things are

| Folder | What's in it |
|---|---|
| `src-tauri/` | Rust core: Bibles, references, songs, speech, screens, backups |
| `ui/` | Svelte and TypeScript interface |
| `scripts/` | Bible builders, speech download, release builder |
| `docs/design.md` | Design brief. Read it before changing how anything looks |

## Roadmap

1. Bible engine, operator window, Live and Stage outputs *(current)*
2. Verse detection from speech
3. Live streaming, with cameras and a lower-third output
4. Phone remote and Twi speech recognition

Parts of later phases, including speech detection, are already in the app.

## Licence

[GPL-3.0](LICENSE). Celer is free and will never be sold. Bibles, fonts, icons and photos keep their own licences.
