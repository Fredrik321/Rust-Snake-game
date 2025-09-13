use rand::Rng;
use crate::Direction;
use crate::shared::{Snake,GameMode};
/// keep track of the single snake and the games apple
pub struct SinglePlayer {
    apple: (i32, i32),
    player:Snake,
}

impl SinglePlayer {
   /// constructs and returns a new instance of the SingePlayer struct
   /// Setting up some values for its attributes 
   pub fn new() -> Self{
        Self{
            apple: (5, 5),
            player: Snake { body: (vec![(10, 10), (10, 9), (10, 8)]),new_head:(10,10), direction: (1,0), last_direction: (1,0), score: (0), is_alive: (true) },
        }
    }
}
/// Here is all the GameMode function imeplemented for singeplayer 
impl GameMode for SinglePlayer {
    /// Handles the collision logic for when the snake eats the apple.
    fn apple_collison(&mut self) {
        // To avoid snake from moving after it dies in some cases
        if self.player.is_alive {
            if self.player.new_head == self.apple {
                self.player.score += 1;
                self.apple = self.spawn_apple();
            } else {
                self.player.body.pop();
            }
        }
    }
    /// Changes the direction of the player depending on received input, unless they try to go in reverse,
    /// whcih is not allowed
    fn change_direction(&mut self, dir: Direction, is_player_one: bool) {
        match dir {
            Direction::Up => if self.player.last_direction != (0, 1) {
                self.player.direction = (0, -1);
            }
            Direction::Down => if self.player.last_direction != (0, -1) {
                self.player.direction = (0, 1);
            }
            Direction::Left => if self.player.last_direction != (1, 0) {
                self.player.direction = (-1, 0);
            }
            Direction::Right => if self.player.last_direction != (-1, 0) {
                self.player.direction = (1, 0);
            }
        }
    }
    /// checkhs if the games has ended, returns true if thats the case
    fn game_over(&mut self) -> bool {
        !self.player.is_alive
    }
    /// Getter function for acquiring the apples position 
    fn get_apple(&self) -> &(i32, i32) {
        &self.apple
    }
    /// Getter for players score in the game
    fn get_score(&self) -> (&i32, &i32) {
        (&self.player.score, &-1)
    }
    /// Get the players snakes bodies
    fn get_snakes(&self) -> Vec<&Vec<(i32, i32)>> {
        vec![&self.player.body]
    }
    
    /// Moves the player's snake based on its current direction.
    fn move_snake(&mut self) {
        self.player.last_direction = self.player.direction;
        if self.player.new_head.0 < 0 || self.player.new_head.0 >= 20 || self.player.new_head.1 < 0 || self.player.new_head.1 >= 20 || self.player.body.contains(&self.player.new_head) {
            self.player.is_alive = false;
        } else {
            self.player.body.insert(0, self.player.new_head);
        }
    }
    /// Sets the new head position of the player's snake based on its current direction.
       fn set_new_head(&mut self) {
        let (head_x, head_y) = self.player.body[0];
        self.player.new_head = (head_x + self.player.direction.0, head_y + self.player.direction.1);
    }
    /// Spawns a new apple at a random position on the game grid, ensuring it does not overlap with the player's snake. 
    fn spawn_apple(&self) -> (i32, i32) {
        let mut rng = rand::thread_rng();
        loop {
            let x = rng.gen_range(0..20);
            let y = rng.gen_range(0..20);
            if !self.player.body.contains(&(x, y)) {
                return (x, y);
            }
        }
    }
}


