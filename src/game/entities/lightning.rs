use glm;
use glm::{vec2, vec3, Vec2};
use rand::Rng;

use crate::vulkan::line_pipeline;

pub struct Lightning;

impl Lightning {
    pub fn get_nvertices() -> usize {
        return 8 + // 5 vertices first thin line
            8 + // 5 vertices second thin line
            8 * 3; // 24 vertices fat line
    }

    pub fn get_vertices(from_pos: Vec2, to_pos: Vec2) -> Vec<line_pipeline::Vertex> {
        let lightning_first = Self::get_line_vertices(from_pos, to_pos, 1);
        let lightning_second = Self::get_line_vertices(from_pos, to_pos, 1);
        let lightning_fat = Self::get_line_vertices(from_pos, to_pos, 3);
        return vec![]
            .into_iter()
            .chain(lightning_first.into_iter())
            .chain(lightning_second.into_iter())
            .chain(lightning_fat.into_iter())
            .collect();
    }

    fn get_line_vertices(from: Vec2, to: Vec2, brightness: usize) -> Vec<line_pipeline::Vertex> {
        let mut points: Vec<Vec2> = vec![vec2(0., 0.); 5];
        let part_width = (to.x - from.x) / 4.;
        let part_height = (to.y - from.y) / 4.;
        let dispersion = 6 + (4 - brightness);
        points[0] = from + Vec2::new(Self::pick_random(dispersion), Self::pick_random(dispersion));
        points[4] = to + Vec2::new(Self::pick_random(dispersion), Self::pick_random(dispersion));
        for i in 1..3 {
            points[i] = points[i - 1]
                + vec2(
                    part_width + Self::pick_random(dispersion),
                    part_height + Self::pick_random(dispersion),
                );
        }
        for i in (2..4).rev() {
            points[i] = points[i + 1]
                - vec2(
                    part_width + Self::pick_random(dispersion),
                    part_height + Self::pick_random(dispersion),
                );
        }
        let mut vertices = Vec::new();
        for i in 0..4 {
            let mut color = vec3(0.25 * brightness as f32, 0.25 * brightness as f32, 1.);
            vertices.extend(vec![
                line_pipeline::vert(points[i], color),
                line_pipeline::vert(points[i + 1], color),
            ]);
            if brightness > 1 {
                color = vec3(
                    0.25 * (brightness - 1) as f32,
                    0.25 * (brightness - 1) as f32,
                    1.,
                );
                vertices.extend(vec![
                    line_pipeline::vert(points[i] + vec2(1., 0.), color),
                    line_pipeline::vert(points[i + 1] + vec2(1., 0.), color),
                    line_pipeline::vert(points[i] - vec2(1., 0.), color),
                    line_pipeline::vert(points[i + 1] - vec2(1., 0.), color),
                ]);
            }
            if brightness > 2 {
                color = vec3(
                    0.25 * (brightness - 2) as f32,
                    0.25 * (brightness - 2) as f32,
                    1.,
                );
                vertices.extend(vec![
                    line_pipeline::vert(points[i] + vec2(1., 1.), color),
                    line_pipeline::vert(points[i + 1] + vec2(1., 1.), color),
                    line_pipeline::vert(points[i] - vec2(1., 1.), color),
                    line_pipeline::vert(points[i + 1] - vec2(1., 1.), color),
                ]);
            }
        }
        return vertices;
    }

    fn pick_random(dispersion: usize) -> f32 {
        let mut rng = rand::thread_rng();
        return rng.gen_range(0..dispersion * 2) as f32 - dispersion as f32;
    }
}
