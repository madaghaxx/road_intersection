use sdl2::render::Canvas;
use sdl2::pixels::Color;
use sdl2::video::Window;
#[derive(Debug)]
pub enum Direction {
    UP,
    LEFT,
    RIGHT,
    DOWN,
}
#[derive(Debug)]
pub enum Distination {
    LEFT,
    RIGHT,
    STRAIGHT,
}

#[derive(Debug)]
pub struct Cars {
    pub position: (i32, i32),
    pub direction: Direction,
    pub distination: Distination,
}

impl Cars {
    pub fn new(pos: (i32, i32), dir: Direction, dis: Distination) -> Self {
        Self {
            position: pos,
            direction: dir,
            distination: dis,
        }
    }
    pub fn car_draw(&self, canvas: &mut Canvas<Window>){
        canvas.set_draw_color(Color::RED);

    }
}
