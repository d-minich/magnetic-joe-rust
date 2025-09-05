use crate::geometry::{rect, Rectangle, X, Y};
use crate::vulkan::texture_pipeline;
use crate::SpritesAtlas;

const SPRITE_NAME: &str = "title_mini";

pub struct MenuTitle {}

impl MenuTitle {
    pub fn get_vertices(
        screen: Rectangle,
        sprites_atlas: &SpritesAtlas,
    ) -> Vec<texture_pipeline::Vertex> {
        let sprite = sprites_atlas.get_sprite(SPRITE_NAME);
        return texture_pipeline::verts(
            rect(screen.pos(X::Center, Y::TopOffset(66.)), sprite.size_px).coords(),
            sprite.get_tex_coords(),
        );
    }
}
