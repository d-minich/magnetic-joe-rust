use std::collections::HashMap;
use std::io::Read;

use glm::{vec2, Vec2};

use crate::vulkan::Vulkan;

use super::metadata::{load_metadata, SpriteInfo};
use super::vulkan::{create_vulkan_resources, VulkanResources};
use super::Sprite;

pub struct Atlas {
    pub vulkan_resources: VulkanResources,
    sprites_map: HashMap<String, Sprite>,
}

impl Atlas {
    pub fn new<R: Read>(vulkan: &Vulkan, mut image_reader: R, metadata_reader: R) -> Self {
        // read image
        let mut image_bytes = Vec::new();
        image_reader
            .read_to_end(&mut image_bytes)
            .expect("Failed to read image data");
        let image = image::load_from_memory(&image_bytes)
            .expect("Failed to parse image data")
            .to_rgba8();
        let size = vec2(image.width() as f32, image.height() as f32);
        // create vulkan resources
        let vulkan_resources = create_vulkan_resources(vulkan, &image);
        // get separate sprites
        let metadata = load_metadata(metadata_reader);
        let sprites_map = Self::to_relative_sprites(size, metadata);
        // create atlas
        return Self {
            vulkan_resources,
            sprites_map,
        };
    }

    pub fn get_sprite(&self, name: &str) -> &Sprite {
        return self.sprites_map.get(name).expect("Sprite not found");
    }

    pub fn destroy(&mut self, vulkan: &Vulkan) {
        self.vulkan_resources.destroy(vulkan);
    }

    fn to_relative_sprites(
        size: Vec2,
        metadata: Vec<SpriteInfo>,
    ) -> HashMap<String, super::Sprite> {
        let mut relative_sprites = HashMap::new();
        for sprite in metadata.iter() {
            relative_sprites.insert(
                sprite.name.clone(),
                super::Sprite {
                    pos: vec2(sprite.x as f32 / size.x, sprite.y as f32 / size.y),
                    size: vec2(sprite.width as f32 / size.x, sprite.height as f32 / size.y),
                    size_px: vec2(sprite.width as f32, sprite.height as f32),
                },
            );
        }
        return relative_sprites;
    }
}
