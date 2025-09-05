use glm::{vec2, vec3, Vec3};

use lazy_static::lazy_static;

use crate::geometry::circle;
use crate::vulkan::color_pipeline;

const MAX_PROGRESS: usize = 320 * 3 / 4 / 16;

lazy_static! {
    static ref COLOR: Vec3 = vec3(0.85, 0.85, 0.85);
}

pub enum Direction {
    Expanding,
    Shrinking,
}

pub struct Circle {
    progress: usize,
    direction: Direction,
}

impl Circle {
    pub fn new(direction: Direction) -> Self {
        return Self {
            progress: match direction {
                Direction::Expanding => 0,
                Direction::Shrinking => MAX_PROGRESS,
            },
            direction,
        };
    }

    pub fn get_vertices(&self) -> Vec<color_pipeline::Vertex> {
        return color_pipeline::verts(
            circle(vec2(0., 0.), 16. * self.progress as f32).coords(),
            *COLOR,
        );
    }

    pub fn get_nvertices(&self) -> u32 {
        return 32 * 3;
    }

    pub fn is_complete(&self) -> bool {
        match self.direction {
            Direction::Expanding => self.progress >= MAX_PROGRESS,
            Direction::Shrinking => self.progress <= 0,
        }
    }

    pub fn update(&mut self) {
        match self.direction {
            Direction::Expanding => self.progress += 1,
            Direction::Shrinking => self.progress -= 1,
        }
    }
}
