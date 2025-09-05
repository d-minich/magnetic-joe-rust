use glm::Vec2;

use crate::geometry::rect;
use crate::vulkan::texture_pipeline;
use crate::SpritesAtlas;

const STEPS: usize = 6;

const DIS_SPRITE_NAME: &str = "fig_dis";
const OVER_SPRITE_NAME: &str = "fig_over";
const CRY_SPRITE_NAME: &str = "fig_cry";

pub enum Pose {
    Dis,
    Over,
    Cry,
}

impl Pose {
    pub fn random() -> Self {
        return match rand::random::<u32>() % 3 {
            0 => Self::Dis,
            1 => Self::Over,
            _ => Self::Cry,
        };
    }
}

pub struct Animation {
    tick: u32,
    pose: Pose,
}

impl<'new> Animation {
    pub fn new(pose: Pose) -> Self {
        return Self { tick: 0, pose };
    }

    pub fn get_vertices(
        &self,
        pos: Vec2,
        sprites_atlas: &'new SpritesAtlas,
    ) -> Vec<texture_pipeline::Vertex> {
        let sprite = match self.pose {
            Pose::Dis => sprites_atlas.get_sprite(DIS_SPRITE_NAME),
            Pose::Over => sprites_atlas.get_sprite(OVER_SPRITE_NAME),
            Pose::Cry => sprites_atlas.get_sprite(CRY_SPRITE_NAME),
        }
        .as_sprites_row(STEPS);
        let mut vertices = Vec::new();
        for i in 0..STEPS {
            let sprite = sprite.get_sprite_from_row(i);
            vertices.extend(texture_pipeline::verts(
                rect(pos, sprite.size_px).coords(),
                sprite.get_tex_coords(),
            ));
        }
        return vertices;
    }

    pub fn get_nvertices(&self) -> u32 {
        return 6;
    }

    pub fn update(&mut self) {
        self.tick += 1;
    }

    pub fn get_offset(&self) -> u32 {
        let step = match self.pose {
            Pose::Dis => self.tick % 12 / 2,
            Pose::Over => {
                let step = self.tick % 22 / 2;
                if step > 5 {
                    11 - step
                } else {
                    step
                }
            }
            Pose::Cry => self.tick % 6,
        };
        return step * self.get_nvertices();
    }
}
