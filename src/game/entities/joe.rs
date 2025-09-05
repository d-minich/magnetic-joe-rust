use glm::{vec2, Vec2};
use lazy_static::lazy_static;

use crate::geometry::rect;
use crate::vulkan::texture_pipeline;
use crate::SpritesAtlas;

lazy_static! {
    static ref JOE_SIZE: Vec2 = vec2(24., 24.);
}

const JOE_UP_SPRITE_NAME: &str = "fig_s60";
const JOE_DOWN_SPRITE_NAME: &str = "fig2_s60";

pub struct Joe;

impl Joe {
    pub fn get_vertices(pos: Vec2, sprites_atlas: &SpritesAtlas) -> Vec<texture_pipeline::Vertex> {
        let mut vertices = Vec::new();
        let sprite_up = sprites_atlas
            .get_sprite(JOE_UP_SPRITE_NAME)
            .as_sprites_row(8);
        for i in 0..8 {
            vertices.extend(texture_pipeline::verts(
                rect(pos, *JOE_SIZE).coords(),
                sprite_up.get_sprite_from_row(i).get_tex_coords(),
            ));
        }
        let sprite_down = sprites_atlas
            .get_sprite(JOE_DOWN_SPRITE_NAME)
            .as_sprites_row(8);
        for i in 0..8 {
            vertices.extend(texture_pipeline::verts(
                rect(pos, *JOE_SIZE).coords(),
                sprite_down.get_sprite_from_row(i).get_tex_coords(),
            ));
        }
        return vertices;
    }

    pub fn get_nvertices() -> usize {
        return 6;
    }

    pub fn get_offset(angle: u32) -> u32 {
        return Self::get_nvertices() as u32 * (angle / 4);
    }
}
