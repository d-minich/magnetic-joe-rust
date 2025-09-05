use glm::{vec2, Vec2};

#[derive(Clone, Copy)]
pub struct Circle {
    pub pos: Vec2,
    pub radius: f32,
}

impl Circle {
    pub fn new(pos: Vec2, radius: f32) -> Self {
        return Self { pos, radius };
    }

    pub fn coords(&self) -> Vec<Vec2> {
        let segments = 32;
        let mut circle_points = Vec::new();
        for i in 0..segments {
            let angle = 2. * std::f32::consts::PI / segments as f32 * i as f32;
            let x = self.pos.x + self.radius * angle.cos();
            let y = self.pos.y + self.radius * angle.sin();
            circle_points.push(vec2(x, y));
        }
        let mut coords = Vec::new();
        for i in 0..segments {
            coords.push(self.pos);
            coords.push(circle_points[i]);
            coords.push(circle_points[(i + 1) % segments]);
        }
        return coords;
    }
}

pub fn circle(pos: Vec2, radius: f32) -> Circle {
    return Circle::new(pos, radius);
}
