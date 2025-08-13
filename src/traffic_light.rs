use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

#[derive(Debug, Clone, Copy)]
pub struct TrafficLight {
    pub position: (i32, i32),
    pub state: bool, 
}

impl TrafficLight {
    pub fn new(x: i32, y: i32) -> Self {
        Self {
            position: (x, y),
            state: false,
        }
    }

    pub fn draw_light(self, canvas: &mut Canvas<Window>) {
        canvas.set_draw_color(Color::RGB(80, 80, 80));
        let _ = canvas.fill_rect(Some(Rect::new(self.position.0 + 15, self.position.1, 10, 40)));

        if self.state {
            canvas.set_draw_color(Color::GREEN);
        } else {
            canvas.set_draw_color(Color::RED);
        }
        let _ = canvas.fill_rect(Some(Rect::new(self.position.0, self.position.1, 40, 40)));
    }
}
