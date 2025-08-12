extern crate sdl2;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use std::time::Duration;

mod background;
mod cars;
mod traffic_light;
use background::*;
use cars::*;

use crate::traffic_light::TrafficLight;

pub fn main() {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let bg = Scene::new(900, 700);
    let window = video_subsystem
        .window(
            "HIT THE ROAD JACK",
            bg.window_width as u32,
            bg.window_height as u32,
        )
        .position_centered()
        .build()
        .unwrap();

    let mut canvas = window.into_canvas().build().unwrap();
    canvas.present();
    let mut event_pump = sdl_context.event_pump().unwrap();
    let mut lights: Vec<TrafficLight> = Vec::new();
    let l1 = TrafficLight::new(bg.window_width / 2 + 61, bg.window_height / 2 - 100);
    let l2 = TrafficLight::new(bg.window_width / 2 + 61, bg.window_height / 2 + 61);
    //
    let l3 = TrafficLight::new(bg.window_width / 2 - 100, bg.window_height / 2 - 100);
    let l4 = TrafficLight::new(bg.window_width / 2 - 100, bg.window_height / 2 + 61);

    lights.push(l1);
    lights.push(l2);
    lights.push(l3);
    lights.push(l4);

    let mut cars: Vec<Cars> = vec![];
    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => {
                    break 'running;
                }
                Event::KeyDown {
                    keycode: Some(Keycode::UP),
                    repeat: false,
                    ..
                } => {
                    let dis = get_dis();
                    let up_car = Cars::new(
                        (bg.window_width / 2, bg.window_height - 60),
                        Direction::UP,
                        dis,
                    );
                    cars.push(up_car);
                }
                Event::KeyDown {
                    keycode: Some(Keycode::DOWN),
                    repeat: false,
                    ..
                } => {
                    let dis = get_dis();
                    let up_car = Cars::new((bg.window_width / 2 - 60, 0), Direction::DOWN, dis);
                    cars.push(up_car);
                }
                Event::KeyDown {
                    keycode: Some(Keycode::RIGHT),
                    repeat: false,
                    ..
                } => {
                    let dis = get_dis();
                    let up_car = Cars::new((0, bg.window_height / 2), Direction::RIGHT, dis);
                    cars.push(up_car);
                }
                Event::KeyDown {
                    keycode: Some(Keycode::LEFT),
                    repeat: false,
                    ..
                } => {
                    let dis = get_dis();
                    let up_car = Cars::new(
                        (bg.window_width - 60, bg.window_height / 2 - 60),
                        Direction::LEFT,
                        dis,
                    );
                    cars.push(up_car);
                }

                _ => {}
            }
        }
        canvas.clear();
        bg.draw(&mut canvas);

        for car in &mut cars {
            car.car_draw(&mut canvas, car.distination.colorize());
        }
        for c in &mut cars {
            match c.direction {
                Direction::LEFT => c.position.0 -= 1,
                Direction::RIGHT => c.position.0 += 1,
                Direction::UP => c.position.1 -= 1,
                Direction::DOWN => c.position.1 += 1,
            }
        }
        for light in lights.iter_mut() {
            // light.change_light();
            light.draw_light(&mut canvas);
        }

        canvas.set_draw_color(Color::BLACK);
        canvas.present();

        ::std::thread::sleep(Duration::new(0, 1_000_000_000 / 60));
    }
}
