use std::{io, net::*, sync::Mutex, thread, time::Duration};

static LAPTOP: Mutex<Option<SocketAddr>> = Mutex::new(None);

fn search() -> Option<SocketAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.set_broadcast(true).ok()?;
    socket.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    socket.send_to(b"MYDECK?", "255.255.255.255:8788").ok()?;
    let mut buf = [0u8; 16];
    let (n, from) = socket.recv_from(&mut buf).ok()?;
    (&buf[..n] == b"MYDECK!").then(|| SocketAddr::new(from.ip(), 8787))
}

// Uses the last address, and searches again if it no longer answers
fn connect() -> Option<TcpStream> {
    let open = |a: SocketAddr| TcpStream::connect_timeout(&a, Duration::from_secs(1)).ok();
    let last = *LAPTOP.lock().unwrap();
    if let Some(stream) = last.and_then(open) { return Some(stream); }
    let found = search()?;
    *LAPTOP.lock().unwrap() = Some(found);
    open(found)
}

// The app always loads 127.0.0.1, so a new laptop IP keeps your PIN and photos
fn relay() {
    let Ok(listener) = TcpListener::bind("127.0.0.1:8787") else { return };
    for mut client in listener.incoming().flatten() {
        thread::spawn(move || {
            let Some(mut server) = connect() else { return };
            let _ = server.set_read_timeout(Some(Duration::from_secs(15)));
            let (Ok(mut from_app), Ok(mut to_server)) = (client.try_clone(), server.try_clone()) else { return };
            thread::spawn(move || {
                let _ = io::copy(&mut from_app, &mut to_server);
                let _ = to_server.shutdown(Shutdown::Write);
            });
            let _ = io::copy(&mut server, &mut client);
            let _ = client.shutdown(Shutdown::Both);
        });
    }
}

#[tauri::command]
async fn find(ip: String) -> bool {
    if let Some(typed) = (ip.trim(), 8787u16).to_socket_addrs().ok().and_then(|mut a| a.next()) {
        if !ip.trim().is_empty() { *LAPTOP.lock().unwrap() = Some(typed); }
    }
    connect().is_some()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    thread::spawn(relay);
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![find])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
