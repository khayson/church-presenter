//! The phone remote: a very small web server for phones on the church's own Wi-Fi. It runs only while the operator has turned it on.
//! A phone gets the page (phone.html), what is on the screen and what comes next, and can press Next, Back and Black.
//! Every question after the page itself must carry the key from the code on the operator's screen.

use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Read, Write},
    net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket},
    sync::{atomic::{AtomicBool, AtomicUsize, Ordering}, Arc, Condvar, Mutex},
    time::{Duration, Instant},
};

const PAGE: &str = include_str!("phone.html");
const PORT: u16 = 7373; // the same every time, so that Windows asks about it only once
const PATIENCE: Duration = Duration::from_secs(10); // how long a phone waits for news before it asks again
const MOST: usize = 60; // questions at the same time; a phone has one or two
pub const ACTIONS: [&str; 3] = ["next", "back", "black"];

struct Shared {
    key: String,
    on: AtomicBool,
    busy: AtomicUsize,
    screen: Mutex<(u64, String)>, // what is shown, as JSON, and a number that goes up with every change
    changed: Condvar,
    pressed: Mutex<Option<(u64, Instant)>>, // the last press: for which screen, and when
    phones: Mutex<HashMap<String, Instant>>, // when each phone last asked
    press: Box<dyn Fn(&str) + Send + Sync>,
}

pub struct Remote {
    shared: Arc<Shared>, // Arc: shared with the threads that answer the phones
    port: u16,
}

impl Remote {
    /// Starts listening. `press` is called with one of ACTIONS when a phone presses a button.
    pub fn start(at: IpAddr, key: String, press: impl Fn(&str) + Send + Sync + 'static) -> Result<Remote, String> {
        if key.len() < 8 {
            return Err("The key for the phones is too short.".into());
        }
        let listener = TcpListener::bind((at, PORT)).or_else(|_| TcpListener::bind((at, 0))) // 0: any free one
            .map_err(|e| format!("The phone remote could not start: {e}"))?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        let shared = Arc::new(Shared {
            key, on: AtomicBool::new(true), busy: AtomicUsize::new(0), screen: Mutex::new((1, "{}".into())),
            changed: Condvar::new(), pressed: Mutex::new(None), phones: Mutex::default(), press: Box::new(press),
        });
        let mine = shared.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if !mine.on.load(Ordering::Relaxed) {
                    break; // and the listener closes
                }
                if mine.busy.fetch_add(1, Ordering::Relaxed) >= MOST {
                    mine.busy.fetch_sub(1, Ordering::Relaxed);
                    continue; // dropped: a phone asks again by itself
                }
                let mine = mine.clone();
                std::thread::spawn(move || {
                    let _ = mine.answer(stream); // a phone that went away is no problem
                    mine.busy.fetch_sub(1, Ordering::Relaxed);
                });
            }
        });
        Ok(Remote { shared, port })
    }

    /// Tells the phones what is on the screen now.
    pub fn update(&self, screen: String) {
        let mut now = self.shared.screen.lock().unwrap();
        if now.1 != screen {
            *now = (now.0 + 1, screen);
            self.shared.changed.notify_all();
        }
    }

    pub fn phones(&self) -> usize {
        let mut phones = self.shared.phones.lock().unwrap();
        phones.retain(|_, seen| seen.elapsed() < PATIENCE + Duration::from_secs(5));
        phones.len()
    }

    /// Where a phone finds this computer, the likeliest first.
    pub fn addresses(&self) -> Vec<String> {
        addresses().into_iter().map(|ip| format!("http://{ip}:{}/#{}", self.port, self.shared.key)).collect()
    }
}

impl Drop for Remote {
    fn drop(&mut self) {
        self.shared.on.store(false, Ordering::Relaxed);
        self.shared.changed.notify_all(); // phones that wait get their answer, and no other after it
        // The listener is asleep until somebody calls, so call it once.
        let _ = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], self.port)), Duration::from_millis(300));
    }
}

impl Shared {
    /// Answers one question: "GET /" (the page), "GET /state?n=4" (waits until there is something newer than 4) or
    /// "POST /do?n=4&what=next" (n: what the phone was looking at).
    fn answer(&self, mut stream: TcpStream) -> std::io::Result<()> {
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        let mut lines = BufReader::new(stream.try_clone()?.take(8192)).lines(); // no more than a browser sends
        let first = lines.next().transpose()?.unwrap_or_default();
        let (mut key, mut phone) = (String::new(), String::new());
        for line in lines {
            let line = line?;
            if line.is_empty() {
                break;
            }
            let Some((name, value)) = line.split_once(':') else { continue };
            match name.to_ascii_lowercase().as_str() {
                "x-key" => key = value.trim().to_string(),
                "x-phone" => phone = value.trim().chars().take(20).collect(),
                _ => {}
            }
        }
        let mut words = first.split(' ');
        let (method, target) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        let asked = |name: &str| query.split('&').filter_map(|p| p.split_once('=')).find(|p| p.0 == name).map_or("", |p| p.1);

        if (method, path) == ("GET", "/") {
            return send(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        }
        if !matches!((method, path), ("GET", "/state") | ("POST", "/do")) {
            return send(&mut stream, "404 Not Found", "text/plain", "");
        }
        // The key is in a header, which other web pages can't send here. A wrong one is answered slowly, against guessing.
        if key != self.key || !self.on.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(500));
            return send(&mut stream, "403 Forbidden", "text/plain", "");
        }
        {
            let mut phones = self.phones.lock().unwrap();
            if phones.len() < 200 || phones.contains_key(&phone) {
                phones.insert(phone, Instant::now());
            }
        }
        let seen: u64 = asked("n").parse().unwrap_or(0);
        if method == "POST" {
            let Some(what) = ACTIONS.iter().find(|a| **a == asked("what")) else {
                return send(&mut stream, "400 Bad Request", "text/plain", "");
            };
            // Somebody else was quicker: this press was meant for a slide that is gone. Otherwise two people would skip one.
            // Celer needs a moment to change the screen, so a second press for the same one also waits its turn.
            let mut last = self.pressed.lock().unwrap();
            let taken = last.is_some_and(|(n, when)| n == seen && when.elapsed() < Duration::from_secs(1));
            if taken || self.screen.lock().unwrap().0 != seen {
                drop(last);
                return send(&mut stream, "409 Conflict", "text/plain", "");
            }
            *last = Some((seen, Instant::now()));
            drop(last);
            (self.press)(what);
            return send(&mut stream, "200 OK", "text/plain", "");
        }
        let now = self.screen.lock().unwrap();
        let (now, _) = self.changed.wait_timeout_while(now, PATIENCE, |s| s.0 == seen && self.on.load(Ordering::Relaxed)).unwrap();
        let body = format!(r#"{{"n":{},"screen":{}}}"#, now.0, now.1);
        drop(now); // a slow phone must not hold up the others
        send(&mut stream, "200 OK", "application/json", &body)
    }
}

