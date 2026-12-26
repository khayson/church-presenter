//! Keeps the church's work safe: a copy of every library each day, repair of a damaged one, and never two Celers on the same files.

use rusqlite::Connection;
use std::{fs, fs::File, path::{Path, PathBuf}};

const COPIES: usize = 10; // days that are kept

/// Looks after one library when the app starts. A healthy one is copied to backups/<name>, once a day. A damaged one is put aside,
/// never deleted, and the newest good copy takes its place; the answer is what to tell the operator.
pub fn look_after(folder: &Path, name: &str, called: &str) -> Result<Option<String>, String> {
    let file = folder.join(format!("{name}.sqlite"));
    let backups = folder.join("backups").join(name);
    let failed = |e: std::io::Error| format!("Celer can't use the folder {}: {e}", folder.display());
    fs::create_dir_all(&backups).map_err(failed)?;
    let copies = copies(&backups);

    // An empty file is what a power cut can leave behind.
    let empty = fs::metadata(&file).map_or(true, |m| m.len() == 0);
    if empty && copies.is_empty() {
        return Ok(None); // the very first start
    }
    if !empty && healthy(&file).map_err(|e| format!("Celer can't open {}: {e}", file.display()))? {
        // Without a new copy the old ones are still there, so a full disk doesn't stop the service.
        let _ = copy_today(&file, &backups);
        return Ok(None);
    }

    let conn = Connection::open_in_memory().map_err(|e| e.to_string())?;
    let now: String = conn.query_row("SELECT strftime('%Y-%m-%d %H.%M.%S', 'now', 'localtime')", [], |r| r.get(0)).map_err(|e| e.to_string())?;
    // SQLite's unfinished work (-journal) belongs to the damaged file and would spoil the good copy.
    for end in ["", "-journal", "-wal", "-shm"] {
        let from = folder.join(format!("{name}.sqlite{end}"));
        if from.exists() {
            fs::rename(&from, folder.join(format!("{name} damaged {now}.sqlite{end}"))).map_err(failed)?;
        }
    }
    let good = copies.iter().rev().find(|c| healthy(c).unwrap_or(false));
    let Some(good) = good else {
        return Ok(Some(format!("{called} could not be read, and there was no copy yet, so the list starts empty. The damaged file is kept in {}.", folder.display())));
    };
    let half = folder.join(format!("{name}.restoring"));
    fs::copy(good, &half).and_then(|_| fs::rename(&half, &file)).map_err(failed)?;
    let day = good.file_stem().unwrap_or_default().to_string_lossy();
    Ok(Some(format!("{called} could not be read, so Celer put back the copy of {day}. Look at what you changed since then.")))
}

/// False when the file is damaged. Other trouble, such as no permission, is an error: then nothing may be put aside.
fn healthy(file: &Path) -> rusqlite::Result<bool> {
    let answer = Connection::open(file).and_then(|c| c.query_row("PRAGMA quick_check(1)", [], |r| r.get::<_, String>(0)));
    match answer {
        Ok(text) => Ok(text == "ok"),
        Err(e) if matches!(e.sqlite_error_code(), Some(rusqlite::ErrorCode::NotADatabase | rusqlite::ErrorCode::DatabaseCorrupt)) => Ok(false),
        Err(e) => Err(e),
    }
}

/// The copies, oldest first: their names are dates.
fn copies(backups: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = fs::read_dir(backups).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "sqlite")).collect();
    all.sort();
    all
}

fn copy_today(file: &Path, backups: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let conn = Connection::open(file)?;
    let day: String = conn.query_row("SELECT date('now', 'localtime')", [], |r| r.get(0))?;
    let today = backups.join(format!("{day}.sqlite"));
    if today.exists() {
        return Ok(());
    }
    let half = backups.join("unfinished");
    let _ = fs::remove_file(&half); // left by a crash
    conn.execute("VACUUM INTO ?1", [half.to_string_lossy()])?; // a whole copy, even while the library is in use
    fs::rename(&half, &today)?;
    let all = copies(backups);
    for old in &all[..all.len().saturating_sub(COPIES)] {
        fs::remove_file(old)?;
    }
    Ok(())
}

