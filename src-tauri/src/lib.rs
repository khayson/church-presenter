mod bible;
mod reference;
mod songs;

use bible::{Bible, Verse};
use serde::{Deserialize, Serialize};
use songs::{Song, Songs};
use std::sync::Mutex;
use tauri::{path::BaseDirectory, AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};

/// One screenful of any kind of content (verse, song section, announcement, picture, video). Mirrored in ui/src/types.ts.
#[derive(Clone, Serialize, Deserialize)]
struct Slide {
    text: String,
    caption: String,       // shown under the text on the screen, e.g. "John 3:16"; may be empty
    label: Option<String>, // for the operator and stage only, e.g. "Chorus"
    media: Option<String>, // path of a picture or video shown full screen
}

/// Everything the output windows show. The operator sends the whole thing on every change.
#[derive(Clone, Default, Serialize, Deserialize)]
struct Output {
    slide: Option<Slide>,  // None = clear
    next: Option<Slide>,   // for the Stage window
    black: bool,           // hides everything on the projector
    logo: Option<String>,  // path of the logo picture, shown instead of the slide while set
    alert: Option<String>, // message scrolling along the bottom, e.g. a nursery call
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
}

/// A reference ("John 3:16", "John 3:16,18") is looked up directly; anything else is a full-text search.
#[tauri::command]
fn search(query: String, state: State<AppState>) -> Result<SearchResult, String> {
    let bible = state.bible.lock().unwrap();
    let result = match reference::parse(&query) {
        // Look up each part of "John 3:16,18"; collect stops at the first error, concat joins the parts.
        Some(refs) => refs.iter().map(|r| bible.passage(r)).collect::<Result<Vec<_>, _>>()
            .map(|v| SearchResult { passage: true, verses: v.concat() }),
        None => bible.search(&query, 100).map(|verses| SearchResult { passage: false, verses }),
    };
    result.map_err(|e| e.to_string())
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

/// Shows or hides the Live and Stage windows (show = None only asks). Returns whether they are showing.
#[tauri::command]
fn outputs(show: Option<bool>, app: AppHandle) -> Result<bool, String> {
    for label in ["live", "stage"] {
        if let (Some(window), Some(show)) = (app.get_webview_window(label), show) {
            let done = if show { window.show() } else { window.hide() };
            done.map_err(|e| e.to_string())?;
        }
    }
    let live = app.get_webview_window("live").ok_or("no live window")?;
    live.is_visible().map_err(|e| e.to_string())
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
            std::fs::create_dir_all(&data)?;
            let songs = Songs::open(&data.join("songs.sqlite"))
                .map_err(|e| format!("cannot open the song library in {}: {e}", data.display()))?;
            app.manage(AppState { bible: Mutex::new(bible), songs: Mutex::new(songs), output: Mutex::new(Output::default()) });

            // Outputs go fullscreen on the non-primary screens: Live on the first, Stage on the second.
            // Without a spare screen they start hidden so they don't cover the operator; the Outputs button shows them.
            let primary = app.primary_monitor()?.map(|m| *m.position());
            let mut spare = app.available_monitors()?.into_iter().filter(|m| Some(*m.position()) != primary);
            for (label, title) in [("live", "Live"), ("stage", "Stage")] {
                let monitor = spare.next();
                let window = WebviewWindowBuilder::new(app, label, WebviewUrl::default())
                    .title(title)
                    .additional_browser_args(BROWSER_ARGS)
                    .visible(monitor.is_some())
                    .build()?;
                if let Some(monitor) = monitor {
                    window.set_position(*monitor.position())?;
                    window.set_fullscreen(true)?;
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            search, adjacent, set_output, get_output, outputs, list_songs, save_song, delete_song
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
