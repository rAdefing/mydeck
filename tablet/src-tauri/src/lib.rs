use std::{net::UdpSocket, time::Duration};

#[tauri::command]
async fn discover() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.set_broadcast(true).ok()?;
    socket.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    socket.send_to(b"MYDECK?", "255.255.255.255:8788").ok()?;
    let mut buf = [0u8; 16];
    let (n, from) = socket.recv_from(&mut buf).ok()?;
    (&buf[..n] == b"MYDECK!").then(|| from.ip().to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![discover])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}