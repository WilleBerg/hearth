mod app;
mod apps;
mod config;
// mod plex; // reserved for a future milestone (Plex integration); intentionally unused in v1
mod platform;
mod ui;

use app::Hub;
use log::info;

pub fn main() -> iced::Result {
    let fullscreen = std::env::var("FULLSCREEN")
        .unwrap_or_else(|_| "true".to_string())
        .parse::<bool>()
        .unwrap_or_default();
    env_logger::init();
    info!("FULLSCREEN {fullscreen}");
    iced::application(Hub::new, Hub::update, Hub::view)
        .title("Hearth")
        .subscription(Hub::subscription)
        .window(iced::window::Settings {
            fullscreen,
            ..Default::default()
        })
        .run()
}
