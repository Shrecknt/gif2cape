pub const FRONT: Rect = Rect::new(1, 1, 10, 16);
pub const BACK: Rect = Rect::new(12, 1, 10, 16);
pub const LEFT: Rect = Rect::new(11, 1, 1, 16);
pub const RIGHT: Rect = Rect::new(0, 1, 1, 16);
pub const TOP: Rect = Rect::new(1, 0, 10, 1);
pub const BOTTOM: Rect = Rect::new(11, 0, 10, 1);

pub const ELYTRA_COMPONENTS: [Rect; 12] = [
    Rect::new(32, 0, 2, 2),
    Rect::new(35, 0, 6, 1),
    Rect::new(34, 2, 8, 2),
    Rect::new(35, 4, 7, 7),
    Rect::new(36, 11, 6, 5),
    Rect::new(37, 16, 5, 3),
    Rect::new(38, 19, 4, 2),
    Rect::new(39, 21, 3, 1),
    Rect::new(42, 11, 4, 11),
    Rect::new(42, 7, 3, 4),
    Rect::new(42, 3, 1, 4),
    Rect::new(43, 4, 1, 3),
];
pub const ELYTRA_GREEDY: Rect = Rect::new(32, 0, 14, 22);

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    pub const fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub const fn scaled(&self, by: u32) -> Self {
        Self {
            x: self.x * by,
            y: self.y * by,
            width: self.width * by,
            height: self.height * by,
        }
    }

    pub fn pixels(&self) -> impl Iterator<Item = (u32, u32)> {
        let y_iter = self.y..(self.y + self.height);
        let x_iter = self.x..(self.x + self.width);
        y_iter.flat_map(move |y| x_iter.clone().map(move |x| (x, y)))
    }
}
