pub const WIDTH: usize = 900;
pub const HEIGHT: usize = 600;

#[allow(unused)]
pub const FPS: usize = 120;

#[derive(Clone, Copy)]
pub struct Coord {
    pub x: f32,
    pub y: f32,
    pub z: f32
}

#[derive(Clone, Copy)]
pub struct ScreenCoord {
    pub x: isize,
    pub y: isize
}

pub struct RGB {
    pub r: u8,
    pub g: u8,
    pub b: u8
}

#[allow(unused)]
pub struct Screen {
    pub pixels: Vec<u32>,
    color: RGB
}

pub struct Draw {}

impl RGB {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        RGB {r, g, b}
    }

    pub fn to_32b(&self) -> u32 {
        let (r, g, b) = (self.r as u32, self.g as u32, self.b as u32);
        (r << 16) | (g << 8) | b
    }
}

#[allow(unused)]
impl Coord {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Coord { x, y, z }
    }

    /// Converts NDC (-1..1) to safe Screen Pixels (0..W-1, 0..H-1)
    pub fn to_screen(&self) -> ScreenCoord {
        let screen_x = ((self.x + 1.0) / 2.0) * (WIDTH - 1) as f32;
        let screen_y = (1.0 - ((self.y + 1.0) / 2.0)) * (HEIGHT - 1) as f32;

        ScreenCoord {
            x: screen_x.round() as isize,
            y: screen_y.round() as isize
        }
    }
    
    pub fn project_3d(&mut self) -> Self {
        let aspect_ratio = WIDTH as f32 / HEIGHT as f32;
        
        Coord::new(
            (self.x / aspect_ratio) / self.z, 
            self.y / self.z, 
            self.z
        )
    }

    pub fn translate_z(&mut self, dz: f32) -> Self {
        Coord::new(self.x, self.y, self.z + dz)
    }

    pub fn rotate_xz(&mut self, angle: f32) -> Self {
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
    pub fn new(x: isize, y: isize) -> Self {
        ScreenCoord {
            x: x.min((WIDTH - 1) as isize).max(0),
            y: y.min((HEIGHT - 1) as isize).max(0)
        }
    }

    pub fn to_1d(&self) -> usize {
        ((self.y * WIDTH as isize) + self.x) as usize
    }
}

#[allow(unused)]
impl Screen {
    pub fn new() -> Self {
        Screen { pixels: vec![0; WIDTH * HEIGHT] , color: RGB::new(0, 0, 0) }
    }

    pub fn set_color(&mut self, rgb: RGB) {
        self.color = rgb
    }

    pub fn clear(&mut self) {
        self.pixels.fill(self.color.to_32b());
    }
}

impl Draw {
    #[allow(unused)]
    pub fn point(screen: &mut Screen, pos: ScreenCoord, color: &RGB) {
        screen.pixels[pos.to_1d()] = color.to_32b();
    }

    #[allow(unused)]
    pub fn square(screen: &mut Screen, pos: ScreenCoord, size: u8, color: &RGB) {
        let mut border: f32 = size as f32;
        border = border / 2.0;
        border = border.clamp(0.0, WIDTH as f32).clamp(0.0, HEIGHT as f32);

        let border: isize = border as isize;
        
        let start_x = (pos.x - border).max(0);
        let end_x = (pos.x + border).min((WIDTH - 1) as isize);

        let start_y = (pos.y - border).max(0);
        let end_y = (pos.y + border).min((HEIGHT - 1) as isize);

        let color = color.to_32b();

        for y in start_y..=end_y {
            for x in start_x..=end_x {
                screen.pixels[ScreenCoord::new(x, y).to_1d()] = color;
            }
        }
    }
    
    #[allow(unused)]
    pub fn line(screen: &mut Screen, p1: ScreenCoord, p2: ScreenCoord, color: &RGB) {
        let (mut x, mut y) = (p1.x, p1.y);
        let (dx, dy) = (p2.x - p1.x, p2.y - p1.y);
        let steps = dx.abs().max(dy.abs());
        
        let color = color.to_32b();
        for i in 0..=steps {
            let t = if steps == 0 { 0.0 } else { i as f32 / steps as f32 };
            x = p1.x + (dx as f32 * t) as isize;
            y = p1.y + (dy as f32 * t) as isize;
            screen.pixels[ScreenCoord::new(x, y).to_1d()] = color;
        }
    }
}