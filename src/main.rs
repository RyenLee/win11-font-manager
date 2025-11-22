mod app;
mod config;
mod domain;
mod state;
mod ui;
mod use_case;
mod utils;

use crate::app::FontManagerApp;

fn main() -> iced::Result {
    FontManagerApp::run()
}
