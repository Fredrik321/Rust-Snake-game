use iced::{Application, Command, Element, Length, Theme, time, Subscription};
use iced::widget::Canvas;

use iced::widget::{Column, Text}; 
use crate::{SinglePlayer, TwoPlayer}; 
use crate::game_canvas::GridCanvas;
use crate::shared::{Direction,GameType,GameMode};

pub struct SnakeApp {
    state: GameState,
    game: Box<dyn GameMode>,
    high_score: i32,
    game_type: GameType
}

#[derive(Debug)]
pub enum Message {
    Move(Direction, bool), 
    Restart,
    None,
    TimerTick,  
    StartOnePlayer,
    StartTwoPlayers,
}

#[derive(Debug, Clone)]
pub enum GameState {
    StartScreen,
    Playing,
    GameOver,
}

impl SnakeApp {
    /// Used to display game result, p2 is always -1 is singleplayer so only the corresponding message is displayed
   pub fn get_game_status(scores: (i32, i32)) -> String {
        let (p1, p2) = scores;
        if p2 == -1 {
            "Game Over! Press R to Restart".to_string()
        } else if p1 > p2 {
            "Player 1 Wins! Press R to Restart".to_string()
        } else if p2 > p1 {
            "Player 2 Wins! Press R to Restart".to_string()
        } else {
            "Draw! Press R to Restart".to_string()
        }
    }
}
impl Application for SnakeApp {
    type Message = Message;
    type Executor = iced::executor::Default;
    type Theme = Theme;
    type Flags = ();
    
    fn new(_flags: Self::Flags) -> (Self, Command<Self::Message>) {
        (
            Self {
                state: GameState::StartScreen,
                game:  Box::new(SinglePlayer::new()),
                high_score: 0,
                game_type: GameType::SinglePlayer
            },
            Command::none(),
        )
    }

    fn title(&self) -> String {
        "Snake Game".into()
    }

    fn theme(&self) -> Self::Theme {
        Theme::TokyoNightStorm
    }

    fn update(&mut self, message: Self::Message) -> Command<Self::Message> {
        match self.state {
            GameState::StartScreen => {
                match message {
                    Message::StartOnePlayer => {
                        self.state = GameState::Playing;
                        self.game = Box::new(SinglePlayer::new());
                        self.game_type = GameType::SinglePlayer
                    }
                    Message::StartTwoPlayers => {
                        self.state = GameState::Playing;
                        self.game = Box::new(TwoPlayer::new());
                        self.game_type = GameType::TwoPlayer
                    }
                    _ => {}
                }
            }
            GameState::Playing => {
                match message {
                    Message::Move(direction, is_player_one) => {
                        self.game.change_direction(direction, is_player_one);
                    },
                    Message::Restart => {
                        self.state = GameState::Playing;
                        self.game = match self.game_type {
                            GameType::SinglePlayer => Box::new(SinglePlayer::new()),
                            GameType::TwoPlayer =>   Box::new(TwoPlayer::new()),
                        };
                    }

                    Message::TimerTick => {
                            self.game.set_new_head();
                            self.game.move_snake();
                            self.game.apple_collison();
                            if self.game.game_over(){   
                                self.state = GameState::GameOver;
                            }
                            let (current_score,_ )= self.game.get_score();
                            if *current_score > self.high_score {
                                self.high_score = *current_score;
                            }   
                    }
                    _ => {}
                }
            }
            GameState::GameOver =>{
                match message {
                    Message::Restart => {
                        self.state = GameState::Playing;
                        self.game = match self.game_type {
                            GameType::SinglePlayer => Box::new(SinglePlayer::new()),
                            GameType::TwoPlayer => Box::new(TwoPlayer::new()),
                        };
                    }
                    _ => {}
                }
            }
        }
        Command::none()
    }
    
    fn subscription(&self) -> Subscription<Self::Message> {
        use iced::event::{self, Event};
        use iced::keyboard::{self, Key};
        let timer_subscription = time::every(std::time::Duration::from_millis(100))
            .map(|_| Message::TimerTick);

        // Listen for keypresses
        let keyboard_subscription = event::listen().map(|event| {
            if let Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) = event {
                match key.as_ref() {
                    // Arrow keys handling
                    Key::Named(keyboard::key::Named::ArrowUp)    => Message::Move(Direction::Up, false),
                    Key::Named(keyboard::key::Named::ArrowDown)  => Message::Move(Direction::Down, false),
                    Key::Named(keyboard::key::Named::ArrowLeft)  => Message::Move(Direction::Left, false),
                    Key::Named(keyboard::key::Named::ArrowRight) => Message::Move(Direction::Right, false),
                    
                    Key::Character(c) => match c {
                        "w" => Message::Move(Direction::Up, true),
                        "a" => Message::Move(Direction::Left, true),
                        "s" => Message::Move(Direction::Down, true),
                        "d" => Message::Move(Direction::Right, true),
                        "1" => Message::StartOnePlayer,
                        "2" => Message::StartTwoPlayers,
                        "r" => Message::Restart,
                        _ => Message::None,
                    }
                    _ => Message::None
                    // unsupported keys give no action
                }
            } else {
                Message::None // If it's not a keyboard event, no action
            }
        });
        // Use Subscription::batch to combine the timer and keyboard subscriptions
        Subscription::batch(vec![
            timer_subscription,
            keyboard_subscription,
        ])
    }

    fn view(&self) -> Element<'_, Self::Message> {
        match self.state {
            GameState::StartScreen => {
                Column::new()
                    .push(Text::new("Snake Game").size(50))
                    .push(Text::new("Press 1: One Player Mode").size(30))
                    .push(Text::new("Press 2: Two Players Mode").size(30))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .spacing(20) // space between options
                    .padding(50) // optional padding
                    .into()
            }
            
            GameState::Playing | GameState::GameOver => {
                let canvas = Canvas::new(GridCanvas {
                    snakes: self.game.get_snakes(),
                    apple: *self.game.get_apple(),
                })         
                .width(Length::Fill)
                .height(Length::Fill);
                    
                let (p1 ,p2) = self.game.get_score();
                let status = SnakeApp::get_game_status((*p1,*p2));
                let game_over_text = match self.state {
                    GameState::GameOver => Text::new(status)
                        .size(30)
                        .horizontal_alignment(iced::alignment::Horizontal::Center),
                    _ => Text::new(""), // placeholder to preserve layout
                };
                let mut score1 = Text::new(format!("Score: {}", p1)).size(30);
                let mut score2 = Text::new(format!("High Score: {}", self.high_score)).size(30);
                if self.game_type == GameType::TwoPlayer{
                    score1 = Text::new(format!("Player 1 Score: {}", p1)).size(30);
                    score2 = Text::new(format!("Player 2 Score: {}", p2)).size(30);
                }
                Column::new()
                    .push(score1)
                    .push(score2)
                    .push(game_over_text)
                    .push(canvas)
                    .spacing(20)
                    .padding(30)
                    .width(Length::Fill)
                    .into()
            }
        }
    }

}
