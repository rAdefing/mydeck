#![windows_subsystem = "windows"]
use enigo::{Axis, Button, Direction::*, Enigo, Key, Keyboard, Mouse, Settings};
use serde_json::Value;
use std::{fs, io::Read, os::windows::process::CommandExt};
use tiny_http::{Header, Method, Response, Server};

const PAGE: &str = include_str!("index.html");

fn key(name: &str) -> Option<Key> {
    Some(match name {
        "ctrl" => Key::Control, "shift" => Key::Shift, "alt" => Key::Alt, "win" => Key::Meta,
        "enter" => Key::Return, "tab" => Key::Tab, "esc" => Key::Escape, "space" => Key::Space,
        "backspace" => Key::Backspace, "delete" => Key::Delete,
        "up" => Key::UpArrow, "down" => Key::DownArrow, "left" => Key::LeftArrow, "right" => Key::RightArrow,
        "home" => Key::Home, "end" => Key::End, "pageup" => Key::PageUp, "pagedown" => Key::PageDown,
        "f1" => Key::F1, "f2" => Key::F2, "f3" => Key::F3, "f4" => Key::F4, "f5" => Key::F5, "f6" => Key::F6,
        "f7" => Key::F7, "f8" => Key::F8, "f9" => Key::F9, "f10" => Key::F10, "f11" => Key::F11, "f12" => Key::F12,
        "play" => Key::MediaPlayPause, "next" => Key::MediaNextTrack, "prev" => Key::MediaPrevTrack,
        "volup" => Key::VolumeUp, "voldown" => Key::VolumeDown, "mute" => Key::VolumeMute,
        c if c.chars().count() == 1 => Key::Unicode(c.chars().next()?),
        _ => return None,
    })
}

fn spotify(command: &str) -> windows::core::Result<bool> {
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager as Manager;
    for s in Manager::RequestAsync()?.get()?.GetSessions()? {
        if !s.SourceAppUserModelId()?.to_string().to_lowercase().contains("spotify") { continue; }
        let op = match command {
            "next" => s.TrySkipNextAsync()?,
            "prev" => s.TrySkipPreviousAsync()?,
            _ => s.TryTogglePlayPauseAsync()?,
        };
        op.get()?;
        return Ok(true);
    }
    Ok(false)
}

fn run(action: &Value) -> Result<(), String> {
    let value = action["v"].as_str().unwrap_or("").trim();
    if action["t"] == "spotify" {
        return match spotify(value) {
            Ok(true) => Ok(()),
            Ok(false) => Err("Open the Spotify app and play something first".into()),
            Err(e) => Err(e.to_string()),
        };
    }
    if value == "spotify:" {
        let desktop = std::path::PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("Spotify\\Spotify.exe");
        let mut launch = if desktop.exists() {
            std::process::Command::new(desktop)
        } else {
            let mut store = std::process::Command::new("explorer");
            store.arg("shell:AppsFolder\\SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify");
            store
        };
        return launch.spawn().map(|_| ()).map_err(|e| e.to_string());
    }
    if action["t"] == "open" {
        let target = value.trim_matches('"');
        return std::process::Command::new("cmd")
            .raw_arg(format!("/C start \"\" \"{target}\""))
            .creation_flags(0x08000000)
            .spawn().map(|_| ()).map_err(|e| e.to_string());
    }
    let text = |e: enigo::InputError| e.to_string();
    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;
    let lower = value.to_lowercase();
    match lower.as_str() {
        "mouse:left" => return enigo.button(Button::Left, Click).map_err(text),
        "mouse:right" => return enigo.button(Button::Right, Click).map_err(text),
        "mouse:middle" => return enigo.button(Button::Middle, Click).map_err(text),
        "mouse:scrollup" => return enigo.scroll(-3, Axis::Vertical).map_err(text),
        "mouse:scrolldown" => return enigo.scroll(3, Axis::Vertical).map_err(text),
        _ => {}
    }
    let keys: Option<Vec<Key>> = lower.split('+').map(|k| key(k.trim())).collect();
    let keys = keys.ok_or(format!("Unknown key in: {value}"))?;
    let (last, held) = keys.split_last().ok_or("No keys set")?;
    let pause = || std::thread::sleep(std::time::Duration::from_millis(50));
    for k in held { enigo.key(*k, Press).map_err(text)?; pause(); }
    let result = enigo.key(*last, Click).map_err(text);
    pause();
    for k in held.iter().rev() { let _ = enigo.key(*k, Release); }
    result
}

fn main() {
    if let Some(dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_owned())) {
        let _ = std::env::set_current_dir(dir);
    }
    let given = std::env::args().nth(1);
    let pin = given.clone()
        .or_else(|| fs::read_to_string("pin.txt").ok().map(|p| p.trim().to_string()))
        .unwrap_or_else(|| {
            use std::hash::{BuildHasher, Hasher};
            let n = std::collections::hash_map::RandomState::new().build_hasher().finish();
            (100000 + n % 900000).to_string()
        });
    let _ = fs::write("pin.txt", &pin);
    let server = Server::http("0.0.0.0:8787");
    let Ok(server) = server else { return }; // already running
    std::thread::spawn(|| {
        let socket = std::net::UdpSocket::bind("0.0.0.0:8788").expect("Port 8788 is busy");
        let mut buf = [0u8; 16];
        while let Ok((n, from)) = socket.recv_from(&mut buf) {
            if &buf[..n] == b"MYDECK?" { let _ = socket.send_to(b"MYDECK!", from); }
        }
    });

    for mut req in server.incoming_requests() {
        let url = req.url().to_string();
        if url == "/" {
            let html = Header::from_bytes("Content-Type", "text/html; charset=utf-8").unwrap();
            let _ = req.respond(Response::from_string(PAGE).with_header(html));
            continue;
        }
        if !req.headers().iter().any(|h| h.field.equiv("X-Pin") && h.value.as_str() == pin) {
            let _ = req.respond(Response::from_string("Wrong PIN").with_status_code(401));
            continue;
        }
        let mut body = String::new();
        let _ = req.as_reader().take(30_000_000).read_to_string(&mut body);
        let json = serde_json::from_str::<Value>(&body);
        let result: Result<String, String> = match (req.method(), url.as_str()) {
            (Method::Get, "/config") => Ok(fs::read_to_string("deck.json").unwrap_or_else(|_| "null".into())),
            (Method::Post, "/config") => json.map_err(|e| e.to_string())
                .and_then(|_| fs::write("deck.json", &body).map_err(|e| e.to_string()))
                .map(|_| "Saved".into()),
            (Method::Post, "/press") => json.map_err(|e| e.to_string())
                .and_then(|a| run(&a)).map(|_| "Done".into()),
            _ => Err("Not found".into()),
        };
        let response = match result {
            Ok(t) => Response::from_string(t),
            Err(t) => Response::from_string(t).with_status_code(400),
        };
        let _ = req.respond(response);
    }
}
