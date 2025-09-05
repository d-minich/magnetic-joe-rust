use glm::Vec2;

use crate::geometry::rect;
use crate::vulkan::texture_pipeline;
use crate::SpritesAtlas;

const STEPS: usize = 6;

const OK_SPRITE_NAME: &str = "fig_ok";
const KING_SPRITE_NAME: &str = "fig_king";
const FLAG_SPRITE_NAME: &str = "fig_flag";

pub enum Pose {
    OK,
    King,
    Flag,
}

impl Pose {
    pub fn random() -> Self {
        return match rand::random::<u32>() % 3 {
            0 => Self::OK,
            1 => Self::King,
            _ => Self::Flag,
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
            Pose::OK => sprites_atlas.get_sprite(OK_SPRITE_NAME),
            Pose::King => sprites_atlas.get_sprite(KING_SPRITE_NAME),
            Pose::Flag => sprites_atlas.get_sprite(FLAG_SPRITE_NAME),
        }
        .as_sprites_row(STEPS);
        let mut vertices = Vec::new();
        for i in 0..STEPS {
            let sprite = sprite.get_sprite_from_row(i);
            let frame_vertices = texture_pipeline::verts(
                rect(pos, sprite.size_px).coords(),
                sprite.get_tex_coords(),
            );
            vertices.extend(frame_vertices);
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
            Pose::OK => {
                let step = self.tick % 22 / 2;
                if step > 5 {
                    11 - step
                } else {
                    step
                }
            }
            Pose::King => self.tick % 12 / 2,
            Pose::Flag => self.tick % 12 / 2,
        };
        return step * self.get_nvertices();
    }
}
