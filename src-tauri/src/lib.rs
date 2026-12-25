mod bible;
mod easyworship;
mod reference;
mod songs;

use bible::{Bible, Verse};
use serde::{Deserialize, Serialize};
use songs::{Song, Songs};
use std::{fs, path::Path, sync::Mutex};
use tauri::{path::BaseDirectory, AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};

/// The two windows the congregation and the stage see.
const OUTPUTS: [(&str, &str); 2] = [("live", "Live"), ("stage", "Stage")];

/// One screenful of any kind of content (verse, song section, announcement, picture, video). Mirrored in ui/src/types.ts.
#[derive(Clone, Serialize, Deserialize)]
struct Slide {
    text: String,
    caption: String,       // shown under the text on the screen, e.g. "John 3:16"; may be empty
    label: Option<String>, // for the operator and stage only, e.g. "Chorus"
    media: Option<String>, // path of a picture or video shown full screen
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
    bible: Mutex<Bible>,
    songs: Mutex<Songs>,
    output: Mutex<Output>,
}

#[derive(Serialize)]
struct SearchResult {
    passage: bool, // true when the query was a reference: the verses read in order as one passage
    verses: Vec<Verse>,
    books: Vec<u8>, // books whose name starts with the query, for a reference that is still being typed
}

/// A reference ("John 3:16", "John 3:16,18") is looked up directly; anything else is a full-text search.
/// (async) runs it off the main thread, so searching on every key press never freezes the windows.
#[tauri::command(async)]
fn search(query: String, state: State<AppState>) -> Result<SearchResult, String> {
    let bible = state.bible.lock().unwrap();
    let result = match reference::parse(&query) {
        // Look up each part of "John 3:16,18"; collect stops at the first error, concat joins the parts.
        Some(refs) => refs.iter().map(|r| bible.passage(r)).collect::<Result<Vec<_>, _>>()
            .map(|v| SearchResult { passage: true, verses: v.concat(), books: Vec::new() }),
        None => {
            let books = reference::matching_books(&query);
            // One letter matches almost every verse, so it only looks for books.
            let verses = if query.trim().chars().count() < 2 { Ok(Vec::new()) } else { bible.search(&query, 100) };
            verses.map(|verses| SearchResult { passage: false, verses, books })
        }
    };
    result.map_err(|e| e.to_string())
}

/// The books of the open Bible: number, names (English, Twi, Fante) and number of chapters.
#[tauri::command]
fn books(state: State<AppState>) -> Result<Vec<(u8, [&'static str; 3], u32)>, String> {
    let books = state.bible.lock().unwrap().books().map_err(|e| e.to_string())?;
    Ok(books.into_iter().map(|(book, chapters)| (book, reference::names(book), chapters)).collect())
}

/// The next (forward = true) or previous verse in Bible order; lets a live passage run past its last verse.
#[tauri::command]
fn adjacent(verse: Verse, forward: bool, state: State<AppState>) -> Result<Option<Verse>, String> {
    state.bible.lock().unwrap().adjacent(&verse, forward).map_err(|e| e.to_string())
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
        width: m.size().width,
        height: m.size().height,
        operator: Some(*m.position()) == operator,
    }).collect())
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
        if to != "window" {
            let Some(monitor) = app.available_monitors()?.into_iter().find(|m| m.name() == Some(&to)) else {
                return Ok(false);
            };
            window.set_position(*monitor.position())?;
            window.set_fullscreen(true)?;
        }
        window.show()?;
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
fn write_schedule(path: String, contents: String) -> Result<(), String> {
    let half_written = format!("{path}.saving");
    fs::write(&half_written, contents)
        .and_then(|_| fs::rename(&half_written, &path))
        .map_err(|e| format!("Could not save {path}: {e}"))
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

#[tauri::command]
fn list_songs(query: String, state: State<AppState>) -> Result<Vec<Song>, String> {
    state.songs.lock().unwrap().list(&query).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_song(song: Song, state: State<AppState>) -> Result<i64, String> {
    if song.title.trim().is_empty() {
        return Err("A song needs a title.".into());
    }
    state.songs.lock().unwrap().save(&song).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_song(id: i64, state: State<AppState>) -> Result<(), String> {
    state.songs.lock().unwrap().delete(id).map_err(|e| e.to_string())
}

// Video on the projector must start with sound without a click in that window. Every window in the app
// must use the same browser arguments, so tauri.conf.json sets the same string for the operator window.
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let path = app.path().resolve("bibles/kjv.sqlite", BaseDirectory::Resource)?;
            let bible = Bible::open(&path)
                .map_err(|e| format!("cannot open {}: {e} (run scripts/build_kjv.py)", path.display()))?;
            let data = app.path().app_data_dir()?;
            fs::create_dir_all(&data)?;
            let songs = Songs::open(&data.join("songs.sqlite"))
                .map_err(|e| format!("cannot open the song library in {}: {e}", data.display()))?;
            app.manage(AppState { bible: Mutex::new(bible), songs: Mutex::new(songs), output: Mutex::new(Output::default()) });

            // Both outputs start hidden; the operator window places them (place_output) once it knows the saved choice.
            for (label, title) in OUTPUTS {
                WebviewWindowBuilder::new(app, label, WebviewUrl::default())
                    .title(title)
                    .inner_size(960.0, 540.0) // the size when shown "In a window"
                    .additional_browser_args(BROWSER_ARGS)
                    .visible(false)
                    .build()?;
            }
            // The operator window comes last ("create": false in tauri.conf.json), because its page uses everything above.
            WebviewWindowBuilder::from_config(app, &app.config().app.windows[0])?.build()?;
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
            search, books, adjacent, set_output, get_output, screens, place_output, write_schedule, read_schedule,
            list_songs, save_song, delete_song, import_easyworship
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