fn send(stream: &mut TcpStream, status: &str, kind: &str, body: &str) -> std::io::Result<()> {
    write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\
        X-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\n\
        Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; connect-src 'self'; img-src data:; frame-ancestors 'none'\r\n\r\n{body}", body.len())
}

/// The addresses of this computer on its networks.
fn addresses() -> Vec<IpAddr> {
    // Asking for a way to somewhere sends nothing; Windows then says which address it would use. The second is a phone
    // on this computer's own hotspot, for a church without a router.
    let way = |to: &str| UdpSocket::bind("0.0.0.0:0").and_then(|s| s.connect((to, 80)).and_then(|_| s.local_addr())).ok().map(|a| a.ip());
    let mut found: Vec<IpAddr> = ["8.8.8.8", "192.168.137.2"].into_iter().filter_map(way).collect();
    let name = std::env::var("COMPUTERNAME").unwrap_or_default();
    found.extend((name.as_str(), 0).to_socket_addrs().into_iter().flatten().map(|a| a.ip()));
    let mut all = Vec::new();
    for ip in found {
        // Only addresses inside a building: never one on the internet.
        if matches!(ip, IpAddr::V4(v4) if v4.is_private() && v4 != Ipv4Addr::UNSPECIFIED) && !all.contains(&ip) {
            all.push(ip);
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST); // this computer only, so Windows doesn't ask about the firewall

    fn ask(port: u16, first: &str, key: &str) -> String {
        let mut s = TcpStream::connect((HERE, port)).unwrap();
        write!(s, "{first} HTTP/1.1\r\nHost: x\r\nX-Key: {key}\r\nX-Phone: a\r\n\r\n").unwrap();
        let mut answer = String::new();
        s.read_to_string(&mut answer).unwrap();
        answer
    }

    #[test]
    fn a_phone_sees_the_screen_and_moves_it_once() {
        let pressed = Arc::new(Mutex::new(Vec::new()));
        let log = pressed.clone();
        let remote = Remote::start(HERE, "k7mq2xwp".into(), move |what| log.lock().unwrap().push(what.to_string())).unwrap();
        let port = remote.port;
        assert!(ask(port, "GET /", "").contains("<title>Celer</title>"));
        assert!(ask(port, "GET /state?n=0", "wrong").starts_with("HTTP/1.1 403"));
        assert!(ask(port, "POST /do?n=1&what=next", "").starts_with("HTTP/1.1 403"));
        remote.update(r#"{"now":"John 3:16"}"#.into());
        assert!(ask(port, "GET /state?n=0", "k7mq2xwp").ends_with(r#"{"n":2,"screen":{"now":"John 3:16"}}"#));
        assert_eq!(remote.phones(), 1);

        assert!(ask(port, "POST /do?n=2&what=next", "k7mq2xwp").starts_with("HTTP/1.1 200"));
        assert!(ask(port, "POST /do?n=2&what=next", "k7mq2xwp").starts_with("HTTP/1.1 409"), "two people at the same moment");
        assert!(ask(port, "POST /do?n=2&what=quit", "k7mq2xwp").starts_with("HTTP/1.1 400"));
        remote.update(r#"{"now":"John 3:17"}"#.into());
        assert!(ask(port, "POST /do?n=2&what=next", "k7mq2xwp").starts_with("HTTP/1.1 409"), "the second of two people");
        assert_eq!(*pressed.lock().unwrap(), ["next"]);
        assert!(ask(port, "GET /../songs.sqlite", "k7mq2xwp").starts_with("HTTP/1.1 404"));
        assert!(ask(port, "rubbish", "k7mq2xwp").starts_with("HTTP/1.1 404"));

        // A phone that waits hears of a change at once, and turning it off closes the door.
        let waiting = std::thread::spawn(move || (ask(port, "GET /state?n=3", "k7mq2xwp"), Instant::now()));
        std::thread::sleep(Duration::from_millis(200));
        let changed = Instant::now();
        remote.update(r#"{"now":"Romans 8:1"}"#.into());
        let (answer, heard) = waiting.join().unwrap();
        assert!(answer.contains("Romans 8:1") && heard - changed < Duration::from_secs(1));
        drop(remote);
        std::thread::sleep(Duration::from_millis(200));
        assert!(TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], port)), Duration::from_secs(3)).is_err());
    }
}
