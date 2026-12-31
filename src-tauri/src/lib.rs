mod bible;
mod display;
mod easyworship;
mod hymns;
mod reference;
mod safe;
mod sermons;
mod topics;
mod songs;
mod speech;
mod spoken;

use bible::{add_second, read_along, Bible, Verse};
use serde::{Deserialize, Serialize};
use sermons::{Line, Sermon, Sermons};
use songs::{Song, Songs};
use speech::Speech;
use spoken::Place;
use std::{fs, path::{Path, PathBuf}, sync::Mutex, time::{SystemTime, UNIX_EPOCH}};
use tauri::{ipc::{InvokeBody, Request}, path::BaseDirectory, AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};

/// The two windows the congregation and the stage see.
const OUTPUTS: [(&str, &str); 2] = [("live", "Live"), ("stage", "Stage")];

/// One screenful of any kind of content (verse, song section, announcement, picture, video). Mirrored in ui/src/types.ts.
#[derive(Clone, Serialize, Deserialize)]
struct Slide {
    text: String,
    caption: String,       // shown under the text on the screen, e.g. "John 3:16"; may be empty
    also: Option<String>,  // the same words in a second language, shown under them
    note: Option<String>,  // where it is from, small at the bottom in the Celer look: the Bible or the song
    label: Option<String>, // for the operator and stage only, e.g. "Chorus"
    media: Option<String>, // path of a picture or video shown full screen
    design: Option<serde_json::Value>, // laid out by hand; only the UI reads it (ui/src/design.ts)
}

/// How slides look on the projector. Themes are edited and stored in the UI (ui/src/themes.ts); this carries the current one.
#[derive(Clone, Serialize, Deserialize)]
struct Theme {
    name: String,
    font: String,
    weight: u16,             // 400 = regular, 700 = bold
    size: f32,               // multiplies the automatic text size
    color: String,           // of the text
    background: String,      // colour behind the text
    picture: Option<String>, // path of a picture over the background colour
    dim: f32,                // 0 to 1: how much of the background colour is laid over the picture, so text stays readable
    align: String,           // left or center
    place: String,           // top, center or bottom
    brush: Option<bool>,     // the Celer look: reference above the verse, a brush stroke, the note at the bottom
    parts: Option<serde_json::Value>, // from a slide design: its shapes and pictures; only the UI reads these two
    layout: Option<serde_json::Value>, // the whole slide laid out by hand, with places for the words
    room: Option<serde_json::Value>,  // and the space it leaves for the words
}

/// Everything the output windows show. The operator sends the whole thing on every change.
#[derive(Clone, Default, Serialize, Deserialize)]
struct Output {
    slide: Option<Slide>,  // None = clear
    next: Option<Slide>,   // for the Stage window
    black: bool,           // hides everything on the projector
    logo: Option<String>,  // path of the logo picture, shown instead of the slide while set
    alert: Option<String>, // message scrolling along the bottom, e.g. a nursery call
    theme: Option<Theme>,  // how the slide looks
    paused: bool,          // holds a live video on its current frame
    restarts: u32,         // goes up by one each time the operator restarts the live video
}

/// Shared state. Mutex because Tauri commands may run on several threads at once.
struct AppState {
    bibles: Mutex<Vec<Bible>>, // never empty; English first
    songs: Mutex<Songs>,
    texts: Mutex<Songs>, // announcements and other typed slides
    designs: Mutex<Songs>, // slides laid out by hand, as JSON in place of the lyrics
    sermons: Mutex<Sermons>,
    output: Mutex<Output>,
    speech: Mutex<Option<Speech>>, // running only while the operator listens
    data: PathBuf, // the folder of the libraries
    notes: Mutex<Vec<String>>, // what was repaired at the start, for the operator
    _lock: fs::File, // held for as long as the app runs (see safe.rs)
}

#[derive(Serialize)]
struct SearchResult {
    passage: bool, // true when the query was a reference: the verses read in order as one passage
    verses: Vec<Verse>,
    books: Vec<u8>, // books whose name starts with the query, for a reference that is still being typed
    guessed: bool,  // not what was typed, but what was probably meant
    topics: Vec<topics::Topic>, // passages known by this name
}

/// The Bible with this id, or the first one if it is no longer installed.
fn find<'a>(bibles: &'a [Bible], id: &str) -> &'a Bible {
    bibles.iter().find(|b| b.id == id).unwrap_or(&bibles[0])
}

