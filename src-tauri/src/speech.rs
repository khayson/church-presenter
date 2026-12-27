//! Runs whisper.cpp's server on this computer and sends it what the microphone heard. Nothing leaves the computer.
//! The files come from scripts/get_speech.py.

use std::io::{BufRead, BufReader};
use std::net::{TcpListener, TcpStream};
use std::os::windows::{io::AsRawHandle, process::CommandExt};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{atomic::{AtomicBool, Ordering}, Arc};
use std::time::{Duration, Instant};
use win32job::{ExtendedLimitInfo, Job};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const BELOW_NORMAL_PRIORITY: u32 = 0x0000_4000;

/// Tells the engine what to expect. No verse numbers here: it copied "Psalm 23" from an earlier version into real sermons.
const HINT: &str = "A sermon in English. Books such as 1 Corinthians, Habakkuk and Philippians are read by chapter and verse.";

pub struct Speech {
    server: Child,
    pub port: u16,
    _job: Job, // Windows ends the server when this closes, so it can't outlive the app, even after a crash
}

impl Speech {
    /// Starts the engine on an NVIDIA graphics card if there is one that works, otherwise on the processor.
    pub fn start(folder: &Path) -> Result<Speech, String> {
        if !folder.join("whisper-server.exe").exists() {
            return Err("The speech files are not on this computer yet. Run: python scripts/get_speech.py".into());
        }
        // NVIDIA's driver puts this file in Windows. Without it there is no need to try the big model.
        let nvidia = std::env::var_os("SystemRoot").is_some_and(|w| Path::new(&w).join("System32/nvcuda.dll").exists());
        if nvidia && let Ok(speech) = Speech::run(folder, "whisper.bin", true) {
            return Ok(speech);
        }
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
        Speech::run(folder, processor_model(threads), false)
    }

    /// Starts the server with a model and waits until it is loaded. With `card`, it fails if the graphics card can't be used.
    fn run(folder: &Path, model: &str, card: bool) -> Result<Speech, String> {
        let failed = |e: &dyn std::fmt::Display| format!("Could not start the speech engine: {e}");
        // Port 0 asks Windows for any free port; the listener is closed again at the end of the line.
        let port = TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).map_err(|e| failed(&e))?.port();
        let job = Job::create_with_limit_info(ExtendedLimitInfo::new().limit_kill_on_job_close()).map_err(|e| failed(&e))?;
        let mut command = Command::new(folder.join("whisper-server.exe"));
        command
            .current_dir(folder)
            .args(["--host", "127.0.0.1", "--port", &port.to_string(), "--language", "en"])
            .args(["--model", model, "--vad", "--vad-model", "silence.bin"])
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped())
            .creation_flags(CREATE_NO_WINDOW);
        if !card {
            // Half the threads and a low priority: slides and videos come before listening.
            let threads = std::thread::available_parallelism().map_or(4, |n| n.get() / 2).clamp(2, 8);
            command.args(["--no-gpu", "--threads", &threads.to_string()]).creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY);
        }
        let mut server = command.spawn().map_err(|e| failed(&e))?;
        // The engine carries on without the card and only mentions it. Its messages must be read to the end, or it stops when they pile up.
        let no_card = Arc::new(AtomicBool::new(false)); // Arc: shared with the thread below
        let (messages, seen) = (server.stderr.take(), no_card.clone());
        std::thread::spawn(move || {
            for line in messages.into_iter().flat_map(|m| BufReader::new(m).split(b'\n')).map_while(Result::ok) {
                if String::from_utf8_lossy(&line).contains("no GPU found") {
                    seen.store(true, Ordering::Relaxed);
                }
            }
        });
        // From here on, returning early drops `speech`, which stops the server.
        let mut speech = Speech { server, port, _job: job };
        speech._job.assign_process(speech.server.as_raw_handle() as isize).map_err(|e| failed(&e))?;

        let started = Instant::now();
        let address = ([127, 0, 0, 1], port).into();
        // Windows takes two seconds to say that nobody answers yet, so ask in shorter turns.
        while TcpStream::connect_timeout(&address, Duration::from_millis(200)).is_err() {
            if let Ok(Some(status)) = speech.server.try_wait() {
                return Err(failed(&status));
            }
            if started.elapsed() > Duration::from_secs(90) {
                return Err(failed(&"it took too long to load"));
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        // The engine says this before it loads the model, so it is known by now.
        if card && no_card.load(Ordering::Relaxed) {
            return Err(failed(&"the graphics card can't be used"));
        }
        Ok(speech)
    }
}

