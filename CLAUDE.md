# Celer

The app's name and look are Celer (docs/design.md). The repository, the program file and the identifier org.churchpresenter.app keep the old name: another identifier would lose everybody's songs.

Free, open-source (GPL-3.0) church Bible presentation + live streaming app. Never for sale.
The team is new to Rust: keep Rust simple and readable, no clever generics or macros, and explain non-obvious Rust in a one-line comment.

## Stack
- Tauri 2: Rust core in `src-tauri/`, Svelte + TypeScript UI in `ui/`
- SQLite via `rusqlite` (bundled feature)
- Speech: whisper.cpp's ready-made CUDA server, run as a child process on 127.0.0.1 (speech.rs), so nobody needs the CUDA toolkit to build the app. Model large-v3-turbo (q5_0) with Silero to skip silence. Without a usable NVIDIA card it runs on the processor with small.en, or base.en under 8 threads. Get the files (1.5 GB, not in git) with `python scripts/get_speech.py`
- Handing out: `python scripts/build_release.py` makes release/ (not in git): one installer (NSIS, for one user, no admin rights) that adds the large speech model only where there is an NVIDIA card, and a USB folder, also in a small version without the NVIDIA files. What goes in the installer: src-tauri/release.json. A folder named `data` beside the program makes it the USB version: everything is kept there
- Safety: safe.rs copies every library once a day to backups/ (10 days), puts back the copy when one is damaged (the damaged file is kept), and stops a second Celer on the same folder; the webview's storage (services, themes, settings) is copied to settings.json (store.ts). Test releases on a copy of the USB folder, so nobody's own songs are touched
- Screens: `watchScreens` in Operator.svelte looks every 2 s; display.rs turns Windows' Duplicate into Extend, and `placement` in types.ts gives the projector the first spare screen
- Listening: ui/src/listen.ts cuts the microphone into phrases, and looks at the unfinished one every 0.7 s → `transcribe` → `detect` (spoken.rs for references, `Bible::quoted` for quotations, `read_along` for the chapter that is being read aloud) → Listen.svelte (the Listening column) → `add_line` (sermons.rs) keeps each phrase in sermons.sqlite, never the sound
- Later: GStreamer (`gstreamer-rs`) for streaming with NVIDIA NVENC (`nvh264enc`); a local text model (GGUF from Hugging Face)/Gemini over HTTP via `reqwest`
- Target PC: Windows 11, NVIDIA RTX 3050 6 GB

## Design (learned from studying EasyWorship 7 and OBS)
- Bibles: one SQLite file per translation: `meta(name, abbrev, lang, credit)` and `verses(book, chapter, verse, text)` + FTS5 full-text search. Built by `scripts/build_kjv.py`, `scripts/build_english.py` (BSB, WEB, ASV, YLT) and `scripts/build_twi.py` (not in git); the app opens every .sqlite in `src-tauri/bibles`, and in `bibles` in the data folder: a church's own that may not be handed out, such as the NIV (`scripts/add_niv.py`)
- Ship only public-domain Bibles (KJV, BSB, WEB, ASV, YLT). Others come in through an importer (USFM / OSIS / Zefania XML). Asante and Akuapem Twi are Biblica's open texts (CC BY-SA 4.0): keep the credit and don't change the text. Fante still needs Bible Society of Ghana permission.
- Bible search (look_up in lib.rs) forgives spelling and loose references, and knows passages by name (topics.csv); notes and listening stay strict. Reference parser handles English, Twi (Asante, Akuapem) and Fante book names ("John 3:16", "Yohane 3:16")
- Fonts must support ɛ and ɔ (Twi). Only add a font after checking it has ɛ ɔ Ɛ Ɔ; most don't (ui/src/themes.ts). Archivo gets them from scripts/build_twi_letters.py
- Three output windows driven by one shared "live state": Live (projector), Stage (preacher/singers), Stream (lower-third for broadcast)
- Songs and texts (announcements, sermon points) are the same shape, title + words with a blank line between slides: one `Songs` struct in songs.rs over two files (songs.sqlite, texts.sqlite), one list (WordsTab.svelte), one editor (Editor.svelte) that saves as you type beside the running service. notes.ts turns pasted messages, .docx and .pptx into slides and puts in the verses they mention (no zip or Office library: the webview unpacks them)
- Hymn book: 129 old hymns in hymns.txt (hymns.rs), put in a new song library once, or with the button in Songs. Only words that are free for everybody: writers and translators who died 70 years ago or more (a test checks the years), printed before 1931. Newer songs come in from the church itself (EasyWorship, Word, pasting)
- Slides laid out by hand: design.ts (parts, measured in % of the slide's width; graphics by name), graphics.ts (drawings that come with the app, as SVG without ids), photos.ts (CC0 photos in ui/public/photos, named "photo:candles" in a slide or theme; add the credit to CREDITS.txt and a copy to small/), templates.ts (ready-made slides; any design can be the theme of verses, songs and texts: `lookOf`, `Theme.parts` and `room`), Drawing.svelte draws them everywhere, Designer.svelte edits them. Kept as JSON in the lyrics of a third `Songs` file, designs.sqlite; Rust only passes them on. keeper.svelte.ts does the saving for Editor and Designer
- Two languages: a verse carries the same verse from a second Bible in `also` (add_second in bible.rs)
- Several verses chosen one by one: `selectionItem` in types.ts makes one slide of them (`together`) or one slide each (`verses`)
- Operator window (Operator.svelte): three screens. Prepare: the service as parts, each with things to show or none (`Part` in service.ts), beside one thing at a time (`work`: the open part, a library, an item, or an editor over everything). Service: the order of service on the brush stroke (ServiceLine), Listening, On the screen and Next, Bible or Find anything. Bible: the same page arranged for typing verses quickly. What is clicked becomes Next (`waiting`), Space shows it (service.ts says what is next). Not Bible-centred: everything is an Item made of Slides (ui/src/types.ts); the look is a Theme per kind of item, copied when it goes live; the live state is one `Output` (slide, next, black, logo, alert, theme, paused, restarts)

## Phases
1. Bible engine + operator UI + Live/Stage outputs  ← current
2. Whisper verse detection (the operator approves, or switches to Auto)
3. GStreamer streaming engine: cameras + Stream output → NVENC → RTMP
4. Phone remote (built and tested, set aside on the branch feat/phone-remote), Twi speech recognition (songs and media libraries are already in, built early on request)

## Rules
- Icons come only from Hugeicons (https://hugeicons.com/icons, free set, MIT): ui/src/icons.ts
- The words of a Bible verse are never editable in the app; only their look is (Theme.layout, the text style editor)
- Every feature must be usable in a real service before the next phase starts
- Add a test for every parser and any database code
- Read docs/design.md before changing how anything looks