/// Adds the second language, if the operator chose one that is installed.
fn with_second(bibles: &[Bible], mut verses: Vec<Verse>, second: Option<&str>) -> Result<Vec<Verse>, String> {
    if let Some(bible) = second.and_then(|id| bibles.iter().find(|b| b.id == id)) {
        add_second(&mut verses, bible).map_err(|e| e.to_string())?;
    }
    Ok(verses)
}

#[derive(Serialize)]
struct BibleInfo {
    id: String,
    name: String,
    title: String,
    credit: String,
    language: usize, // which of a book's names (see books) is in this Bible's language
}

/// The Bibles installed with the app.
#[tauri::command]
fn bibles(state: State<AppState>) -> Vec<BibleInfo> {
    state.bibles.lock().unwrap().iter()
        .map(|b| BibleInfo { id: b.id.clone(), name: b.name.clone(), title: b.title.clone(), credit: b.credit.clone(), language: b.language })
        .collect()
}

/// What the operator probably means, from the most certain to the least.
fn look_up(bible: &Bible, query: &str, near: u8) -> rusqlite::Result<SearchResult> {
    let passage = |refs: &[reference::Reference]| -> rusqlite::Result<Vec<Verse>> {
        // Look up each part of "John 3:16,18"; collect stops at the first error, concat joins the parts.
        Ok(refs.iter().map(|r| bible.passage(r)).collect::<Result<Vec<_>, _>>()?.concat())
    };
    let is = |verses, guessed| SearchResult { passage: true, verses, books: Vec::new(), guessed, topics: Vec::new() };
    let strict = reference::parse(query);
    let guessed = strict.is_none();
    if let Some(refs) = strict.or_else(|| reference::parse_loosely(query)) {
        let verses = passage(&refs)?;
        if !verses.is_empty() {
            return Ok(is(verses, guessed));
        }
        // John 3:99: the chapter is there, the verse is not.
        let chapter = reference::Reference { book: refs[0].book, chapter: refs[0].chapter, verse: None, end: None };
        return Ok(is(passage(&[chapter])?, true));
    }
    let (books, topics) = (reference::matching_books(query), topics::find(query));
    // One letter matches almost every verse, so it only looks for books.
    if query.trim().chars().count() < 2 {
        return Ok(SearchResult { passage: false, verses: Vec::new(), books, guessed: false, topics });
    }
    let verses = bible.search(query, 100, near)?;
    if !verses.is_empty() {
        return Ok(SearchResult { passage: false, verses, books, guessed: false, topics });
    }
    // Nothing at all: it may be a book that is spelt nearly like this.
    let books = if books.is_empty() && topics.is_empty() { reference::nearest_book(query).into_iter().collect() } else { books };
    let verses = if books.is_empty() { bible.search_closest(query, 30, near)? } else { Vec::new() };
    Ok(SearchResult { passage: false, verses, books, guessed: true, topics })
}

/// A reference ("John 3:16", "John 3:16,18") is looked up directly; anything else is a full-text search.
/// (async) runs it off the main thread, so searching on every key press never freezes the windows.
#[tauri::command(async)]
fn search(bible: String, second: Option<String>, query: String, near: Option<u8>, state: State<AppState>) -> Result<SearchResult, String> {
    let bibles = state.bibles.lock().unwrap();
    let bible = find(&bibles, &bible);
    let mut result = look_up(bible, &query, near.unwrap_or(0)).map_err(|e| e.to_string())?;
    result.verses = with_second(&bibles, result.verses, second.as_deref())?;
    Ok(result)
}