/// The model for a computer without an NVIDIA card. Measured on 7-second phrases with 6 threads of a 2023 laptop:
/// small took 1.6 s with every word right, base 0.5 s with a few wrong, and the graphics card's model 8 s.
fn processor_model(threads: usize) -> &'static str {
    if threads >= 8 { "small.bin" } else { "base.bin" }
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
    said_once(&without_loop(&spoken.split_whitespace().collect::<Vec<_>>().join(" ")))
}

/// Six times the same three words or more is the engine stumbling, or a chant: "How can I see you? How can I see you?" stays once.
fn said_once(text: &str) -> String {
    const TIMES: usize = 6;
    let mut words: Vec<&str> = text.split(' ').collect();
    let plain = |w: &str| w.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
    let mut at = 0;
    while at < words.len() {
        for step in 3..=(words.len() - at) / TIMES {
            let mut end = at + step;
            while end < words.len() && plain(words[end]) == plain(words[end - step]) {
                end += 1;
            }
            // "Hallelujah" said twenty times is one word, not a sentence.
            let one_word = words[at..at + step].iter().all(|w| plain(w) == plain(words[at]));
            if end - at >= TIMES * step && !one_word {
                words.drain(at + step..end);
                break;
            }
        }
        at += 1;
    }
    words.join(" ")
}

/// With words it can't make out (or Twi), the engine sometimes says the same thing over and over until it is full.
/// Asked again it loops again or makes something up, so what repeats is dropped and only the words before it stay.
fn without_loop(text: &str) -> String {
    // More than anybody can say in the ten seconds of a phrase, so "Hallelujah, hallelujah, hallelujah" is never touched.
    const TOO_LONG: usize = 200;
    let letters: Vec<char> = text.chars().collect();
    // Is every letter the same as the one `step` places further on? Then the text repeats itself after `step` letters.
    for step in 1..=100 {
        let mut same = 0;
        for i in 0..letters.len().saturating_sub(step) {
            same = if letters[i] == letters[i + step] { same + 1 } else { 0 };
            if same + step >= TOO_LONG && same >= 2 * step {
                let start = i + 1 - same;
                // The loop can begin in the middle of a word; that half word goes too.
                let end = (0..=start).rev().find(|&at| letters[at] == ' ').unwrap_or(0);
                return letters[..end].iter().collect();
            }
        }
    }
    text.to_string()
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
    fn drops_what_the_engine_repeats_without_end() {
        let stuck = "\"The following is the following: ".repeat(31); // what a church really got
        assert_eq!(only_speech(&stuck), "");
        assert_eq!(only_speech(&format!("James 1 verse 3. {stuck}")), "James 1 verse 3.");
        assert_eq!(only_speech(&format!("Onyekyo khan{}", "ye".repeat(200))), "Onyekyo");
        assert_eq!(only_speech(&format!("I will read the {}", "book of the ".repeat(70))), "I will read");
        for real in ["Hallelujah, hallelujah, hallelujah, hallelujah, hallelujah, hallelujah. Holy, holy, holy is the Lord. Amen, amen, amen.",
                     "He is worthy, he is worthy, he is worthy, he is worthy, he is worthy to be praised. Yakobo ɛyɛ, ɛyɛ, ɛyɛ."] {
            assert_eq!(only_speech(real), real);
        }
    }

    #[test]
    fn keeps_a_sentence_that_was_stumbled_over_once() {
        let stumbled = format!("He was angry. {}The local church.", "How can I see you? ".repeat(8)); // from a real service
        assert_eq!(only_speech(&stumbled), "He was angry. How can I see you? The local church.");
        assert_eq!(only_speech(&"Hallelujah! ".repeat(14)), "Hallelujah! ".repeat(14).trim());
    }

    #[test]
    fn a_weak_processor_gets_the_quick_model() {
        assert_eq!((processor_model(4), processor_model(12)), ("base.bin", "small.bin"));
    }

    /// Needs the files from scripts/get_speech.py: cargo test -- --ignored
    #[test]
    #[ignore]
    fn does_not_use_the_big_model_without_a_card() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("speech");
        // Hides the card from the engine. unsafe: other threads could be reading the variables; no other test does.
        unsafe { std::env::set_var("CUDA_VISIBLE_DEVICES", "-1") };
        assert!(Speech::run(&folder, "whisper.bin", true).is_err());
        assert!(Speech::start(&folder).is_ok());
    }

    #[test]
    fn says_what_to_do_without_the_files() {
        let error = Speech::start(Path::new("no such folder")).err().unwrap();
        assert!(error.contains("get_speech.py"), "{error}");
    }
}
