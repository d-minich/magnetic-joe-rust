use glm::{vec2, Vec2};

use super::sprite::Sprite;

pub struct Grid {
    size: Vec2,
    sprite: Sprite,
}

impl Sprite {
    pub fn as_sprites_grid(self, cols: usize, rows: usize) -> Grid {
        return Grid {
            size: vec2(cols as f32, rows as f32),
            sprite: self,
        };
    }

    pub fn as_sprites_row(self, cols: usize) -> Grid {
        return self.as_sprites_grid(cols, 1);
    }

    pub fn as_sprites_column(self, rows: usize) -> Grid {
        return self.as_sprites_grid(1, rows);
    }
}

impl Grid {
    pub fn get_sprite_from_grid(&self, col: usize, row: usize) -> Sprite {
        let part_size = vec2(
            self.sprite.size.x / self.size.x,
            self.sprite.size.y / self.size.y,
        );
        return Sprite {
            pos: vec2(
                self.sprite.pos.x + part_size.x * col as f32,
                self.sprite.pos.y + part_size.y * row as f32,
            ),
            size: part_size,
            size_px: vec2(
                self.sprite.size_px.x / self.size.x,
                self.sprite.size_px.y / self.size.y as f32,
            ),
        };
    }

    pub fn get_sprite_from_row(&self, col: usize) -> Sprite {
        return self.get_sprite_from_grid(col, 0);
    }

    pub fn get_sprite_from_column(&self, row: usize) -> Sprite {
        return self.get_sprite_from_grid(0, row);
    }
}
