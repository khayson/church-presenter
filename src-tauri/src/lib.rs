mod bible;
mod reference;

use bible::{Bible, Verse};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{path::BaseDirectory, AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};

/// One screenful of any kind of content (verse, song verse, announcement). Mirrored in ui/src/types.ts.
#[derive(Clone, Serialize, Deserialize)]
struct Slide {
    text: String,
    caption: String, // e.g. "John 3:16" or a song title; may be empty
}

/// What the outputs show: the current slide, and the next one for the Stage window.
#[derive(Clone, Serialize, Deserialize)]
struct Live {
    slide: Slide,
    next: Option<Slide>,
}

/// Shared state. Mutex because Tauri commands may run on several threads at once.
struct AppState {
    bible: Mutex<Bible>,
    live: Mutex<Option<Live>>, // None = blank screen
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

/// Sets what is live and tells every window (Live and Stage listen for "live").
#[tauri::command]
fn go_live(live: Option<Live>, state: State<AppState>, app: AppHandle) -> Result<(), String> {
    *state.live.lock().unwrap() = live.clone();
    app.emit("live", live).map_err(|e| e.to_string())
}

/// The next (forward = true) or previous verse in Bible order; lets a live passage run past its last verse.
#[tauri::command]
fn adjacent(verse: Verse, forward: bool, state: State<AppState>) -> Result<Option<Verse>, String> {
    state.bible.lock().unwrap().adjacent(&verse, forward).map_err(|e| e.to_string())
}

/// Lets a freshly opened Live or Stage window catch up with the current state.
#[tauri::command]
fn get_live(state: State<AppState>) -> Option<Live> {
    state.live.lock().unwrap().clone()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let path = app.path().resolve("bibles/kjv.sqlite", BaseDirectory::Resource)?;
            let bible = Bible::open(&path)
                .map_err(|e| format!("cannot open {}: {e} (run scripts/build_kjv.py)", path.display()))?;
            app.manage(AppState { bible: Mutex::new(bible), live: Mutex::new(None) });

            // Outputs go fullscreen on the non-primary screens: Live on the first, Stage on the second.
            // Without a spare screen an output stays a normal window so it doesn't cover the operator.
            let primary = app.primary_monitor()?.map(|m| *m.position());
            let mut spare = app.available_monitors()?.into_iter().filter(|m| Some(*m.position()) != primary);
            for (label, title) in [("live", "Live"), ("stage", "Stage")] {
                let window = WebviewWindowBuilder::new(app, label, WebviewUrl::default()).title(title).build()?;
                if let Some(monitor) = spare.next() {
                    window.set_position(*monitor.position())?;
                    window.set_fullscreen(true)?;
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![search, go_live, get_live, adjacent])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
