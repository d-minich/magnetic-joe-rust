use std::collections::HashMap;
use std::io::Read;

use crate::Vulkan;

use super::{create_vulkan_resources, VulkanResources};
use super::{load_metadata, Metadata};
use super::{Bounds, Glyph};

pub struct Atlas {
    pub line_height: f32,
    pub glyphs_map: HashMap<char, Glyph>,
    pub vulkan_resources: VulkanResources,
}

impl<'new> Atlas {
    pub fn new<R: Read>(vulkan: &Vulkan, mut image_reader: R, metadata_reader: R) -> Self {
        // read image
        let mut image_bytes = Vec::new();
        image_reader
            .read_to_end(&mut image_bytes)
            .expect("Failed to read image data");
        let image = image::load_from_memory(&image_bytes)
            .expect("Failed to parse image data")
            .to_rgba8();
        // create vulkan resources
        let vulkan_resources = create_vulkan_resources(vulkan, image);
        // get separate sprites
        let metadata = load_metadata(metadata_reader);
        let glyphs_map = Self::to_relative_glyphs(&metadata);
        // create atlas
        return Self {
            line_height: metadata.metrics.line_height,
            vulkan_resources,
            glyphs_map,
        };
    }

    pub fn destroy(&mut self, vulkan: &Vulkan) {
        self.vulkan_resources.destroy(vulkan);
    }

    // Just want to make atlas glyph atlas bounds in relative coordinates
    fn to_relative_glyphs(metadata: &Metadata) -> HashMap<char, Glyph> {
        let mut relative_sprites = HashMap::new();
        for glyph in metadata.glyphs.iter() {
            if glyph.plane_bounds.is_none() {
                // process space glyph
                relative_sprites.insert(
                    glyph.unicode as u8 as char,
                    Glyph {
                        advance: glyph.advance,
                        plane_bounds: None,
                        atlas_bounds: None,
                    },
                );
            } else {
                let plane_bounds = glyph.plane_bounds.as_ref().unwrap();
                let atlas_bounds = glyph.atlas_bounds.as_ref().unwrap();
                relative_sprites.insert(
                    glyph.unicode as u8 as char,
                    Glyph {
                        advance: glyph.advance,
                        plane_bounds: Some(Bounds {
                            left: plane_bounds.left,
                            bottom: plane_bounds.bottom,
                            right: plane_bounds.right,
                            top: plane_bounds.top,
                        }),
                        atlas_bounds: Some(Bounds {
                            left: atlas_bounds.left / metadata.atlas.width as f32,
                            bottom: atlas_bounds.bottom / metadata.atlas.height as f32,
                            right: atlas_bounds.right / metadata.atlas.width as f32,
                            top: atlas_bounds.top / metadata.atlas.height as f32,
                        }),
                    },
                );
            }
        }
        return relative_sprites;
    }
}
