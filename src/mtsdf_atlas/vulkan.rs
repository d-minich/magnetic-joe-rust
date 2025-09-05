//! This file provides a function to create Vulkan resources for mtsdf atlas
use ash::vk;
use image::RgbaImage;

use crate::vulkan::text_pipeline;
use crate::vulkan::Vulkan;

const IMAGE_FORMAT: vk::Format = vk::Format::R8G8B8A8_UNORM;

pub struct VulkanResources {
    pub descriptor_set: vk::DescriptorSet,

    image: vk::Image,
    image_memory: vk::DeviceMemory,
    image_view: vk::ImageView,
    image_sampler: vk::Sampler,
}

pub fn create_vulkan_resources(vulkan: &Vulkan, image: RgbaImage) -> VulkanResources {
    let (width, height) = image.dimensions();
    let pixels = image.iter().cloned().collect();
    let (sprites_image, sprites_image_memory) =
        vulkan.create_texture_image(width, height, &pixels, IMAGE_FORMAT);
    let sprites_image_view = vulkan.create_image_view(&sprites_image, IMAGE_FORMAT);
    let sprites_image_sampler = vulkan.create_texture_sampler();
    let sprites_descriptor_set = text_pipeline::create_descriptor_set(
        &vulkan.virtual_device,
        vulkan.descriptor_pool,
        vulkan.texture_descriptor_set_layout,
        sprites_image_view,
        sprites_image_sampler,
    );
    return VulkanResources {
        image: sprites_image,
        image_memory: sprites_image_memory,
        image_view: sprites_image_view,
        image_sampler: sprites_image_sampler,
        descriptor_set: sprites_descriptor_set,
    };
}

impl VulkanResources {
    pub fn destroy(&mut self, vulkan: &Vulkan) {
        unsafe {
            vulkan
                .virtual_device
                .destroy_image_view(self.image_view, None);
            vulkan
                .virtual_device
                .destroy_sampler(self.image_sampler, None);
            vulkan.virtual_device.free_memory(self.image_memory, None);
            vulkan.virtual_device.destroy_image(self.image, None);
        }
    }
}
