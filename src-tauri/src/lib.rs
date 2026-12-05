mod bible;
mod reference;

use bible::{Bible, Verse};
use std::sync::Mutex;
use tauri::{path::BaseDirectory, AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};

/// Shared state. Mutex because Tauri commands may run on several threads at once.
struct AppState {
    bible: Mutex<Bible>,
    live: Mutex<Option<Verse>>, // what the Live window shows; None = blank screen
}

/// A reference ("John 3:16") is looked up directly; anything else is a full-text search.
#[tauri::command]
fn search(query: String, state: State<AppState>) -> Result<Vec<Verse>, String> {
    let bible = state.bible.lock().unwrap();
    let result = match reference::parse(&query) {
        Some(r) => bible.passage(&r),
        None => bible.search(&query, 100),
    };
    result.map_err(|e| e.to_string())
}

/// Sets what is live and tells every window (the Live window listens for "live").
#[tauri::command]
fn go_live(verse: Option<Verse>, state: State<AppState>, app: AppHandle) -> Result<(), String> {
    *state.live.lock().unwrap() = verse.clone();
    app.emit("live", verse).map_err(|e| e.to_string())
}

/// Lets a freshly opened Live window catch up with the current state.
#[tauri::command]
fn get_live(state: State<AppState>) -> Option<Verse> {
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

            // Live output: fullscreen on the first non-primary monitor (the projector).
            let live = WebviewWindowBuilder::new(app, "live", WebviewUrl::default())
                .title("Live")
                .build()?;
            let primary = app.primary_monitor()?.map(|m| *m.position());
            let projector = app.available_monitors()?.into_iter().find(|m| Some(*m.position()) != primary);
            // With one screen, Live stays a normal window so it doesn't cover the operator.
            if let Some(monitor) = projector {
                live.set_position(*monitor.position())?;
                live.set_fullscreen(true)?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![search, go_live, get_live])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
