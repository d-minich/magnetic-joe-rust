use ash::vk;

use super::buffer::{copy_buffer_to_image, create_buffer};
use super::command_pool::{begin_single_time_commands, end_single_time_commands};
use super::memory::find_memory_type;
use super::statics::StaticResources;

pub fn create_image(
    instance: &ash::Instance,
    physical_device: vk::PhysicalDevice,
    virtual_device: &ash::Device,
    width: u32,
    height: u32,
    format: vk::Format,
    tiling: vk::ImageTiling,
    usage: vk::ImageUsageFlags,
    properties: vk::MemoryPropertyFlags,
) -> (vk::Image, vk::DeviceMemory) {
    let image_create_info = vk::ImageCreateInfo {
        image_type: vk::ImageType::TYPE_2D,
        format,
        extent: vk::Extent3D {
            width,
            height,
            depth: 1,
        },
        mip_levels: 1,
        array_layers: 1,
        tiling,
        initial_layout: vk::ImageLayout::UNDEFINED,
        usage,
        sharing_mode: vk::SharingMode::EXCLUSIVE,
        samples: vk::SampleCountFlags::TYPE_1,
        ..Default::default()
    };
    let image = unsafe {
        virtual_device
            .create_image(&image_create_info, None)
            .unwrap()
    };
    let memory_requirements = unsafe { virtual_device.get_image_memory_requirements(image) };
    let alloc_info = vk::MemoryAllocateInfo {
        allocation_size: memory_requirements.size,
        memory_type_index: find_memory_type(
            instance,
            physical_device,
            memory_requirements,
            properties,
        ),
        ..Default::default()
    };
    let image_memory = unsafe { virtual_device.allocate_memory(&alloc_info, None).unwrap() };
    unsafe {
        virtual_device
            .bind_image_memory(image, image_memory, 0)
            .unwrap()
    };
    return (image, image_memory);
}

pub fn create_texture_image(
    instance: &ash::Instance,
    physical_device: vk::PhysicalDevice,
    virtual_device: &ash::Device,
    command_pool: vk::CommandPool,
    queue: vk::Queue,
    width: u32,
    height: u32,
    pixels: &Vec<u8>,
    format: vk::Format,
) -> (vk::Image, vk::DeviceMemory) {
    let image_buffer_size = (std::mem::size_of::<u8>() * pixels.len()) as vk::DeviceSize;
    let (staging_buffer, staging_buffer_memory) = create_buffer(
        instance,
        physical_device,
        virtual_device,
        pixels.len() as vk::DeviceSize,
        vk::BufferUsageFlags::TRANSFER_SRC,
        vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
    );
    unsafe {
        let data = virtual_device
            .map_memory(
                staging_buffer_memory,
                0,
                image_buffer_size,
                vk::MemoryMapFlags::empty(),
            )
            .expect("Failed to map memory");
        ::std::ptr::copy_nonoverlapping(
            pixels.as_ptr() as *mut std::ffi::c_void,
            data,
            image_buffer_size as usize,
        );
        virtual_device.unmap_memory(staging_buffer_memory);
    }
    let (texture_image, texture_image_memory) = create_image(
        instance,
        physical_device,
        virtual_device,
        width,
        height,
        format,
        vk::ImageTiling::OPTIMAL,
        vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED,
        vk::MemoryPropertyFlags::DEVICE_LOCAL,
    );
    transition_image_layout(
        virtual_device,
        command_pool,
        queue,
        texture_image,
        vk::ImageLayout::UNDEFINED,
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
    );
    copy_buffer_to_image(
        virtual_device,
        command_pool,
        queue,
        staging_buffer,
        texture_image,
        width,
        height,
    );
    transition_image_layout(
        virtual_device,
        command_pool,
        queue,
        texture_image,
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
        vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
    );
    unsafe {
        virtual_device.destroy_buffer(staging_buffer, None);
        virtual_device.free_memory(staging_buffer_memory, None);
    }
    return (texture_image, texture_image_memory);
}

fn transition_image_layout(
    virtual_device: &ash::Device,
    command_pool: vk::CommandPool,
    queue: vk::Queue,
    image: vk::Image,
    old_layout: vk::ImageLayout,
    new_layout: vk::ImageLayout,
) {
    let source_stage;
    let destination_stage;

    if old_layout == vk::ImageLayout::UNDEFINED
        && new_layout == vk::ImageLayout::TRANSFER_DST_OPTIMAL
    {
        source_stage = vk::PipelineStageFlags::TOP_OF_PIPE;
        destination_stage = vk::PipelineStageFlags::TRANSFER;
    } else if old_layout == vk::ImageLayout::TRANSFER_DST_OPTIMAL
        && new_layout == vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL
    {
        source_stage = vk::PipelineStageFlags::TRANSFER;
        destination_stage = vk::PipelineStageFlags::FRAGMENT_SHADER;
    } else {
        panic!("Unsupported layout transition");
    }

    unsafe {
        let command_buffer = begin_single_time_commands(virtual_device, command_pool);
        let barrier = vk::ImageMemoryBarrier {
            old_layout,
            new_layout,
            src_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
            dst_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
            image,
            subresource_range: vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            },
            ..Default::default()
        };
        virtual_device.cmd_pipeline_barrier(
            command_buffer,
            source_stage,
            destination_stage,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[barrier],
        );
        end_single_time_commands(virtual_device, command_pool, queue, command_buffer);
    }
}

pub fn create_texture_sampler(
    instance: &ash::Instance,
    physical_device: vk::PhysicalDevice,
    virtual_device: &ash::Device,
) -> vk::Sampler {
    let device_properties = unsafe { instance.get_physical_device_properties(physical_device) };
    let create_info = vk::SamplerCreateInfo {
        mag_filter: vk::Filter::LINEAR,
        min_filter: vk::Filter::LINEAR,
        address_mode_u: vk::SamplerAddressMode::CLAMP_TO_EDGE,
        address_mode_v: vk::SamplerAddressMode::CLAMP_TO_EDGE,
        address_mode_w: vk::SamplerAddressMode::CLAMP_TO_EDGE,
        anisotropy_enable: vk::TRUE,
        max_anisotropy: device_properties.limits.max_sampler_anisotropy,
        border_color: vk::BorderColor::INT_OPAQUE_BLACK,
        unnormalized_coordinates: vk::FALSE,
        compare_enable: vk::FALSE,
        compare_op: vk::CompareOp::ALWAYS,
        mipmap_mode: vk::SamplerMipmapMode::LINEAR,
        mip_lod_bias: 0.,
        min_lod: 0.,
        max_lod: 0.,
        ..Default::default()
    };
    let sampler = unsafe {
        virtual_device
            .create_sampler(&create_info, None)
            .expect("Failed to create sampler")
    };
    return sampler;
}

impl StaticResources {
    pub fn create_texture_image(
        &self,
        width: u32,
        height: u32,
        pixels: &Vec<u8>,
        format: vk::Format,
    ) -> (vk::Image, vk::DeviceMemory) {
        create_texture_image(
            &self.instance,
            self.physical_device,
            &self.virtual_device,
            self.command_pool,
            self.queue,
            width,
            height,
            pixels,
            format,
        )
    }

    pub fn create_texture_sampler(&self) -> vk::Sampler {
        create_texture_sampler(&self.instance, self.physical_device, &self.virtual_device)
    }
}
