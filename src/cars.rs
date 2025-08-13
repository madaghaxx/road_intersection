use sdl2::render::Canvas;
use sdl2::pixels::Color;
use sdl2::video::Window;
use sdl2::rect::Rect;
use rand::Rng;

#[derive(Debug,Clone, PartialEq, Copy)]
pub enum Direction {
    UP,
    LEFT,
    RIGHT,
    DOWN,
}

#[derive(Debug,Clone, Copy , PartialEq)]
pub enum Distination {
    LEFT,
    RIGHT,
    STRAIGHT,
}

pub enum Cocar {
    MAGENTA,
    BLUE,
    YELLOW,
}

#[derive(Debug,Clone, Copy , PartialEq)] 
pub struct Cars {
    pub position: (i32, i32),
    pub direction: Direction,
    pub distination: Distination,
    pub is_turning: bool,
}

impl Cars {
    pub fn new(pos: (i32, i32), dir: Direction, dis: Distination) -> Self {
        Self {
            position: pos,
            direction: dir,
            distination: dis,
            is_turning: false,
        }
    }
    pub fn car_draw(&self, canvas: &mut Canvas<Window>, color: Cocar) {
        match color {
            Cocar::MAGENTA => canvas.set_draw_color(Color::MAGENTA),
            Cocar::BLUE => canvas.set_draw_color(Color::BLUE),
            _ => canvas.set_draw_color(Color::YELLOW),
        }
        let _ = canvas.fill_rect(Some(Rect::new(self.position.0, self.position.1, 50, 50)));
    }
}

pub fn get_dis() -> Distination {
    let mut rng = rand::thread_rng();
    match rng.gen_range(0..=2) {
        0 => Distination::LEFT,
        1 => Distination::RIGHT,
        _ => Distination::STRAIGHT,
    }
}

pub fn get_random_direction() -> Direction {
    let mut rng = rand::thread_rng();
    match rng.gen_range(0..=3) {
        0 => Direction::UP,
        1 => Direction::DOWN,
        2 => Direction::LEFT,
        _ => Direction::RIGHT,
    }
}

impl Distination {
    pub fn colorize(&self) -> Cocar {
        match self {
            Distination::LEFT => Cocar::MAGENTA,
            Distination::RIGHT => Cocar::BLUE,
            Distination::STRAIGHT => Cocar::YELLOW,
        }
    }
}
