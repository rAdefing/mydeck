#![windows_subsystem = "windows"]
use std::{fs, path::PathBuf, process::Command};
use tao::{dpi::LogicalSize, event::{Event, WindowEvent}, event_loop::{ControlFlow, EventLoop}, window::WindowBuilder};
use tao::platform::windows::WindowExtWindows;
use wry::{WebViewBuilder, WebViewBuilderExtWindows};

use std::sync::{Arc, Mutex};
use windows_sys::Win32::{Foundation::POINT, UI::WindowsAndMessaging::*};

// Remembers where the pointer and focus were while they were away from the deck
fn watch(deck: isize, home: Arc<Mutex<(i32, i32, isize)>>) {
    std::thread::spawn(move || loop {
        unsafe {
            let mut now = POINT { x: 0, y: 0 };
            GetCursorPos(&mut now);
            if GetAncestor(WindowFromPoint(now), GA_ROOT) as isize != deck {
                let mut last = home.lock().unwrap();
                let app = GetForegroundWindow() as isize;
                *last = (now.x, now.y, if app == deck { last.2 } else { app });
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
    });
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from(std::env::var("LOCALAPPDATA")?).join("MyDeck");
    let pin = fs::read_to_string(dir.join("pin.txt"))?.trim().to_string();
    Command::new(dir.join("mydeck.exe")).arg(&pin).current_dir(&dir).spawn()?;
    let events = EventLoop::new();
    let window = WindowBuilder::new().with_title("MyDeck")
        .with_inner_size(LogicalSize::new(800.0, 500.0)).build(&events)?;
    let main_screen = events.primary_monitor().map(|m| m.position());
    if let Some(second) = events.available_monitors().find(|m| Some(m.position()) != main_screen) {
        window.set_outer_position(second.position());
        window.set_maximized(true);
    }
    let home = Arc::new(Mutex::new((0, 0, 0isize)));
    watch(window.hwnd() as isize, home.clone());
    let _view = WebViewBuilder::new()
        .with_additional_browser_args("--disable-gpu --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection")
        .with_url(format!("http://localhost:8787/#pin={pin}"))
        .with_ipc_handler(move |_| unsafe {
            let (x, y, app) = *home.lock().unwrap();
            if app != 0 {
                SetCursorPos(x, y);
                SetForegroundWindow(app as _);
            }
        })
        .build(&window)?;
    events.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
            *flow = ControlFlow::Exit;
        }
    })
}

