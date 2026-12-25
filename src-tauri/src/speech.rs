//! Runs whisper.cpp's server on this computer and sends it what the microphone heard. Nothing leaves the computer.
//! The files come from scripts/get_speech.py.

use std::net::{TcpListener, TcpStream};
use std::os::windows::{io::AsRawHandle, process::CommandExt};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use win32job::{ExtendedLimitInfo, Job};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Tells the engine what to expect. No verse numbers here: it copied "Psalm 23" from an earlier version into real sermons.
const HINT: &str = "A sermon in English. Books such as 1 Corinthians, Habakkuk and Philippians are read by chapter and verse.";

pub struct Speech {
    server: Child,
    pub port: u16,
    _job: Job, // Windows ends the server when this closes, so it can't outlive the app, even after a crash
}

impl Speech {
    /// Starts the server and waits until the model is loaded.
    pub fn start(folder: &Path) -> Result<Speech, String> {
        if !folder.join("whisper-server.exe").exists() {
            return Err("The speech files are not on this computer yet. Run: python scripts/get_speech.py".into());
        }
        let failed = |e: &dyn std::fmt::Display| format!("Could not start the speech engine: {e}");
        // Port 0 asks Windows for any free port; the listener is closed again at the end of the line.
        let port = TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).map_err(|e| failed(&e))?.port();
        let job = Job::create_with_limit_info(ExtendedLimitInfo::new().limit_kill_on_job_close()).map_err(|e| failed(&e))?;
        let server = Command::new(folder.join("whisper-server.exe"))
            .current_dir(folder)
            .args(["--host", "127.0.0.1", "--port", &port.to_string(), "--language", "en"])
            .args(["--model", "whisper.bin", "--vad", "--vad-model", "silence.bin"])
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn().map_err(|e| failed(&e))?;
        // From here on, returning early drops `speech`, which stops the server.
        let mut speech = Speech { server, port, _job: job };
        speech._job.assign_process(speech.server.as_raw_handle() as isize).map_err(|e| failed(&e))?;

        let started = Instant::now();
        while TcpStream::connect(("127.0.0.1", port)).is_err() {
            if let Ok(Some(status)) = speech.server.try_wait() {
                return Err(failed(&status));
            }
            if started.elapsed() > Duration::from_secs(90) {
                return Err(failed(&"it took too long to load"));
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Ok(speech)
    }
}

impl Drop for Speech {
    fn drop(&mut self) {
        let _ = self.server.kill(); // frees the graphics card's memory
        let _ = self.server.wait();
    }
}

/// The words in a WAV recording (16 kHz, one channel).
pub async fn transcribe(port: u16, wav: Vec<u8>) -> Result<String, reqwest::Error> {
    let form = reqwest::multipart::Form::new()
        .part("file", reqwest::multipart::Part::bytes(wav).file_name("speech.wav"))
        .text("response_format", "text")
        .text("prompt", HINT)
        // Look at 15 seconds instead of 30: twice as fast, and phrases are never longer than 10 (listen.ts).
        .text("audio_ctx", "768")
        // Without this the engine tries unclear words again up to five times, which froze it for 4 to 7 seconds.
        .text("temperature_inc", "0");
    let reply = reqwest::Client::builder().no_proxy().timeout(Duration::from_secs(60)).build()?
        .post(format!("http://127.0.0.1:{port}/inference")).multipart(form).send().await?
        .error_for_status()?;
    Ok(only_speech(&reply.text().await?))
}

/// Drops the engine's notes about sounds, like "[MUSIC]" and "(applause)", and joins the lines.
fn only_speech(text: &str) -> String {
    let mut depth = 0;
    let mut spoken = String::new();
    for c in text.chars() {
        match c {
            '[' | '(' => depth += 1,
            ']' | ')' => depth = (depth - 1).max(0),
            _ if depth == 0 => spoken.push(c),
            _ => {}
        }
    }
    spoken.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_what_was_said() {
        assert_eq!(only_speech(" [MUSIC]\n"), "");
        assert_eq!(only_speech(" Praise the Lord.\n (applause) Amen.\n"), "Praise the Lord. Amen.");
    }

    #[test]
    fn says_what_to_do_without_the_files() {
        let error = Speech::start(Path::new("no such folder")).err().unwrap();
        assert!(error.contains("get_speech.py"), "{error}");
    }
}
