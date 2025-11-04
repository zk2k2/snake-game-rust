use macroquad::prelude::*;
use ::rand::Rng;
use std::collections::VecDeque;

const WINDOW_SIZE: f32 = 600.0;
const GRID_SIZE: i32 = 20;
const CELL_SIZE: f32 = WINDOW_SIZE / GRID_SIZE as f32;
const MOVE_INTERVAL: f32 = 0.15;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Position {
    x: i32,
    y: i32,
}

impl Position {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

struct Game {
    snake: VecDeque<Position>,
    direction: Direction,
    next_direction: Direction,
    food: Position,
    score: i32,
    game_over: bool,
    last_move_time: f32,
}

impl Game {
    fn new() -> Self {
        let mut game = Self {
            snake: VecDeque::new(),
            direction: Direction::Right,
            next_direction: Direction::Right,
            food: Position::new(0, 0),
            score: 0,
            game_over: false,
            last_move_time: 0.0,
        };

        game.snake.push_back(Position::new(10, 10));
        game.snake.push_back(Position::new(9, 10));
        game.snake.push_back(Position::new(8, 10));
        game.spawn_food();

        game
    }

    fn spawn_food(&mut self) {
        let mut rng = ::rand::thread_rng();
        loop {
            let pos = Position::new(
                rng.gen_range(0..GRID_SIZE),
                rng.gen_range(0..GRID_SIZE),
            );

            if !self.snake.iter().any(|&s| s == pos) {
                self.food = pos;
                break;
            }
        }
    }

    fn update(&mut self, current_time: f32) {
        if self.game_over {
            return;
        }

        if current_time - self.last_move_time < MOVE_INTERVAL {
            return;
        }

        self.last_move_time = current_time;
        self.direction = self.next_direction;

        let head = self.snake.front().unwrap();
        let new_head = match self.direction {
            Direction::Up => Position::new(head.x, head.y - 1),
            Direction::Down => Position::new(head.x, head.y + 1),
            Direction::Left => Position::new(head.x - 1, head.y),
            Direction::Right => Position::new(head.x + 1, head.y),
        };

        if new_head.x < 0 || new_head.x >= GRID_SIZE ||
           new_head.y < 0 || new_head.y >= GRID_SIZE {
            self.game_over = true;
            return;
        }

        if self.snake.iter().any(|&s| s == new_head) {
            self.game_over = true;
            return;
        }

        self.snake.push_front(new_head);

        if new_head == self.food {
            self.score += 1;
            self.spawn_food();
        } else {
            self.snake.pop_back();
        }
    }

    fn handle_input(&mut self) {
        if is_key_pressed(KeyCode::Up) && self.direction != Direction::Down {
            self.next_direction = Direction::Up;
        }
        if is_key_pressed(KeyCode::Down) && self.direction != Direction::Up {
            self.next_direction = Direction::Down;
        }
        if is_key_pressed(KeyCode::Left) && self.direction != Direction::Right {
            self.next_direction = Direction::Left;
        }
        if is_key_pressed(KeyCode::Right) && self.direction != Direction::Left {
            self.next_direction = Direction::Right;
        }
    }

    fn draw(&self) {
        clear_background(BLACK);

        for segment in &self.snake {
            draw_rectangle(
                segment.x as f32 * CELL_SIZE,
                segment.y as f32 * CELL_SIZE,
                CELL_SIZE - 2.0,
                CELL_SIZE - 2.0,
                GREEN,
            );
        }

        draw_rectangle(
            self.food.x as f32 * CELL_SIZE,
            self.food.y as f32 * CELL_SIZE,
            CELL_SIZE - 2.0,
            CELL_SIZE - 2.0,
            RED,
        );

        let score_text = format!("Score: {}", self.score);
        draw_text(&score_text, 10.0, 30.0, 30.0, WHITE);

        if self.game_over {
            let game_over_text = "GAME OVER";
            let restart_text = "Press SPACE to restart";

            draw_text(game_over_text, 200.0, 280.0, 50.0, WHITE);
            draw_text(restart_text, 150.0, 340.0, 30.0, WHITE);
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Snake Game".to_owned(),
        window_width: WINDOW_SIZE as i32,
        window_height: WINDOW_SIZE as i32,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new();

    loop {
        if game.game_over && is_key_pressed(KeyCode::Space) {
            game = Game::new();
        }

        game.handle_input();
        game.update(get_time() as f32);
        game.draw();

        next_frame().await;
    }
}
