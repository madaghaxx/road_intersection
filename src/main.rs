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
    // let mut trottle: (u128, u128, u128, u128, u128) = (0, 0, 0, 0, 0);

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
                    try_spawn_car(
                        &mut cars,
                        Direction::UP,
                        (bg.window_width / 2, bg.window_height),
                        80,
                        &bg,
                    );
                }
                Event::KeyDown {
                    keycode: Some(Keycode::DOWN),
                    repeat: false,
                    ..
                } => {
                    try_spawn_car(
                        &mut cars,
                        Direction::DOWN,
                        (bg.window_width / 2 - 60, -60),
                        20,
                        &bg,
                    );
                }
                Event::KeyDown {
                    keycode: Some(Keycode::RIGHT),
                    repeat: false,
                    ..
                } => {
                    try_spawn_car(
                        &mut cars,
                        Direction::RIGHT,
                        (-60, bg.window_height / 2),
                        20,
                        &bg,
                    );
                }
                Event::KeyDown {
                    keycode: Some(Keycode::LEFT),
                    repeat: false,
                    ..
                } => {
                    try_spawn_car(
                        &mut cars,
                        Direction::LEFT,
                        (bg.window_width, bg.window_height / 2 - 60),
                        80,
                        &bg,
                    );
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
                Direction::LEFT => c.position.0 -= 3,
                Direction::RIGHT => c.position.0 += 3,
                Direction::UP => c.position.1 -= 3,
                Direction::DOWN => c.position.1 += 3,
            }
        }
        for light in lights.iter_mut() {
            light.draw_light(&mut canvas);
        }

        canvas.set_draw_color(Color::BLACK);
        canvas.present();

        ::std::thread::sleep(Duration::new(0, 1_000_000_000 / 60));
    }
}

fn try_spawn_car(
    cars: &mut Vec<Cars>,
    direction: Direction,
    spawn_position: (i32, i32),
    spawn_distance: i32,
    bg: &Scene,
) {
    let can_spawn = cars
        .iter()
        .rev()
        .find(|c| c.direction == direction)
        .map_or(true, |last_car| match direction {
            Direction::UP => last_car.position.1 < bg.window_height - spawn_distance,
            Direction::DOWN => last_car.position.1 > spawn_distance,
            Direction::RIGHT => last_car.position.0 > spawn_distance,
            Direction::LEFT => last_car.position.0 < bg.window_width - spawn_distance,
        });

    if can_spawn {
        let dis = get_dis();
        let new_car = Cars::new(spawn_position, direction, dis);
        cars.push(new_car);
    }
}
