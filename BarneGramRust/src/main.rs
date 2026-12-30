#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod config;
mod demo;
mod model;
mod telegram;
mod ui;
mod vault;

use app::App;
use config::Preferences;
use iced::{Size, window};

const LOGO: &[u8] = include_bytes!("../assets/app.png");

fn icon() -> Option<window::Icon> {
    let image = image::load_from_memory(LOGO)
        .ok()?
        .thumbnail(64, 64)
        .to_rgba8();
    window::icon::from_rgba(image.into_raw(), 64, 64).ok()
}

fn main() -> iced::Result {
    let mut demo = false;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--demo" => demo = true,
            "-V" | "--version" => {
                println!("BarneGram Rust v{}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            _ => {
                println!(
                    "barnegram [--demo] [--version]\n  --demo    Start with offline sample data"
                );
                return Ok(());
            }
        }
    }
    iced::application(
        move || App::new(Preferences::load(), demo),
        App::update,
        ui::view,
    )
    .title(concat!("BarneGram Rust v", env!("CARGO_PKG_VERSION")))
    .window(window::Settings {
        size: Size::new(1110.0, 740.0),
        min_size: Some(Size::new(380.0, 600.0)),
        icon: icon(),
        ..Default::default()
    })
    .theme(ui::theme)
    .subscription(App::subscription)
    .run()
}
