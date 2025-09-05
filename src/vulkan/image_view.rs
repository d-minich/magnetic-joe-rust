use ash::vk;

use super::statics::StaticResources;

pub fn create_image_view(
    image: &vk::Image,
    virtual_device: &ash::Device,
    format: vk::Format,
) -> vk::ImageView {
    let create_info = vk::ImageViewCreateInfo {
        image: *image,
        view_type: vk::ImageViewType::TYPE_2D,
        format,
        components: vk::ComponentMapping {
            r: vk::ComponentSwizzle::IDENTITY,
            g: vk::ComponentSwizzle::IDENTITY,
            b: vk::ComponentSwizzle::IDENTITY,
            a: vk::ComponentSwizzle::IDENTITY,
        },
        subresource_range: vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        },
        ..Default::default()
    };
    return unsafe {
        virtual_device
            .create_image_view(&create_info, None)
            .unwrap()
    };
}

impl StaticResources {
    pub fn create_image_view(&self, image: &vk::Image, format: vk::Format) -> vk::ImageView {
        create_image_view(image, &self.virtual_device, format)
    }
}
