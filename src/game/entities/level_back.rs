use glm::vec2;

use crate::geometry::{rect, Rectangle, X, Y};
use crate::vulkan::texture_pipeline;
use crate::SpritesAtlas;

use super::super::level::Setting as LevelSetting;

pub struct LevelBack {}

const BACK1_SPRITE_NAME: &str = "back_1";
const BACK2_SPRITE_NAME: &str = "back_2";
const BACK3_SPRITE_NAME: &str = "back_3";

impl LevelBack {
    pub fn get_vertices(
        setting: LevelSetting,
        screen: Rectangle,
        sprites_atlas: &SpritesAtlas,
    ) -> Vec<texture_pipeline::Vertex> {
        let sprite = match setting {
            LevelSetting::Summer => sprites_atlas.get_sprite(BACK1_SPRITE_NAME),
            LevelSetting::City => sprites_atlas.get_sprite(BACK2_SPRITE_NAME),
            LevelSetting::Winter => sprites_atlas.get_sprite(BACK3_SPRITE_NAME),
        };
        let mut vertices = Vec::new();
        vertices.extend(texture_pipeline::verts(
            rect(
                screen.pos(X::Center, Y::MiddleOffset(-sprite.size_px.y * 2.5)),
                vec2(sprite.size_px.x * 11., sprite.size_px.y * 4.),
            )
            .coords(),
            vec![
                vec2(
                    sprite.pos.x + sprite.size.x * 0.01,
                    sprite.pos.y + sprite.size.y * 0.01,
                );
                6
            ],
        ));
        for i in -5..5 {
            vertices.extend(texture_pipeline::verts(
                rect(
                    screen.pos(X::CenterOffset(i as f32 * sprite.size_px.x), Y::Middle),
                    sprite.size_px,
                )
                .coords(),
                sprite.get_tex_coords(),
            ));
        }
        vertices.extend(texture_pipeline::verts(
            rect(
                screen.pos(X::Center, Y::MiddleOffset(sprite.size_px.y * 2.5)),
                vec2(sprite.size_px.x * 11., sprite.size_px.y * 4.),
            )
            .coords(),
            vec![
                vec2(
                    sprite.pos.x + sprite.size.x * 0.01,
                    sprite.pos.y + sprite.size.y * 0.98,
                );
                6
            ],
        ));
        return vertices;
    }
}
