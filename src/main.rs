extern crate sdl2;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use std::time::Duration;

mod background;
mod cars;
use background::*;
use cars::*;

// fn create_raod() {
//     let sdl_cnx = sdl2::init().unwrap();
//     let vd = sdl_cnx.video().unwrap();
//     let window = vd.window("HIT THE ROAD JACK", 900, 700).position_centered().build().unwrap();
//     let mut canvs = window.into_canvas().build().unwrap();
//     canvs.present();

// }

pub fn main() {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem
        .window("HIT THE ROAD JACK", 900, 700)
        .position_centered()
        .build()
        .unwrap();

    let mut canvas = window.into_canvas().build().unwrap();

    canvas.set_draw_color(Color::RGB(0, 0, 0));
    // canvas.clear();
    canvas.present();
    canvas.set_draw_color(Color::RGB(255, 255, 255));

    let bg = Scene::new(900, 700);

    let mut event_pump = sdl_context.event_pump().unwrap();
    'running: loop {
        // canvas.clear();
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                Event::KeyDown { keycode: Some(Keycode::UP), repeat:false, .. }=>{
                    let up_car = Cars::new((450, 0), Direction::UP, Distination::RIGHT); 
                    println!("{:?}", up_car);
                    
                }
                _ => {}
            }
        }
        // The rest of the game loop goes here...
        bg.draw(&mut canvas);
        canvas.present();
        ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
    }
}
