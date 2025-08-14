extern crate sdl2;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use std::time::{ Duration, Instant };

mod background;
mod cars;
mod traffic_light;

use background::*;
use cars::*;
use traffic_light::*;

const VEHICLE_LENGTH: i32 = 50; 
const SAFETY_GAP: i32 = 20;
const CAR_SPEED: i32 = 2;
const GREEN_TIME: Duration = Duration::from_secs(7);
const CLEARANCE_TIME: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, PartialEq)]
enum LightPhase {
    NorthboundGreen, 
    SouthboundGreen, 
    EastboundGreen,
    WestboundGreen, 
    AllRed, 
}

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
    let mut event_pump = sdl_context.event_pump().unwrap();

    let mut lights = vec![
        TrafficLight::new(bg.window_width / 2 + 61, bg.window_height / 2 + 61), 
        TrafficLight::new(bg.window_width / 2 - 100, bg.window_height / 2 - 100),
        TrafficLight::new(bg.window_width / 2 - 100, bg.window_height / 2 + 61),
        TrafficLight::new(bg.window_width / 2 + 61, bg.window_height / 2 - 100)
    ];

    let mut cars: Vec<Cars> = vec![];
    let mut current_phase = LightPhase::NorthboundGreen;
    let mut last_phase_change = Instant::now();
    let mut next_phase = LightPhase::SouthboundGreen;

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } | Event::KeyDown { keycode: Some(Keycode::Escape), .. } => {
                    break 'running;
                }
                Event::KeyDown { keycode: Some(Keycode::Up), repeat: false, .. } => {
                    try_spawn_car(
                        &mut cars,
                        Direction::UP,
                        (bg.window_width / 2 + 5, bg.window_height),
                        &bg
                    );
                }
                Event::KeyDown { keycode: Some(Keycode::Down), repeat: false, .. } => {
                    try_spawn_car(
                        &mut cars,
                        Direction::DOWN,
                        (bg.window_width / 2 - VEHICLE_LENGTH - 5, -VEHICLE_LENGTH),
                        &bg
                    );
                }
                Event::KeyDown { keycode: Some(Keycode::Right), repeat: false, .. } => {
                    try_spawn_car(
                        &mut cars,
                        Direction::RIGHT,
                        (-VEHICLE_LENGTH, bg.window_height / 2 + 5),
                        &bg
                    );
                }
                Event::KeyDown { keycode: Some(Keycode::Left), repeat: false, .. } => {
                    try_spawn_car(
                        &mut cars,
                        Direction::LEFT,
                        (bg.window_width, bg.window_height / 2 - VEHICLE_LENGTH - 5),
                        &bg
                    );
                }
                Event::KeyDown { keycode: Some(Keycode::R), repeat: false, .. } => {
                    let random_direction = get_random_direction();
                    let spawn_pos = match random_direction {
                        Direction::UP => (bg.window_width / 2 + 5, bg.window_height),
                        Direction::DOWN =>
                            (bg.window_width / 2 - VEHICLE_LENGTH + 5, -VEHICLE_LENGTH),
                        Direction::RIGHT => (-VEHICLE_LENGTH, bg.window_height / 2 + 5),
                        Direction::LEFT =>
                            (bg.window_width, bg.window_height / 2 - VEHICLE_LENGTH + 5),
                    };
                    try_spawn_car(&mut cars, random_direction, spawn_pos, &bg);
                }
                _ => {}
            }
        }

        let elapsed = last_phase_change.elapsed();
        match current_phase {
            | LightPhase::NorthboundGreen
            | LightPhase::SouthboundGreen
            | LightPhase::EastboundGreen
            | LightPhase::WestboundGreen => {
                if elapsed >= GREEN_TIME {
                    current_phase = LightPhase::AllRed;
                    last_phase_change = Instant::now();
                }
            }
            LightPhase::AllRed => {
                if elapsed >= CLEARANCE_TIME {
                    current_phase = next_phase;
                    next_phase = match current_phase {
                        LightPhase::NorthboundGreen => LightPhase::SouthboundGreen,
                        LightPhase::SouthboundGreen => LightPhase::EastboundGreen,
                        LightPhase::EastboundGreen => LightPhase::WestboundGreen,
                        LightPhase::WestboundGreen => LightPhase::NorthboundGreen,
                        _ => LightPhase::NorthboundGreen,
                    };
                    last_phase_change = Instant::now();
                }
            }
        }

        for (i, light) in lights.iter_mut().enumerate() {
            light.state = match current_phase {
                LightPhase::NorthboundGreen if i == 0 => true,
                LightPhase::SouthboundGreen if i == 1 => true,
                LightPhase::EastboundGreen if i == 2 => true,
                LightPhase::WestboundGreen if i == 3 => true,
                _ => false,
            };
        }
        for i in 0..cars.len() {
            let mut can_move = true;
            let (car_pos, car_dir) = (cars[i].position, cars[i].direction.clone());

            for j in 0..cars.len() {
                if i == j {
                    continue;
                }
                let other_car_pos = cars[j].position;

                let dist_x = (car_pos.0 - other_car_pos.0).abs();
                let dist_y = (car_pos.1 - other_car_pos.1).abs();

                match car_dir {
                    Direction::UP if
                        car_pos.0 == other_car_pos.0 &&
                        car_pos.1 > other_car_pos.1 &&
                        dist_y < VEHICLE_LENGTH + SAFETY_GAP
                    => {
                        can_move = false;
                    }
                    Direction::DOWN if
                        car_pos.0 == other_car_pos.0 &&
                        car_pos.1 < other_car_pos.1 &&
                        dist_y < VEHICLE_LENGTH + SAFETY_GAP
                    => {
                        can_move = false;
                    }
                    Direction::LEFT if
                        car_pos.1 == other_car_pos.1 &&
                        car_pos.0 > other_car_pos.0 &&
                        dist_x < VEHICLE_LENGTH + SAFETY_GAP
                    => {
                        can_move = false;
                    }
                    Direction::RIGHT if
                        car_pos.1 == other_car_pos.1 &&
                        car_pos.0 < other_car_pos.0 &&
                        dist_x < VEHICLE_LENGTH + SAFETY_GAP
                    => {
                        can_move = false;
                    }
                    _ => {}
                }
            }

            let car = &mut cars[i];
            let intersection = Rect::new(
                bg.window_width / 2 - 60,
                bg.window_height / 2 - 60,
                120,
                120
            );

            if !car.is_turning {
                match car.direction {
                    Direction::UP => {
                        let stop_line = intersection.bottom();
                        if
                            car.position.1 <= stop_line &&
                            car.position.1 > stop_line - CAR_SPEED * 2 &&
                            !lights[0].state
                        {
                            can_move = false;
                        }
                    }
                    Direction::DOWN => {
                        let stop_line = intersection.y();
                        if
                            car.position.1 + VEHICLE_LENGTH >= stop_line &&
                            car.position.1 + VEHICLE_LENGTH < stop_line + CAR_SPEED * 2 &&
                            !lights[1].state
                        {
                            can_move = false;
                        }
                    }
                    Direction::LEFT => {
                        let stop_line = intersection.right();
                        if
                            car.position.0 <= stop_line &&
                            car.position.0 > stop_line - CAR_SPEED * 2 &&
                            !lights[3].state
                        {
                            can_move = false;
                        }
                    }
                    Direction::RIGHT => {
                        let stop_line = intersection.x();
                        if
                            car.position.0 + VEHICLE_LENGTH >= stop_line &&
                            car.position.0 + VEHICLE_LENGTH < stop_line + CAR_SPEED * 2 &&
                            !lights[2].state
                        {
                            can_move = false;
                        }
                    }
                }
            }

            if !car.is_turning {
                let center_x = bg.window_width / 2;
                let center_y = bg.window_height / 2;
                let car_center_y = car.position.1 + VEHICLE_LENGTH / 2;
                let car_center_x = car.position.0 + VEHICLE_LENGTH / 2;

                let should_turn = match car.direction {
                    Direction::UP if car_center_y <= center_y => true,
                    Direction::DOWN if car_center_y >= center_y => true,
                    Direction::LEFT if car_center_x <= center_x => true,
                    Direction::RIGHT if car_center_x >= center_x => true,
                    _ => false,
                };

                if should_turn {
                    let original_direction = car.direction;
                    match car.distination {
                        Distination::LEFT => {
                            car.direction = match original_direction {
                                Direction::UP => Direction::LEFT,
                                Direction::DOWN => Direction::RIGHT,
                                Direction::LEFT => Direction::DOWN,
                                Direction::RIGHT => Direction::UP,
                            };
                        }
                        Distination::RIGHT => {
                            car.direction = match original_direction {
                                Direction::UP => Direction::RIGHT,
                                Direction::DOWN => Direction::LEFT,
                                Direction::LEFT => Direction::UP,
                                Direction::RIGHT => Direction::DOWN,
                            };
                        }
                        Distination::STRAIGHT => {}
                    }

                    if car.distination != Distination::STRAIGHT {
                        match original_direction {
                            Direction::UP | Direction::DOWN => {
                                if car.direction == Direction::LEFT {
                                    car.position.1 = bg.window_height / 2 - VEHICLE_LENGTH + 5;
                                } else if car.direction == Direction::RIGHT {
                                    car.position.1 = bg.window_height / 2 + 5;
                                }
                            }
                            Direction::LEFT | Direction::RIGHT => {
                                if car.direction == Direction::UP {
                                    car.position.0 = bg.window_width / 2 + 5;
                                } else if car.direction == Direction::DOWN {
                                    car.position.0 = bg.window_width / 2 - VEHICLE_LENGTH + 5;
                                }
                            }
                        }
                    }
                    car.is_turning = true;
                }
            }

            if can_move {
                match car.direction {
                    Direction::LEFT => {
                        car.position.0 -= CAR_SPEED;
                    }
                    Direction::RIGHT => {
                        car.position.0 += CAR_SPEED;
                    }
                    Direction::UP => {
                        car.position.1 -= CAR_SPEED;
                    }
                    Direction::DOWN => {
                        car.position.1 += CAR_SPEED;
                    }
                }
            }
        }

        cars.retain(|c| {
            c.position.0 > -VEHICLE_LENGTH - 10 &&
                c.position.0 < bg.window_width + 10 &&
                c.position.1 > -VEHICLE_LENGTH - 10 &&
                c.position.1 < bg.window_height + 10
        });

        canvas.set_draw_color(Color::BLACK);
        canvas.clear();
        bg.draw(&mut canvas);

        for light in &lights {
            light.draw_light(&mut canvas);
        }

        for car in &cars {
            car.car_draw(&mut canvas, car.distination.colorize());
        }

        canvas.present();
        ::std::thread::sleep(Duration::new(0, 1_000_000_000 / 60));
    }
}

fn try_spawn_car(
    cars: &mut Vec<Cars>,
    direction: Direction,
    spawn_position: (i32, i32),
    bg: &Scene
) {
    let can_spawn = cars
        .iter()
        .filter(|c| c.direction == direction)
        .last()
        .map_or(true, |last_car| {
            match direction {
                Direction::UP =>
                    last_car.position.1 < bg.window_height - VEHICLE_LENGTH - SAFETY_GAP,
                Direction::DOWN => last_car.position.1 > -VEHICLE_LENGTH + SAFETY_GAP,
                Direction::RIGHT => last_car.position.0 > -VEHICLE_LENGTH + SAFETY_GAP,
                Direction::LEFT =>
                    last_car.position.0 < bg.window_width - VEHICLE_LENGTH - SAFETY_GAP,
            }
        });

    if can_spawn {
        let dis = get_dis();
        let new_car = Cars::new(spawn_position, direction, dis);
        cars.push(new_car);
    }
}
