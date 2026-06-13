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
    x: usize,
    y: usize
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
        Coord {
            x: x.clamp(-1.0, 1.0),
            y: y.clamp(-1.0, 1.0),
            z
        }
    }

    /// Converts NDC (-1..1) to safe Screen Pixels (0..W-1, 0..H-1)
    fn to_screen(&self) -> ScreenCoord {
        let screen_x = ((self.x + 1.0) / 2.0) * (WIDTH - 1) as f32;
        let screen_y = (1.0 - ((self.y + 1.0) / 2.0)) * (HEIGHT - 1) as f32;
        
        ScreenCoord {
            x: screen_x.round() as usize,
            y: screen_y.round() as usize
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
    fn new(x: usize, y: usize) -> Self {
        ScreenCoord {
            x: x.min(WIDTH - 1).max(0),
            y: y.min(HEIGHT - 1).max(0)
        }
    }

    fn to_1d(&self) -> usize {
        (self.y * WIDTH) + self.x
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
    fn point(screen: &mut Screen, pos: ScreenCoord, color: RGB) {
        screen.pixels[pos.to_1d()] = color.to_32b();
    }

    #[allow(unused)]
    fn square(screen: &mut Screen, pos: ScreenCoord, size: u32, color: RGB) {
        let mut border: f32 = size as f32;
        border = border / 2.0;
        border = border.clamp(0.0, WIDTH as f32).clamp(0.0, HEIGHT as f32);

        let border: usize = border as usize;
        
        let start_x = pos.x.saturating_sub(border);
        let end_x = (pos.x + border).min(WIDTH - 1);

        let start_y = pos.y.saturating_sub(border);
        let end_y = (pos.y + border).min(HEIGHT - 1);

        let color_32 = color.to_32b();

        for y in start_y..=end_y {
            for x in start_x..=end_x {
                screen.pixels[ScreenCoord::new(x, y).to_1d()] = color_32;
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
        Coord::new(0.5, 0.5, 0.5),
        Coord::new(-0.5, 0.5, 0.5),
        Coord::new(0.5, -0.5, 0.5),
        Coord::new(-0.5, -0.5, 0.5),
        
        Coord::new(0.5, 0.5, -0.5),
        Coord::new(-0.5, 0.5, -0.5),
        Coord::new(0.5, -0.5, -0.5),
        Coord::new(-0.5, -0.5, -0.5)
    ];

    let mut dz: f32 = 1.0;
    let mut angle = 0.0;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        dz += 1.0 / (FPS as f32);
        angle += 2.0 * PI * (1.0 / (FPS as f32));

        screen.clear();
        
        for vert in vertices.iter_mut() {            
            Draw::square(&mut screen, vert.rotate_xz(angle).translate_z(dz).project_3d().to_screen(), 10, RGB::new(255, 0, 0));
        }

        window.update_with_buffer(&screen.pixels, WIDTH, HEIGHT).unwrap()
    }
}