use minifb::{
    Key,
    Window,
    WindowOptions
};

const WIDTH: usize = 900;
const HEIGHT: usize = 600;

struct Coord {
    x: f32,
    y: f32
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
    fn new(x: f32, y: f32) -> Self {
        Coord {
            x: x.clamp(-1.0, 1.0),
            y: y.clamp(-1.0, 1.0)
        }
    }

    /// Converts NDC (-1..1) to safe Screen Pixels (0..W-1, 0..H-1)
    fn to_screen(&self) -> ScreenCoord {
        let screen_x = ((self.x + 1.0) / 2.0) * (WIDTH - 1) as f32;
        let screen_y = (1.0 - ((self.y + 1.0) / 2.0)) * (HEIGHT - 1) as f32;
        
        ScreenCoord {
            x: screen_x as usize,
            y: screen_y as usize
        }
    }

    fn project(&self, depth: f32) -> Self {
        Coord { 
            x: (self.x / depth), 
            y: (self.y / depth) 
        }
    }
}

impl ScreenCoord {
    fn new(x: usize, y: usize) -> Self {
        ScreenCoord { 
            x: std::cmp::max(0, std::cmp::min(x, WIDTH)),
            y: std::cmp::max(0, std::cmp::min(y, HEIGHT)),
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
}

impl Draw {
    #[allow(unused)]
    fn point(screen: &mut Screen, c: Coord, color: RGB) {
        screen.pixels[c.to_screen().to_1d()] = color.to_32b();
    }

    #[allow(unused)]
    fn square(screen: &mut Screen, mid: Coord, size: u32, color: RGB) {
        let mut border: f32 = size as f32;
        border = border / 2.0;
        border = border.clamp(0.0, WIDTH as f32).clamp(0.0, HEIGHT as f32);

        let border: usize = border as usize;
        let mid: ScreenCoord = mid.to_screen();

        for x in (mid.x - border) as usize..=(mid.x + border) as usize {
            for y in (mid.y - border) as usize..=(mid.y + border) as usize {
                screen.pixels[ScreenCoord::new(x, y).to_1d()] = color.to_32b();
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

    window.set_target_fps(120);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let pos = Coord::new(0.0, 0.0);
        Draw::square(&mut screen, pos, 100, RGB::new(255, 0, 0));
        window.update_with_buffer(&screen.pixels, WIDTH, HEIGHT).unwrap();
    }
}