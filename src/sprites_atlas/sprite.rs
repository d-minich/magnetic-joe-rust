use glm::{vec2, Vec2};

#[derive(Clone, Copy)]
pub struct Sprite {
    pub pos: Vec2,
    pub size: Vec2,
    pub size_px: Vec2,
}

impl Sprite {
    pub fn get_tex_coords(&self) -> Vec<Vec2> {
        return vec![
            vec2(
                self.pos.x + self.size.x * 0.01,
                self.pos.y + self.size.y * 0.01,
            ),
            vec2(
                self.pos.x + self.size.x * 0.99,
                self.pos.y + self.size.y * 0.01,
            ),
            vec2(
                self.pos.x + self.size.x * 0.98,
                self.pos.y + self.size.y * 0.98,
            ),
            vec2(
                self.pos.x + self.size.x * 0.98,
                self.pos.y + self.size.y * 0.98,
            ),
            vec2(
                self.pos.x + self.size.x * 0.01,
                self.pos.y + self.size.y * 0.98,
            ),
            vec2(
                self.pos.x + self.size.x * 0.01,
                self.pos.y + self.size.y * 0.01,
            ),
        ];
    }
}
