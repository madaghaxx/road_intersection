extern crate sdl2;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use std::time::Duration;

mod background;
mod cars;
use background::*;
use cars::*;

pub fn main() {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let bg = Scene::new(900, 700);
    let window = video_subsystem
        .window("HIT THE ROAD JACK", bg.window_width as u32, bg.window_height as u32)
        .position_centered()
        .build()
        .unwrap();

    let mut canvas = window.into_canvas().build().unwrap();

    canvas.set_draw_color(Color::RGB(0, 0, 0));
    canvas.present();
    canvas.set_draw_color(Color::RGB(255, 255, 255));

    let mut event_pump = sdl_context.event_pump().unwrap();
    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } | Event::KeyDown { keycode: Some(Keycode::Escape), .. } => {
                    break 'running;
                }
                Event::KeyDown { keycode: Some(Keycode::UP), repeat: false, .. } => {
                    let up_car = Cars::new(
                        (bg.window_width / 2, bg.window_height - 60),
                        Direction::UP,
                        get_dis()
                    );
                    up_car.car_draw(&mut canvas, get_dis().colorize());
                }
                Event::KeyDown { keycode: Some(Keycode::DOWN), repeat: false, .. } => {
                    let up_car = Cars::new(
                        (bg.window_width / 2 - 60, 0),
                        Direction::DOWN,
                        get_dis()
                    );
                    up_car.car_draw(&mut canvas, get_dis().colorize());
                }
                Event::KeyDown { keycode: Some(Keycode::RIGHT), repeat: false, .. } => {
                    let up_car = Cars::new((0, bg.window_height / 2), Direction::RIGHT, get_dis());
                    up_car.car_draw(&mut canvas, get_dis().colorize());
                }
                Event::KeyDown { keycode: Some(Keycode::LEFT), repeat: false, .. } => {
                    let up_car = Cars::new(
                        (bg.window_width - 60, bg.window_height / 2 - 60),
                        Direction::LEFT,
                        get_dis()
                    );
                    up_car.car_draw(&mut canvas, get_dis().colorize());
                }

                _ => {}
            }
        }
        bg.draw(&mut canvas);
        canvas.present();
        ::std::thread::sleep(Duration::new(0, 16666666));
    }
}
