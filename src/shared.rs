//  This file contains any enums, structs or other things which are shared between multiple funtions



#[derive(Debug,Clone)]
/// Enum for possible direction the snake can move in
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}
 
#[derive(PartialEq)]
/// Currenly suported game modes 
pub enum GameType {
    SinglePlayer,
    TwoPlayer,
}
/// Struct containing all of the attibutes for a snake
pub struct Snake {
    pub body: Vec<(i32, i32)>,  // contains the eniire body including head of a snake
    pub new_head: (i32,i32),    // Where the snakes head will move next
    pub direction: (i32, i32),  // current direction of the snake
    pub last_direction: (i32,i32),  // previous direction, used to prevent snake moving back into itself
    pub score: i32,                 // current score of the snake, important in 2 player mode
    pub is_alive: bool              // wheter or not the snake is alive
}
/// All of the functions that needs to be implemented for the different types of snakes, at the moment single and two player
pub trait GameMode{
    fn apple_collison(&mut self);
    fn change_direction(&mut self, dir: Direction, is_player_one: bool);
    fn game_over(&mut self) -> bool;
    fn get_apple(&self) -> &(i32, i32);
    fn get_score(&self) -> (&i32, &i32);
    fn get_snakes(&self) -> Vec<&Vec<(i32, i32)>>;
    fn move_snake(&mut self);
    fn set_new_head(&mut self);
    fn spawn_apple(&self) -> (i32, i32);
}