/// The books of a Bible: number, names (English, Asante Twi, Fante, Akuapem Twi) and number of chapters.
#[tauri::command]
fn books(bible: String, state: State<AppState>) -> Result<Vec<(u8, [&'static str; 4], u32)>, String> {
    let books = find(&state.bibles.lock().unwrap(), &bible).books().map_err(|e| e.to_string())?;
    Ok(books.into_iter().map(|(book, chapters)| (book, reference::names(book), chapters)).collect())
}

/// The next (forward = true) or previous verse in Bible order; lets a live passage run past its last verse, in the same languages.
#[tauri::command]
fn adjacent(verse: Verse, forward: bool, state: State<AppState>) -> Result<Option<Verse>, String> {
    let bibles = state.bibles.lock().unwrap();
    let next = find(&bibles, &verse.bible).adjacent(&verse, forward).map_err(|e| e.to_string())?;
    let second = verse.also.as_ref().map(|a| a.bible.as_str());
    Ok(with_second(&bibles, next.into_iter().collect(), second)?.pop())
}

/// Sets what the outputs show and tells every window (Live and Stage listen for "output").
#[tauri::command]
fn set_output(output: Output, state: State<AppState>, app: AppHandle) -> Result<(), String> {
    *state.output.lock().unwrap() = output.clone();
    app.emit("output", output).map_err(|e| e.to_string())
}

/// Lets a freshly opened Live or Stage window catch up with the current state.
#[tauri::command]
fn get_output(state: State<AppState>) -> Output {
    state.output.lock().unwrap().clone()
}

#[derive(Serialize)]
struct Screen {
    name: String,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    operator: bool, // the operator window is on this one, so an output must not cover it
}

/// The screens connected to this PC.
#[tauri::command]
fn screens(app: AppHandle) -> Result<Vec<Screen>, String> {
    let operator = app.get_webview_window("main").and_then(|w| w.current_monitor().ok().flatten()).map(|m| *m.position());
    let monitors = app.available_monitors().map_err(|e| e.to_string())?;
    Ok(monitors.iter().map(|m| Screen {
        name: m.name().cloned().unwrap_or_default(),
        x: m.position().x,
        y: m.position().y,
        width: m.size().width,
        height: m.size().height,
        operator: Some(*m.position()) == operator,
    }).collect())
}

/// Makes the projector a screen of its own, instead of a copy of the operator's. (async) = not on the window's thread, as Windows takes a second or two.
#[tauri::command(async)]
fn separate_screens() -> Result<(), String> {
    display::separate()
}

/// Puts an output ("live" or "stage") on a screen, by its name from screens(). "window" = an ordinary window, "off" = hidden.
#[tauri::command]
fn place_output(output: String, to: String, app: AppHandle) -> Result<(), String> {
    if !OUTPUTS.iter().any(|(label, _)| *label == output) {
        return Err(format!("there is no output called {output}"));
    }
    let window = app.get_webview_window(&output).ok_or("that output window is missing")?;
    // The closure lets `?` collect any window error in one place.
    let place = || -> tauri::Result<bool> {
        if to == "off" {
            window.hide()?;
            return Ok(true);
        }
        window.set_fullscreen(false)?;
        if to == "window" {
            window.show()?;
            return Ok(true);
        }
        let Some(monitor) = app.available_monitors()?.into_iter().find(|m| m.name() == Some(&to)) else {
            return Ok(false);
        };
        // The screen is named here: moving the window first and then filling "its" screen can fill the operator's,
        // because Windows has not moved it yet.
        window.set_fullscreen_on_monitor(monitor.position().cast::<f64>())?;
        window.show()?;
        // When the projector became a screen of its own after Celer opened, Windows 11 pulls the window back to the
        // operator's screen the first time it is shown. So it is told again; otherwise this changes nothing.
        window.set_position(*monitor.position())?;
        window.set_size(*monitor.size())?;
        Ok(true)
    };
    match place() {
        Ok(true) => Ok(()),
        Ok(false) => Err("That screen is no longer connected.".into()),
        Err(e) => Err(e.to_string()),
    }
}

/// Saves a schedule file. It is written next to the old one first, so a crash halfway can't destroy the old schedule.
#[tauri::command]
fn write_text(path: String, contents: String) -> Result<(), String> {
    save_whole(&path, &contents)
}

fn save_whole(path: &str, contents: &str) -> Result<(), String> {
    let half_written = format!("{path}.saving");
    fs::write(&half_written, contents)
        .and_then(|_| fs::rename(&half_written, path))
        .map_err(|e| format!("Could not save {path}: {e}"))
}

/// What was repaired when the app started. Told once.
#[tauri::command]
fn start_notes(state: State<AppState>) -> Vec<String> {
    std::mem::take(&mut *state.notes.lock().unwrap())
}

/// A copy of what the browser part keeps: the services, themes and settings (keepCopy in ui/src/store.ts).
#[tauri::command]
fn keep_settings(contents: String, state: State<AppState>) -> Result<(), String> {
    save_whole(&state.data.join("settings.json").to_string_lossy(), &contents)
}

#[tauri::command]
fn kept_settings(state: State<AppState>) -> Option<String> {
    fs::read_to_string(state.data.join("settings.json")).ok()
}

#[tauri::command]
fn read_schedule(path: String) -> Result<String, String> {
    fs::read_to_string(&path).map_err(|e| format!("Could not open {path}: {e}"))
}

/// Copies every song out of an EasyWorship library that isn't here yet. Returns (songs found, songs added).
#[tauri::command]
fn import_easyworship(path: String, state: State<AppState>) -> Result<(usize, usize), String> {
    let found = easyworship::read(Path::new(&path))?;
    let added = state.songs.lock().unwrap().import(&found).map_err(|e| e.to_string())?;
    Ok((found.len(), added))
}

/// Puts the hymn book in the song library. Returns how many hymns were not there yet.
#[tauri::command]
fn add_hymns(state: State<AppState>) -> Result<usize, String> {
    state.songs.lock().unwrap().add_hymns().map_err(|e| e.to_string())
}

/// The library for a kind of item: "song", "text" for announcements, or "design".
/// 'a says the library lives as long as the state it is borrowed from.
fn library<'a>(kind: &str, state: &'a State<AppState>) -> &'a Mutex<Songs> {
    match kind {
        "text" => &state.texts,
        "design" => &state.designs,
        _ => &state.songs,
    }
}

