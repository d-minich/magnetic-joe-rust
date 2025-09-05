use glm::{vec2, Vec2};

#[derive(Clone, Copy)]
pub struct Bounds {
    pub left: f32,
    pub bottom: f32,
    pub right: f32,
    pub top: f32,
}

pub struct Glyph {
    pub advance: f32,
    pub plane_bounds: Option<Bounds>,
    pub atlas_bounds: Option<Bounds>,
}

impl Glyph {
    pub fn get_glyph_coords(&self, pos: Vec2, size: f32, line_height: f32) -> Vec<Vec2> {
        let plane_bounds = self
            .plane_bounds
            .expect("Plane bounds must be set for glyphs");
        return vec![
            vec2(
                pos.x + plane_bounds.left * size,
                line_height - plane_bounds.top * size,
            ),
            vec2(
                pos.x + plane_bounds.right * size,
                line_height - plane_bounds.top * size,
            ),
            vec2(
                pos.x + plane_bounds.right * size,
                line_height - plane_bounds.bottom * size,
            ),
            vec2(
                pos.x + plane_bounds.right * size,
                line_height - plane_bounds.bottom * size,
            ),
            vec2(
                pos.x + plane_bounds.left * size,
                line_height - plane_bounds.bottom * size,
            ),
            vec2(
                pos.x + plane_bounds.left * size,
                line_height - plane_bounds.top * size,
            ),
        ];
    }

    pub fn get_mtsdf_coords(&self) -> Vec<Vec2> {
        let atlas_bounds = self
            .atlas_bounds
            .expect("Atlas bounds must be set for glyphs");
        return vec![
            vec2(atlas_bounds.left, 1. - atlas_bounds.top),
            vec2(atlas_bounds.right, 1. - atlas_bounds.top),
            vec2(atlas_bounds.right, 1. - atlas_bounds.bottom),
            vec2(atlas_bounds.right, 1. - atlas_bounds.bottom),
            vec2(atlas_bounds.left, 1. - atlas_bounds.bottom),
            vec2(atlas_bounds.left, 1. - atlas_bounds.top),
        ];
    }
}
