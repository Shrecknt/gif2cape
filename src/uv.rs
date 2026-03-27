use crate::constants::Rect;

#[derive(clap::ValueEnum, Debug, Clone, Copy)]
pub enum Rotation {
    #[value(name = "0")]
    R0,
    #[value(name = "90")]
    R90,
    #[value(name = "180")]
    R180,
    #[value(name = "270")]
    R270,
}

#[derive(Debug, Clone, Copy)]
pub struct Scale {
    pub x_num: u32,
    pub x_den: u32,
    pub y_num: u32,
    pub y_den: u32,
}

impl Scale {
    pub fn identity() -> Self {
        Self {
            x_num: 1,
            x_den: 1,
            y_num: 1,
            y_den: 1,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct UvMapper {
    pub source: Rect,
    pub target: Rect,
    pub rotation: Rotation,
    pub scale: Scale,
    pub mirror: (bool, bool),
}

impl UvMapper {
    pub fn new(
        source: Rect,
        target: Rect,
        rotation: Rotation,
        scale: Scale,
        mirror: (bool, bool),
    ) -> Self {
        Self {
            source,
            target,
            rotation,
            scale,
            mirror,
        }
    }

    pub fn map(&self, u: u32, v: u32) -> (u32, u32) {
        let mut x = u.saturating_sub(self.source.x);
        let mut y = v.saturating_sub(self.source.y);

        x = x.min(self.source.width);
        y = y.min(self.source.height);

        if self.mirror.0 {
            x = self.source.width - 1 - x;
        }
        if self.mirror.1 {
            y = self.source.height - 1 - y;
        }

        let (mut rx, mut ry, rw, rh) = match self.rotation {
            Rotation::R0 => (x, y, self.source.width, self.source.height),
            Rotation::R90 => (
                y,
                self.source.width - 1 - x,
                self.source.height,
                self.source.width,
            ),
            Rotation::R180 => (
                self.source.width - 1 - x,
                self.source.height - 1 - y,
                self.source.width,
                self.source.height,
            ),
            Rotation::R270 => (
                self.source.height - 1 - y,
                x,
                self.source.height,
                self.source.width,
            ),
        };

        rx = rx * self.scale.x_num / self.scale.x_den;
        ry = ry * self.scale.y_num / self.scale.y_den;

        let scaled_w = rw * self.scale.x_num / self.scale.x_den;
        let scaled_h = rh * self.scale.y_num / self.scale.y_den;

        if scaled_w == 0 || scaled_h == 0 {
            return (self.target.x, self.target.y);
        }

        let tx = self.target.x + (rx * self.target.width) / scaled_w;
        let ty = self.target.y + (ry * self.target.height) / scaled_h;

        (tx, ty)
    }
}
