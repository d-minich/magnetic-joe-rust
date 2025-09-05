use glm::{vec2, Vec2};
use lazy_static::lazy_static;

use crate::geometry::rect;
use crate::vulkan::texture_pipeline;
use crate::SpritesAtlas;

lazy_static! {
    static ref ARROW_SIZE: Vec2 = vec2(13., 13.);
}

const ARROWS_SPRITE_NAME: &str = "arrows";

pub struct Arrows;

impl Arrows {
    pub fn get_vertices(
        pos_up: Vec2,
        pos_down: Vec2,
        sprites_atlas: &SpritesAtlas,
    ) -> Vec<texture_pipeline::Vertex> {
        let sprite = sprites_atlas
            .get_sprite(ARROWS_SPRITE_NAME)
            .as_sprites_column(2);
        let sprite_up = sprite.get_sprite_from_column(0);
        let sprite_down = sprite.get_sprite_from_column(1);
        let arrow_up_vertices = texture_pipeline::verts(
            rect(pos_up, *ARROW_SIZE).coords(),
            sprite_up.get_tex_coords(),
        );
        let arrow_down_vertices = texture_pipeline::verts(
            rect(pos_down, *ARROW_SIZE).coords(),
            sprite_down.get_tex_coords(),
        );
        let vertices = [arrow_up_vertices, arrow_down_vertices].concat();
        return vertices;
    }

    pub fn get_nvertices() -> usize {
        return 6;
    }
}
