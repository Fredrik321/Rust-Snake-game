// Crates
use iced::{Application, Settings};
// Modules
mod game_canvas;
mod shared; 
mod application;
mod single_player;
mod two_player;

use shared::Direction;
use application::SnakeApp;
use single_player::SinglePlayer;
use two_player::TwoPlayer;
pub fn main() -> iced::Result {
    SnakeApp::run(Settings::default())
}



