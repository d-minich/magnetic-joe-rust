use crate::geometry::{rect, Rectangle, X, Y};
use crate::vulkan::texture_pipeline;
use crate::SpritesAtlas;

const SPRITE_NAME: &str = "options";

pub struct MenuBack {}

impl MenuBack {
    pub fn get_vertices(
        screen: Rectangle,
        sprites_atlas: &SpritesAtlas,
    ) -> Vec<texture_pipeline::Vertex> {
        let sprite = sprites_atlas.get_sprite(SPRITE_NAME);
        return texture_pipeline::verts(
            rect(screen.pos(X::Center, Y::Middle), sprite.size_px).coords(),
            sprite.get_tex_coords(),
        );
    }
}
