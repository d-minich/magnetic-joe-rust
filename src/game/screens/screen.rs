use ash::vk;
use glm::Mat4;

use crate::geometry::Rectangle;
use crate::mtsdf_atlas::MtsdfAtlas;
use crate::vulkan::Vulkan;

use super::super::{Event, Input};

pub trait Screen {
    fn process_input(
        &mut self,
        vulkan: &Vulkan,
        screen: Rectangle,
        mtsdf_atlas: &MtsdfAtlas,
        input: Input,
    ) -> Event;
    fn update(&mut self, vulkan: &Vulkan, screen: Rectangle) -> Event;
    fn write_commands(
        &self,
        vulkan: &Vulkan,
        screen: Rectangle,
        world_to_screen: Mat4,
        sprites_descriptor_set: vk::DescriptorSet,
        mtsdf_descriptor_set: vk::DescriptorSet,
    );
    fn destroy(&mut self, vulkan: &Vulkan);
}
