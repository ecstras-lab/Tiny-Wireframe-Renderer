use std::f32::consts::PI;

use minifb::{
    Key,
    Window,
    WindowOptions
};

const WIDTH: usize = 900;
const HEIGHT: usize = 600;
const FPS: usize = 120;

#[derive(Clone, Copy)]
struct Coord {
    x: f32,
    y: f32,
    z: f32
}

struct ScreenCoord {
    x: isize,
    y: isize
}

struct RGB {
    r: u8,
    g: u8,
    b: u8
}

struct Screen {
    pixels: Vec<u32>
}

struct Draw {}

impl RGB {
    fn new(r: u8, g: u8, b: u8) -> Self {
        RGB {r, g, b}
    }

    fn to_32b(&self) -> u32 {
        let (r, g, b) = (self.r as u32, self.g as u32, self.b as u32);
        (r << 16) | (g << 8) | b
    }
}

#[allow(unused)]
impl Coord {
    fn new(x: f32, y: f32, z: f32) -> Self {
        Coord { x, y, z }
    }

    /// Converts NDC (-1..1) to safe Screen Pixels (0..W-1, 0..H-1)
    fn to_screen(&self) -> ScreenCoord {
        let screen_x = ((self.x + 1.0) / 2.0) * (WIDTH - 1) as f32;
        let screen_y = (1.0 - ((self.y + 1.0) / 2.0)) * (HEIGHT - 1) as f32;

        ScreenCoord {
            x: screen_x.round() as isize,
            y: screen_y.round() as isize
        }
    }

    fn project_3d(&mut self) -> Self {
        Coord::new(self.x / self.z, self.y / self.z, self.z)
    }

    fn translate_z(&mut self, dz: f32) -> Self {
        Coord::new(self.x, self.y, self.z + dz)
    }

    fn rotate_xz(&mut self, angle: f32) -> Self {
        let c = angle.cos();
        let s = angle.sin();

        Coord::new(
            (self.x * c) - (self.z * s),
            self.y,
            (self.x * s) + (self.z * c)
        )
    }
}

impl ScreenCoord {
    fn new(x: isize, y: isize) -> Self {
        ScreenCoord {
            x: x.min((WIDTH - 1) as isize).max(0),
            y: y.min((HEIGHT - 1) as isize).max(0)
        }
    }

    fn to_1d(&self) -> usize {
        ((self.y * WIDTH as isize) + self.x) as usize
    }
}

impl Screen {
    fn new() -> Self {
        Screen { pixels: vec![0; WIDTH * HEIGHT] }
    }

    fn clear(&mut self) {
        self.pixels.fill(0);
    }
}

impl Draw {
    #[allow(unused)]
    fn point(screen: &mut Screen, pos: ScreenCoord, color: &RGB) {
        screen.pixels[pos.to_1d()] = color.to_32b();
    }

    #[allow(unused)]
    fn square(screen: &mut Screen, pos: ScreenCoord, size: u8, color: &RGB) {
        let mut border: f32 = size as f32;
        border = border / 2.0;
        border = border.clamp(0.0, WIDTH as f32).clamp(0.0, HEIGHT as f32);

        let border: isize = border as isize;
        
        let start_x = (pos.x - border).max(0);
        let end_x = (pos.x + border).min((WIDTH - 1) as isize);

        let start_y = (pos.y - border).max(0);
        let end_y = (pos.y + border).min((HEIGHT - 1) as isize);

        for y in start_y..=end_y {
            for x in start_x..=end_x {
                screen.pixels[ScreenCoord::new(x, y).to_1d()] = color.to_32b();
            }
        }
    }

    #[allow(unused)]
    fn line(screen: &mut Screen, p1: ScreenCoord, p2: ScreenCoord, thickness: u8, color: &RGB) {
        let mut x0 = p1.x as isize;
        let mut y0 = p1.y as isize;
        let x1 = p2.x as isize;
        let y1 = p2.y as isize;

        // Calculate differences
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        
        // Determine step directions
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        
        let mut err = dx + dy;

        loop {
            // Reusing your existing functions to handle the actual pixel placement
            let current_pos = ScreenCoord::new(x0, y0);
            
            if thickness <= 1 {
                Draw::point(screen, current_pos, color);
            } else {
                Draw::square(screen, current_pos, thickness, color);
            }

            // Break the loop if we have reached the destination pixel
            if x0 == x1 && y0 == y1 {
                break;
            }

            // Calculate the error term to decide whether to step in X or Y
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }
}

fn main() {
    let mut screen = Screen::new();

    let mut window = Window::new(
        "Custom 3D - Press ESC to close",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    ).unwrap_or_else(|e| {
        panic!("{}", e);
    });

    window.set_target_fps(FPS);

    let mut vertices: [Coord; 8] = [
        Coord::new(0.25, 0.25, 0.25),
        Coord::new(-0.25, 0.25, 0.25),
        Coord::new(0.25, -0.25, 0.25),
        Coord::new(-0.25, -0.25, 0.25),
        
        Coord::new(0.25, 0.25, -0.25),
        Coord::new(-0.25, 0.25, -0.25),
        Coord::new(0.25, -0.25, -0.25),
        Coord::new(-0.25, -0.25, -0.25)
    ];

    let dt: f32 = 1.0 / (FPS as f32);
    let mut angle = 0.0;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        angle += PI * dt;

        screen.clear();
        
        for vert in vertices.iter_mut() {            
            Draw::square(&mut screen, vert.rotate_xz(angle).translate_z(1.0).project_3d().to_screen(), 10, &RGB::new(255, 0, 0));
        }

        window.update_with_buffer(&screen.pixels, WIDTH, HEIGHT).unwrap()
    }
}