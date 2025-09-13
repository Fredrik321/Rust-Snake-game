use rand::Rng;
use crate::Direction;
use crate::shared::{Snake,GameMode};

 // Contains the two players snakes and the games apple
pub struct TwoPlayer {
    apple: (i32, i32),
    player_one:Snake,
    player_two:Snake, 
}

impl TwoPlayer {
   /// constructs and returns a new instance of the SingePlayer struct
   /// Setting up some values for its attributes 
    pub fn new() -> Self{
        Self{
            apple: (10,10),
            player_one: Snake { body: (vec![(2, 2), (2, 3), (2, 4)]),new_head:(2,2), direction: (1,0), last_direction: (1,0), score: (0), is_alive: (true) },
            player_two: Snake { body: (vec![(18, 16), (18, 17), (18, 18)]),new_head:(18,2), direction: (-1,0), last_direction: (-1,0), score: (0), is_alive: (true) },
        }
    }   
}

impl GameMode for TwoPlayer {
    /// Handles the collision logic for when the snake eats the apple. Exactly the same as singleplayer, but repeated for each player
    fn apple_collison(&mut self) {
        if self.player_one.is_alive {
            if self.player_one.new_head == self.apple {
                self.player_one.score += 1;
                self.apple = self.spawn_apple();
            } else {
                self.player_one.body.pop();
            }
        }
        if self.player_two.is_alive {
            if self.player_two.new_head == self.apple {
                self.player_two.score += 1;
                self.apple = self.spawn_apple();
            } else {
                self.player_two.body.pop();
            }
        }
    }
    /// Changes the direction of the specified player based on the input direction, 
    ///  while also ensuring that the player cannot reverse direction.
    fn change_direction(&mut self, dir: Direction, is_player_one: bool) {
        let player = if is_player_one { &mut self.player_one } else { &mut self.player_two };
        // Checks if the direction is valid or not
        let new_dir = match dir {
            Direction::Up if player.last_direction != (0, 1) => Some((0, -1)),
            Direction::Down if player.last_direction != (0, -1) => Some((0, 1)),
            Direction::Left if player.last_direction != (1, 0) => Some((-1, 0)),
            Direction::Right if player.last_direction != (-1, 0) => Some((1, 0)),
            _ => None,
        };
        // Does the actual update to the direction
        if let Some(valid_dir) = new_dir {
            player.direction = valid_dir;
        }
    }
    /// Checks if the game is over and returning true if thats the case 
    fn game_over(&mut self) -> bool {
        !self.player_one.is_alive && !self.player_two.is_alive
    }
    /// Getter function for acquiring the apples position 
    fn get_apple(&self) -> &(i32, i32) {
        &self.apple
    }
    /// Getter for player scores in the game
    fn get_score(&self) -> (&i32, &i32) {
        (&self.player_one.score, &self.player_two.score)
    }
    /// Getter for the two snakes bodies
    fn get_snakes(&self) -> Vec<&Vec<(i32, i32)>> {
        vec![&self.player_one.body, &self.player_two.body]
    }
    /// Advances the game state by moving both players' snakes and checking for collisions.
    fn move_snake(&mut self) {
        // Checks if any players collide with each other
        if self.player_one.body.contains(&self.player_two.new_head) {
            self.player_two.is_alive = false;
        } 
        if self.player_two.body.contains(&self.player_one.new_head) {
            self.player_one.is_alive = false;
        }
        // Loops over the two players
        for i in 0..2 {
            let player = if i == 0 {
                &mut self.player_one
            } else {
                &mut self.player_two
            };
            player.last_direction = player.direction;

            if player.new_head.0 < 0 || player.new_head.0 >= 20 || player.new_head.1 < 0 || player.new_head.1 >= 20 || player.body.contains(&player.new_head) {
                player.is_alive = false;
            } else {
                if player.is_alive {
                    player.body.insert(0, player.new_head);
                }
            }
        }
        // special case where the snakes headbutt eacthother
        if self.player_one.new_head == self.player_two.new_head {
            self.player_one.is_alive = false;
            self.player_two.is_alive = false;
        }
    }
    /// Sets the new head position for the two snakes
   fn set_new_head(&mut self) {
        let (mut head_x, mut head_y) = self.player_one.body[0];
        self.player_one.new_head = (head_x + self.player_one.direction.0, head_y + self.player_one.direction.1);
        (head_x, head_y) = self.player_two.body[0];
        self.player_two.new_head = (head_x + self.player_two.direction.0, head_y + self.player_two.direction.1);
    }
     /// Spawns a new apple at a random position on the game grid, ensuring it does not 
    /// overlap with the either players snake
       fn spawn_apple(&self) -> (i32, i32) {
        let mut rng = rand::thread_rng();
        loop {
            let x = rng.gen_range(0..20);
            let y = rng.gen_range(0..20);
            if !self.player_one.body.contains(&(x, y)) && !self.player_two.body.contains(&(x, y)) {
                return (x, y);
            }
        }
    }
}
