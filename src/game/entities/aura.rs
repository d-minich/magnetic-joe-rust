use glm::{vec3, Vec2, Vec3};
use lazy_static::lazy_static;

use crate::geometry::circle;
use crate::vulkan::color_pipeline;

lazy_static! {
    static ref AURA_INNER_COLOR: Vec3 = vec3(0.5, 0.5, 1.);
    static ref AURA_MIDDLE_COLOR: Vec3 = vec3(0.25, 0.25, 1.);
    static ref AURA_OUTER_COLOR: Vec3 = vec3(0.125, 0.125, 1.);
}

const AURA_INNER_RADIUS: f32 = 12.5 + 1.;
const AURA_MIDDLE_RADIUS: f32 = 12.5 + 3.;
const AURA_OUTER_RADIUS: f32 = 12.5 + 5.;

pub struct Aura;

impl Aura {
    pub fn get_vertices(pos: Vec2) -> Vec<color_pipeline::Vertex> {
        let vertices_inner_aura =
            color_pipeline::verts(circle(pos, AURA_INNER_RADIUS).coords(), *AURA_INNER_COLOR);
        let vertices_middle_aura =
            color_pipeline::verts(circle(pos, AURA_MIDDLE_RADIUS).coords(), *AURA_MIDDLE_COLOR);
        let vertices_outer_aura =
            color_pipeline::verts(circle(pos, AURA_OUTER_RADIUS).coords(), *AURA_OUTER_COLOR);
        return vec![
            vertices_outer_aura,
            vertices_middle_aura,
            vertices_inner_aura,
        ]
        .concat();
    }
}
