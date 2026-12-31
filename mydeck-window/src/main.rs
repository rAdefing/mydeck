#![windows_subsystem = "windows"]
use std::{fs, path::PathBuf, process::Command};
use tao::{dpi::LogicalSize, event::{Event, WindowEvent}, event_loop::{ControlFlow, EventLoop}, window::WindowBuilder};
use tao::{platform::windows::{IconExtWindows, WindowBuilderExtWindows}, window::Icon};
use wry::{WebViewBuilder, WebViewBuilderExtWindows};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from(std::env::var("LOCALAPPDATA")?).join("MyDeck");
    let pin = fs::read_to_string(dir.join("pin.txt"))?.trim().to_string();
    Command::new(dir.join("mydeck.exe")).arg(&pin).current_dir(&dir).spawn()?;
    let events = EventLoop::new();
    let window = WindowBuilder::new().with_title("MyDeck").with_window_icon(Icon::from_resource(1, None).ok()).with_taskbar_icon(Icon::from_resource(1, None).ok())
        .with_inner_size(LogicalSize::new(800.0, 500.0)).build(&events)?;
    let main_screen = events.primary_monitor().map(|m| m.position());
    if let Some(second) = events.available_monitors().find(|m| Some(m.position()) != main_screen) {
        window.set_outer_position(second.position());
        window.set_maximized(true);
    }
    let _view = WebViewBuilder::new()
        .with_additional_browser_args("--disable-gpu --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection")
        .with_url(format!("http://localhost:8787/#pin={pin}"))
        .build(&window)?;
    events.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
            *flow = ControlFlow::Exit;
        }
    })
}

