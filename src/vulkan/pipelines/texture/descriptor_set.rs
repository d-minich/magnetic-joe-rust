use ash::vk;

pub fn create_descriptor_set_layout(virtual_device: &ash::Device) -> vk::DescriptorSetLayout {
    let sampler_layout_binding = vk::DescriptorSetLayoutBinding {
        binding: 0,
        descriptor_type: vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
        descriptor_count: 1,
        stage_flags: vk::ShaderStageFlags::FRAGMENT,
        ..Default::default()
    };
    let bindings = vec![sampler_layout_binding];
    let layout_info = vk::DescriptorSetLayoutCreateInfo {
        binding_count: bindings.len() as u32,
        p_bindings: bindings.as_ptr(),
        ..Default::default()
    };
    return unsafe {
        virtual_device
            .create_descriptor_set_layout(&layout_info, None)
            .expect("Failed to create descriptor set layout")
    };
}

pub fn create_descriptor_set(
    virtual_device: &ash::Device,
    descriptor_pool: vk::DescriptorPool,
    descriptor_set_layout: vk::DescriptorSetLayout,
    image_view: vk::ImageView,
    sampler: vk::Sampler,
) -> vk::DescriptorSet {
    let allocate_info = vk::DescriptorSetAllocateInfo {
        descriptor_pool: descriptor_pool,
        descriptor_set_count: 1,
        p_set_layouts: &descriptor_set_layout,
        ..Default::default()
    };
    let set = unsafe {
        virtual_device
            .allocate_descriptor_sets(&allocate_info)
            .expect("Failed to allocate descriptor set")[0]
    };
    let mut descriptor_writes = Vec::new();
    // Texture
    let image_info = vk::DescriptorImageInfo {
        image_layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
        image_view,
        sampler,
    };
    let image_descriptor_write = vk::WriteDescriptorSet {
        dst_set: set,
        dst_binding: 0,
        descriptor_count: 1,
        descriptor_type: vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
        p_image_info: &image_info,
        ..Default::default()
    };
    descriptor_writes.push(image_descriptor_write);
    unsafe {
        virtual_device.update_descriptor_sets(&descriptor_writes, &[]);
    }
    return set;
}
