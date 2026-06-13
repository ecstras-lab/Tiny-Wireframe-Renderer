mod base;
mod procedural;
mod obj;

#[allow(unused)]
use procedural::generate_torus_knot;
use base::{
    Coord,
    Screen,
    ScreenCoord,
    Draw,
    RGB,

    WIDTH,
    HEIGHT,
    FPS
};

use std::f32::consts::PI;

use minifb::{
    Key,
    Window,
    WindowOptions
};

#[allow(unused)]
fn normalize_vertices(vertices: Vec<Coord>) -> Vec<Coord> {
    let min_x = vertices.iter().map(|v| v.x).fold(f32::MAX, f32::min);
    let max_x = vertices.iter().map(|v| v.x).fold(f32::MIN, f32::max);
    let min_y = vertices.iter().map(|v| v.y).fold(f32::MAX, f32::min);
    let max_y = vertices.iter().map(|v| v.y).fold(f32::MIN, f32::max);
    let min_z = vertices.iter().map(|v| v.z).fold(f32::MAX, f32::min);
    let max_z = vertices.iter().map(|v| v.z).fold(f32::MIN, f32::max);

    let cx = (min_x + max_x) / 2.0;
    let cy = (min_y + max_y) / 2.0;
    let cz = (min_z + max_z) / 2.0;

    let extent = (max_x - min_x).max(max_y - min_y).max(max_z - min_z);

    vertices.iter()
        .map(|v| base::Coord::new(
            (v.x - cx) / extent,
            (v.y - cy) / extent,
            (v.z - cz) / extent,
        ))
        .collect()
}

fn main() {
    let mut screen = Screen::new();

    let orange = RGB::new(233, 81, 24);
    let dark = RGB::new(15, 15, 15);

    screen.set_color(orange);

    let window_options =  WindowOptions {
       resize: false,
       borderless: true,
       ..WindowOptions::default()
    };

    let mut window = Window::new(
        "Custom 3D - Press ESC to close",
        WIDTH,
        HEIGHT,
        window_options,
    ).unwrap_or_else(|e| {
        panic!("{}", e);
    });

    window.set_target_fps(FPS);

    let (vertices, faces) = generate_torus_knot(4.0, 0.8, 120, 12, 2.0, 3.0);
    // let (vertices, faces) = obj::load_obj("model.obj");

    let vertices = normalize_vertices(vertices);
    
    let camera_dist: f32 = 0.9;

    let dt: f32 = 1.0 / (FPS as f32);
    let mut angle: f32 = 0.0;
    let mut projected_verts = vec![ScreenCoord::new(0, 0); vertices.len()];
    
    while window.is_open() && !window.is_key_down(Key::Escape) {
        angle += PI / 4.0 * dt;
        screen.clear();
        
        for (i, vert) in vertices.iter().enumerate() {            
            projected_verts[i] = vert
                .clone()
                .rotate_xz(angle)
                .translate_z(camera_dist)
                .project_3d()
                .to_screen();
        }

        for face in faces.iter() {
            for i in 0..face.len() {
                let p1 = projected_verts[face[i]];
                let p2 = projected_verts[face[(i + 1) % face.len()]];
                
                Draw::line(&mut screen, p1, p2, &dark);
            }
        }

        window.update_with_buffer(&screen.pixels, WIDTH, HEIGHT).unwrap()
    }
}