#[tauri::command]
fn list_songs(kind: String, query: String, state: State<AppState>) -> Result<Vec<Song>, String> {
    library(&kind, &state).lock().unwrap().list(&query).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_song(kind: String, song: Song, state: State<AppState>) -> Result<i64, String> {
    if song.title.trim().is_empty() {
        return Err("It needs a title.".into());
    }
    library(&kind, &state).lock().unwrap().save(&song).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_song(kind: String, id: i64, state: State<AppState>) -> Result<(), String> {
    library(&kind, &state).lock().unwrap().delete(id).map_err(|e| e.to_string())
}

/// Loads the speech model. Takes a few seconds, so it runs off the main thread.
#[tauri::command(async)]
fn start_speech(state: State<AppState>, app: AppHandle) -> Result<(), String> {
    let folder = if cfg!(debug_assertions) {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("speech")
    } else {
        app.path().resource_dir().map_err(|e| e.to_string())?.join("speech")
    };
    let mut speech = state.speech.lock().unwrap();
    if speech.is_none() {
        *speech = Some(Speech::start(&folder)?);
    }
    Ok(())
}

#[tauri::command(async)]
fn stop_speech(state: State<AppState>) {
    *state.speech.lock().unwrap() = None; // dropping it stops the engine
}

/// The words in a short WAV recording, sent as raw bytes because a list of numbers would be slow.
#[tauri::command]
async fn transcribe(request: Request<'_>, state: State<'_, AppState>) -> Result<String, String> {
    let InvokeBody::Raw(wav) = request.body() else { return Err("transcribe needs a WAV recording".into()) };
    // Only the port is taken out of the lock, so nothing waits while the engine works.
    let port = state.speech.lock().unwrap().as_ref().map(|s| s.port).ok_or("The speech engine is not running.")?;
    speech::transcribe(port, wav.clone()).await.map_err(|e| format!("The speech engine stopped answering: {e}"))
}

#[derive(Serialize)]
struct Heard {
    verses: Vec<Verse>,
    quoted: bool, // recognised by its words, not by its reference
    whole: bool,  // a chapter was named without a verse
}

#[derive(Serialize)]
struct Detected {
    heard: Vec<Heard>,
    place: Place, // give it back with the next phrase
}

/// The passages in what the preacher said, shown in the chosen Bible.
#[tauri::command(async)]
fn detect(bible: String, second: Option<String>, text: String, mut place: Place, state: State<AppState>) -> Result<Detected, String> {
    let bibles = state.bibles.lock().unwrap();
    let chosen = find(&bibles, &bible);
    let mut heard = Vec::new();
    for r in spoken::references(&text, &mut place) {
        let verses = chosen.passage(&r).map_err(|e| e.to_string())?;
        if !verses.is_empty() {
            heard.push(Heard { verses, quoted: false, whole: r.verse.is_none() }); // otherwise there is no such verse: misheard
        }
    }
    // Read aloud from the chapter they are in, or from the open one again after a verse from elsewhere.
    let mut along = None;
    for at in [place.reading, place.open.map(|(book, chapter)| (book, chapter, 1))].into_iter().flatten() {
        if along.is_none() {
            along = read_along(&bibles, &text, at).map_err(|e| e.to_string())?.map(|(verse, run)| ((at.0, at.1, verse), run));
        }
    }
    // Or quoted from anywhere. The engine listens in English, so that is looked for in the English Bible.
    let quoted = bibles[0].quoted(&text).map_err(|e| e.to_string())?.map(|(v, run)| ((v.book, v.chapter, v.verse), run));
    // max_by_key takes the last of equals: the chapter they are in.
    if let Some((at, _)) = [quoted, along].into_iter().flatten().max_by_key(|(_, run)| *run) {
        // `open` stays: after quoting a psalm, "verse 17" still means the open chapter.
        place.reading = Some(at);
        let r = reference::Reference { book: at.0, chapter: at.1, verse: Some(at.2), end: None };
        let same = |v: &Verse| (v.book, v.chapter, v.verse) == at;
        if !heard.iter().any(|h| h.verses.iter().any(same)) {
            let mut verses = chosen.passage(&r).map_err(|e| e.to_string())?;
            if verses.is_empty() {
                // The Twi Bibles join a few verses; then English is better than nothing.
                for bible in bibles.iter() {
                    if verses.is_empty() {
                        verses = bible.passage(&r).map_err(|e| e.to_string())?;
                    }
                }
            }
            if !verses.is_empty() {
                heard.push(Heard { verses, quoted: true, whole: false });
            }
        }
    }
    for h in &mut heard {
        // take leaves an empty list behind for a moment, because the verses can't be moved out of a borrowed Heard
        h.verses = with_second(&bibles, std::mem::take(&mut h.verses), second.as_deref())?;
    }
    Ok(Detected { heard, place })
}

/// Keeps a phrase that was heard, with the names of the passages in it.
#[tauri::command(async)]
fn add_line(text: String, verses: Vec<String>, state: State<AppState>) -> Result<(), String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_secs() as i64;
    state.sermons.lock().unwrap().add(now, &text, &verses).map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn list_sermons(query: String, state: State<AppState>) -> Result<Vec<Sermon>, String> {
    state.sermons.lock().unwrap().list(&query).map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn sermon_lines(id: i64, state: State<AppState>) -> Result<Vec<Line>, String> {
    state.sermons.lock().unwrap().lines(id).map_err(|e| e.to_string())
}

#[tauri::command]
fn rename_sermon(id: i64, title: String, state: State<AppState>) -> Result<(), String> {
    state.sermons.lock().unwrap().rename(id, &title).map_err(|e| e.to_string())
}

/// Puts corrected words in place of what was heard between two times.
#[tauri::command]
fn correct_sermon(id: i64, from: i64, to: i64, text: String, state: State<AppState>) -> Result<(), String> {
    state.sermons.lock().unwrap().correct(id, from, to, &text).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_sermon(id: i64, state: State<AppState>) -> Result<(), String> {
    state.sermons.lock().unwrap().delete(id).map_err(|e| e.to_string())
}

/// The folder "data" beside the program, if there is one. Then this is the USB version (scripts/build_release.py)
/// and everything is kept there, so it goes along to the next computer.
fn usb_data() -> Option<PathBuf> {
    let folder = std::env::current_exe().ok()?.parent()?.join("data");
    folder.is_dir().then_some(folder)
}

/// The drive the USB version runs from, such as "E:". The next computer may give the stick another letter.
#[tauri::command]
fn usb_drive() -> Option<String> {
    usb_data()?.to_str()?.get(..2).map(String::from)
}

/// Opens every Bible file in the folder, and in `own`, where a church keeps those that may not be handed out; that folder need not
/// exist. English first. A damaged one is left out and noted, so the others still work.
fn open_bibles(folder: &Path, own: &Path, notes: &mut Vec<String>) -> Result<Vec<Bible>, String> {
    let entries = fs::read_dir(folder).map_err(|e| format!("cannot read {}: {e}", folder.display()))?;
    let mut bibles = Vec::new();
    // flatten skips entries that can't be read
    for path in entries.chain(fs::read_dir(own).into_iter().flatten()).flatten().map(|entry| entry.path()).filter(|p| p.extension().is_some_and(|e| e == "sqlite")) {
        match Bible::open(&path) {
            Ok(bible) => bibles.push(bible),
            Err(e) => notes.push(format!("One Bible can't be opened: {} ({e}). Install Celer again to get it back.", path.display())),
        }
    }
    if bibles.is_empty() {
        return Err(format!("The Bibles are missing. Install Celer again, or copy the USB version again. (They belong in {}; developers: see scripts/build_kjv.py)", folder.display().to_string().trim_start_matches(r"\\?\")));
    }
    bibles.sort_by_key(|b| b.language);
    Ok(bibles)
}

// Video on the projector must start with sound without a click in that window. Every window in the app
// must use the same browser arguments, so tauri.conf.json sets the same string for the operator window.
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required";

/// Opens the files and the windows.
fn open_app(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let mut notes = Vec::new();
    let usb = usb_data();
    // Songs, texts and transcripts. The browser part keeps the schedule, themes and settings in its own folder.
    let data = match &usb { Some(folder) => folder.clone(), None => app.path().app_data_dir()? };
    let bibles = open_bibles(&app.path().resolve("bibles", BaseDirectory::Resource)?, &data.join("bibles"), &mut notes)?;
    let browser = match &usb { Some(folder) => folder.join("browser"), None => app.path().app_local_data_dir()? };
    fs::create_dir_all(&data).map_err(|e| format!("Celer can't use the folder {}: {e}", data.display()))?;
    let Some(lock) = safe::take(&data).map_err(|e| format!("Celer can't use the folder {}: {e}", data.display()))? else {
        if !safe::show_open_one() {
            safe::tell("Celer is already open, or still closing. Look for it on the taskbar, or try again in a moment.");
        }
        std::process::exit(0);
    };
    for (name, called) in [("songs", "Your songs"), ("texts", "Your texts"), ("designs", "Your slides"), ("sermons", "The transcripts")] {
        notes.extend(safe::look_after(&data, name, called)?); // nothing is added when all is well
    }
    let first_time = !data.join("songs.sqlite").exists();
    let mut songs = Songs::open(&data.join("songs.sqlite"))
        .map_err(|e| format!("cannot open the song library in {}: {e}", data.display()))?;
    if first_time {
        songs.add_hymns()?; // only once: a hymn that the church deletes stays deleted
    }
    let texts = Songs::open(&data.join("texts.sqlite"))
        .map_err(|e| format!("cannot open the text library in {}: {e}", data.display()))?;
    let designs = Songs::open(&data.join("designs.sqlite"))
        .map_err(|e| format!("cannot open the slide library in {}: {e}", data.display()))?;
    let sermons = Sermons::open(&data.join("sermons.sqlite"))
        .map_err(|e| format!("cannot open the transcripts in {}: {e}", data.display()))?;
    app.manage(AppState { _lock: lock, notes: Mutex::new(notes), data, bibles: Mutex::new(bibles), songs: Mutex::new(songs), texts: Mutex::new(texts), designs: Mutex::new(designs), sermons: Mutex::new(sermons), output: Mutex::new(Output::default()), speech: Mutex::new(None) });

    // Both outputs start hidden; the operator window places them (place_output) once it knows the saved choice.
    for (label, title) in OUTPUTS {
        WebviewWindowBuilder::new(app, label, WebviewUrl::default())
            .title(title)
            .inner_size(960.0, 540.0) // the size when shown "In a window"
            .additional_browser_args(BROWSER_ARGS)
            .data_directory(browser.clone()) // must be the same for every window
            .visible(false)
            .build()?;
    }
    // The operator window comes last ("create": false in tauri.conf.json), because its page uses everything above.
    let main = WebviewWindowBuilder::from_config(app, &app.config().app.windows[0])?.data_directory(browser).build()?;
    main.maximize()?; // "maximized" in tauri.conf.json does nothing for a window without the title bar of Windows
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            if let Err(e) = open_app(app) {
                safe::tell(&format!("Celer could not open.\n\n{e}"));
                std::process::exit(1);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    window.app_handle().exit(0); // otherwise the hidden outputs would keep the app running
                } else {
                    // Closing an output only hides it, so it can be shown again; the operator window updates its Screens menu.
                    api.prevent_close();
                    let _ = window.hide();
                    let _ = window.emit("output-closed", window.label());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            search, bibles, books, adjacent, set_output, get_output, screens, separate_screens, place_output, write_text, read_schedule,
            list_songs, save_song, delete_song, import_easyworship, add_hymns, start_speech, stop_speech, transcribe, detect,
            add_line, list_sermons, sermon_lines, rename_sermon, correct_sermon, delete_sermon, usb_drive,
            start_notes, keep_settings, kept_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
