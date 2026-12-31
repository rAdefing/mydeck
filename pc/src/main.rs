#![windows_subsystem = "windows"]
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use serde_json::Value;
use std::{fs, io::Read};
use tiny_http::{Header, Method, Response, Server};

const PAGE: &str = include_str!("index.html");

fn run(button: &Value) -> Result<(), String> {
    let value = button["value"].as_str().unwrap_or("");
    let action = button["action"].as_str().unwrap_or("");
    if action == "open" {
        use std::os::windows::process::CommandExt;
        let target = value.trim().trim_matches('"');
        return std::process::Command::new("cmd")
            .raw_arg(format!("/C start \"\" \"{target}\""))
            .creation_flags(0x08000000) // no console flash
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string());
    }
    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;
    let mut send = |key, direction| enigo.key(key, direction).map_err(|e| e.to_string());

    if action == "micmute" {
        send(Key::Control, Direction::Press)?;
        send(Key::Shift, Direction::Press)?;
        send(Key::F9, Direction::Click)?;
        send(Key::Shift, Direction::Release)?;
        return send(Key::Control, Direction::Release);
    }
    let key = match action {
        "play" => Key::MediaPlayPause,
        "next" => Key::MediaNextTrack,
        "prev" => Key::MediaPrevTrack,
        "volup" => Key::VolumeUp,
        "voldown" => Key::VolumeDown,
        "mute" => Key::VolumeMute,
        _ => return Err("This button has no action".into()),
    };
    send(key, Direction::Click)
}

fn main() {
    let pin = std::env::args().nth(1).expect("Start with a PIN: cargo run --release -- 4821");
    let server = Server::http("0.0.0.0:8787").expect("Port 8787 is busy");

    std::thread::spawn(|| {
        let socket = std::net::UdpSocket::bind("0.0.0.0:8788").expect("Port 8788 is busy");
        let mut buf = [0u8; 16];
        while let Ok((n, from)) = socket.recv_from(&mut buf) {
            if &buf[..n] == b"MYDECK?" {
                let _ = socket.send_to(b"MYDECK!", from);
            }
        }
    });
    println!("MyDeck is running on port 8787");

    for mut req in server.incoming_requests() {
        let url = req.url().to_string();
        if url == "/" {
            let html = Header::from_bytes("Content-Type", "text/html; charset=utf-8").unwrap();
            let _ = req.respond(Response::from_string(PAGE).with_header(html));
            continue;
        }
        let allowed = req.headers().iter().any(|h| h.field.equiv("X-Pin") && h.value.as_str() == pin);
        if !allowed {
            let _ = req.respond(Response::from_string("Wrong PIN").with_status_code(401));
            continue;
        }
        let mut body = String::new();
        let _ = req.as_reader().take(20_000_000).read_to_string(&mut body);
        let saved = || fs::read_to_string("deck.json").unwrap_or_else(|_| "null".into());

        let result: Result<String, String> = match (req.method(), url.as_str()) {
            (Method::Get, "/config") => Ok(saved()),
            (Method::Post, "/config") => serde_json::from_str::<Value>(&body)
                .map_err(|e| e.to_string())
                .and_then(|_| fs::write("deck.json", &body).map_err(|e| e.to_string()))
                .map(|_| "Saved".into()),
            (Method::Post, "/press") => {
                let config: Value = serde_json::from_str(&saved()).unwrap_or_default();
                let index = body.trim().parse::<usize>().unwrap_or(usize::MAX);
                run(&config["buttons"][index]).map(|_| "Done".into())
            }
            _ => Err("Not found".into()),
        };
        let response = match result {
            Ok(text) => Response::from_string(text),
            Err(text) => Response::from_string(text).with_status_code(400),
        };
        let _ = req.respond(response);
    }
}