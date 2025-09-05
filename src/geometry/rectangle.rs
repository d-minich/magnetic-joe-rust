use glm::{vec2, Vec2};

use super::{X, Y};

#[derive(Clone, Copy)]
pub struct Rectangle {
    pub pos: Vec2,
    pub size: Vec2,
}

impl Rectangle {
    pub fn new(pos: Vec2, size: Vec2) -> Self {
        return Self { pos, size };
    }

    pub fn pos(&self, x: X, y: Y) -> Vec2 {
        let x = match x {
            X::Left => self.pos.x - self.size.x / 2.,
            X::LeftOffset(off) => self.pos.x - self.size.x / 2. + off,
            X::LeftOffsetPercent(p) => self.pos.x - self.size.x / 2. + p * self.size.x,
            X::Center => self.pos.x,
            X::CenterOffset(off) => self.pos.x + off,
            X::CenterOffsetPercent(p) => self.pos.x + p * self.size.x,
            X::Right => self.pos.x + self.size.x / 2.,
            X::RightOffset(off) => self.pos.x + self.size.x / 2. - off,
            X::RightOffsetPercent(p) => self.pos.x + self.size.x / 2. - p * self.size.x,
        };
        let y = match y {
            Y::Top => self.pos.y - self.size.y / 2.,
            Y::TopOffset(off) => self.pos.y - self.size.y / 2. + off,
            Y::TopOffsetPercent(p) => self.pos.y - self.size.y / 2. + p * self.size.y,
            Y::Middle => self.pos.y,
            Y::MiddleOffset(off) => self.pos.y + off,
            Y::MiddleOffsetPercent(p) => self.pos.y + p * self.size.y,
            Y::Bottom => self.pos.y + self.size.y / 2.,
            Y::BottomOffset(off) => self.pos.y + self.size.y / 2. - off,
            Y::BottomOffsetPercent(p) => self.pos.y + self.size.y / 2. - p * self.size.y,
        };
        return vec2(x, y);
    }

    pub fn coords(&self) -> Vec<Vec2> {
        return vec![
            vec2(self.pos.x - self.size.x / 2., self.pos.y - self.size.y / 2.),
            vec2(self.pos.x + self.size.x / 2., self.pos.y - self.size.y / 2.),
            vec2(self.pos.x + self.size.x / 2., self.pos.y + self.size.y / 2.),
            vec2(self.pos.x + self.size.x / 2., self.pos.y + self.size.y / 2.),
            vec2(self.pos.x - self.size.x / 2., self.pos.y + self.size.y / 2.),
            vec2(self.pos.x - self.size.x / 2., self.pos.y - self.size.y / 2.),
        ];
    }
}

pub fn rect(pos: Vec2, size: Vec2) -> Rectangle {
    return Rectangle::new(pos, size);
}
