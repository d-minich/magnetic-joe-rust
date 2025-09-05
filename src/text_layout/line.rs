use crate::vulkan::text_pipeline;
use crate::MtsdfAtlas;

const TEXT_SPACING: f32 = 1.075;

pub struct Line<'line> {
    pub vertices: Vec<text_pipeline::Vertex>,
    pub width: f32,

    atlas: &'line MtsdfAtlas,
    offset: f32,
    size: f32,
}

impl<'line> Line<'line> {
    pub fn new(atlas: &'line MtsdfAtlas, size: f32) -> Self {
        return Self {
            atlas: atlas,
            vertices: vec![],
            offset: 0.,
            width: 0.,
            size,
        };
    }

    pub fn add_word(&mut self, word: &str, space_width: f32) {
        if self.width > 0. {
            self.offset += space_width;
            self.width += space_width;
        }
        for c in word.chars() {
            let glyph = self.atlas.glyphs_map.get(&c).unwrap();
            self.vertices.extend(text_pipeline::verts(
                glyph.get_glyph_coords(
                    glm::vec2(self.offset, 0.),
                    self.size,
                    self.atlas.line_height * self.size,
                ),
                glyph.get_mtsdf_coords(),
            ));
            self.offset += glyph.advance * self.size * TEXT_SPACING;
            self.width += glyph.advance * self.size * TEXT_SPACING;
        }
    }

    pub fn word_width(&self, word: &str) -> f32 {
        let mut width = self.width;
        for c in word.chars() {
            let glyph = self.atlas.glyphs_map.get(&c).unwrap();
            width += glyph.advance * self.size * TEXT_SPACING;
        }
        return width;
    }
}
