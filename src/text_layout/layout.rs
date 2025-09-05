use crate::geometry::Rectangle;
use crate::vulkan::text_pipeline;
use crate::MtsdfAtlas;

use super::line::Line;

pub struct Layout;

impl Layout {
    pub fn get_vertices(
        mtsdf_atlas: &MtsdfAtlas,
        text: &str,
        size: f32,
        rect: Rectangle,
    ) -> Vec<text_pipeline::Vertex> {
        let space_width = mtsdf_atlas.glyphs_map.get(&' ').unwrap().advance * size;

        let mut lines = vec![];

        // collect lines
        let mut line = Line::new(&mtsdf_atlas, size);
        // split line in words
        for word in text.split_whitespace() {
            if line.width + space_width + line.word_width(word) > rect.size.x {
                lines.push(line);
                line = Line::new(&mtsdf_atlas, size);
            }
            line.add_word(word, space_width);
        }
        lines.push(line);

        // adjust and flatten vertices
        let len_lines = lines.len();
        let mut vertices = vec![];
        for (i, line) in lines.into_iter().enumerate() {
            let mut line_vertices = line.vertices;
            line_vertices = Self::center_horizontally(line_vertices, line.width);
            line_vertices = Self::adjust_position(
                line_vertices,
                glm::vec2(0., i as f32 * mtsdf_atlas.line_height * size - 10.),
            );
            vertices.extend(line_vertices);
        }
        vertices = Self::center_vertically(
            vertices,
            mtsdf_atlas.line_height * size as f32 * len_lines as f32,
        );
        vertices = Self::adjust_position(vertices, rect.pos);

        return vertices;
    }

    fn center_horizontally(
        vertices: Vec<text_pipeline::Vertex>,
        total_height: f32,
    ) -> Vec<text_pipeline::Vertex> {
        return vertices
            .into_iter()
            .map(|mut v| {
                v.position.x -= total_height / 2.;
                v
            })
            .collect();
    }

    fn center_vertically(
        vertices: Vec<text_pipeline::Vertex>,
        total_height: f32,
    ) -> Vec<text_pipeline::Vertex> {
        return vertices
            .into_iter()
            .map(|mut v| {
                v.position.y -= total_height / 2.;
                v
            })
            .collect();
    }

    fn adjust_position(
        vertices: Vec<text_pipeline::Vertex>,
        pos: glm::Vec2,
    ) -> Vec<text_pipeline::Vertex> {
        return vertices
            .into_iter()
            .map(|mut v| {
                v.position.x += pos.x;
                v.position.y += pos.y;
                v
            })
            .collect();
    }
}
