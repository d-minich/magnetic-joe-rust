use ash::vk;

pub fn create_descriptor_pool(device: &ash::Device) -> vk::DescriptorPool {
    let pool_sizes = [
        vk::DescriptorPoolSize {
            ty: vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
            descriptor_count: 2,
        }, // Texture
    ];
    let create_info = vk::DescriptorPoolCreateInfo {
        pool_size_count: pool_sizes.len() as u32,
        p_pool_sizes: pool_sizes.as_ptr(),
        max_sets: 2,
        ..Default::default()
    };
    let pool = unsafe {
        device
            .create_descriptor_pool(&create_info, None)
            .expect("Failed to create descriptor pool")
    };
    return pool;
}