/// Takes the folder for this Celer. None: another one has it. Windows lets go of it when the program ends, also after a crash.
pub fn take(folder: &Path) -> std::io::Result<Option<File>> {
    let lock = File::create(folder.join("in use"))?;
    match lock.try_lock() {
        Ok(()) => Ok(Some(lock)),
        Err(fs::TryLockError::WouldBlock) => Ok(None),
        Err(fs::TryLockError::Error(e)) => Err(e),
    }
}

// Four functions of Windows itself, for when there is no window of ours yet.
#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(owner: isize, text: *const u16, title: *const u16, kind: u32) -> i32;
    fn FindWindowW(class: *const u16, title: *const u16) -> isize;
    fn IsIconic(window: isize) -> i32;
    fn ShowWindow(window: isize, how: i32) -> i32;
    fn SetForegroundWindow(window: isize) -> i32;
}

/// Text the way Windows wants it: UTF-16 with a zero at the end.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// Says why the app can't open, in a plain Windows message.
pub fn tell(text: &str) {
    // SAFETY: both texts end with a zero and live until the message is closed.
    unsafe { MessageBoxW(0, wide(text).as_ptr(), wide("Celer").as_ptr(), 0x10) }; // 0x10: the error sign
}

/// Brings the Celer that is already open to the front. False when it has no window.
pub fn show_open_one() -> bool {
    // SAFETY: the texts end with a zero, and Windows checks the window number itself.
    unsafe {
        let window = FindWindowW(wide("Tauri Window").as_ptr(), wide("Celer").as_ptr());
        if window != 0 && IsIconic(window) != 0 {
            ShowWindow(window, 9); // 9: back to how it was before it was minimised
        }
        window != 0 && SetForegroundWindow(window) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::songs::{Song, Songs};

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("celer-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }
    fn titles(file: &Path) -> Vec<String> {
        Songs::open(file).unwrap().list("").unwrap().into_iter().map(|s| s.title).collect()
    }
    fn add(file: &Path, title: &str) {
        Songs::open(file).unwrap().save(&Song { id: 0, title: title.into(), lyrics: "x".into(), theme: None }).unwrap();
    }

    #[test]
    fn a_damaged_library_comes_back_from_its_copy() {
        let folder = folder("damaged");
        let file = folder.join("songs.sqlite");
        assert_eq!(look_after(&folder, "songs", "Your songs").unwrap(), None, "first start");
        add(&file, "Amazing Grace");
        assert_eq!(look_after(&folder, "songs", "Your songs").unwrap(), None);
        // Rubbish, a file cut short, an empty file, and one that is gone.
        let whole = fs::read(&file).unwrap();
        for damage in [Some(vec![7u8; 9000]), Some(whole[..whole.len() / 2].to_vec()), Some(vec![]), None] {
            match damage {
                Some(bytes) => fs::write(&file, bytes).unwrap(),
                None => fs::remove_file(&file).unwrap(),
            }
            assert!(look_after(&folder, "songs", "Your songs").unwrap().unwrap().contains("put back the copy"));
            assert_eq!(titles(&file), ["Amazing Grace"]);
        }
        let aside = fs::read_dir(&folder).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().contains("damaged")).count();
        assert!(aside > 0, "the damaged file is kept");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_damaged_library_without_a_copy_starts_empty() {
        let folder = folder("no-copy");
        fs::write(folder.join("songs.sqlite"), [7u8; 9000]).unwrap();
        assert!(look_after(&folder, "songs", "Your songs").unwrap().unwrap().contains("starts empty"));
        assert!(titles(&folder.join("songs.sqlite")).is_empty());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn keeps_the_last_days_only() {
        let folder = folder("days");
        add(&folder.join("songs.sqlite"), "Agnus Dei");
        let backups = folder.join("backups/songs");
        fs::create_dir_all(&backups).unwrap();
        for day in 10..25 {
            fs::write(backups.join(format!("2020-01-{day}.sqlite")), "old").unwrap();
        }
        look_after(&folder, "songs", "Your songs").unwrap();
        let left = copies(&backups);
        assert_eq!(left.len(), COPIES);
        assert_eq!(titles(left.last().unwrap()), ["Agnus Dei"], "today's");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn only_one_celer_has_the_folder() {
        let folder = folder("lock");
        let first = take(&folder).unwrap();
        assert!(first.is_some() && take(&folder).unwrap().is_none());
        drop(first);
        assert!(take(&folder).unwrap().is_some());
        fs::remove_dir_all(folder).unwrap();
    }
}
