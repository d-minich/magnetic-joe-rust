use glm::vec2;

use crate::geometry::{rect, Rectangle, X, Y};
use crate::vulkan::texture_pipeline;
use crate::SpritesAtlas;

use super::super::level::{Layout as LevelLayout, Setting as LevelSetting};

const BLOCKS1_SPRITE_NAME: &str = "set1";
const BLOCKS2_SPRITE_NAME: &str = "set2";
const BLOCKS3_SPRITE_NAME: &str = "set3";

pub struct LevelBlocks {}

impl LevelBlocks {
    pub fn get_vertices(
        setting: LevelSetting,
        screen: Rectangle,
        layout: &LevelLayout,
        sprites_atlas: &SpritesAtlas,
    ) -> Vec<texture_pipeline::Vertex> {
        let sprite = match setting {
            LevelSetting::Summer => sprites_atlas.get_sprite(BLOCKS1_SPRITE_NAME),
            LevelSetting::City => sprites_atlas.get_sprite(BLOCKS2_SPRITE_NAME),
            LevelSetting::Winter => sprites_atlas.get_sprite(BLOCKS3_SPRITE_NAME),
        };
        let mut vertices: Vec<texture_pipeline::Vertex> = Vec::new();
        for j in 0..layout.height {
            for i in 0..layout.width {
                let tile = layout.layout[j * layout.width + i];
                if tile == 64 {
                    continue;
                }
                let tile_sprite = sprite
                    .as_sprites_grid(8, 8)
                    .get_sprite_from_grid(tile as usize % 8, tile as usize / 8);
                let tile_vertices = texture_pipeline::verts(
                    rect(
                        screen.pos(
                            X::CenterOffset(i as f32 * 24.),
                            Y::MiddleOffset(j as f32 * 24.),
                        ),
                        vec2(24., 24.),
                    )
                    .coords(),
                    tile_sprite.get_tex_coords(),
                );
                vertices.extend(tile_vertices);
            }
        }
        return vertices;
    }
}
