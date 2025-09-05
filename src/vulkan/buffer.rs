use ash::vk;

use super::find_memory_type;
use super::{begin_single_time_commands, end_single_time_commands};

pub fn create_buffer(
    instance: &ash::Instance,
    physical_device: vk::PhysicalDevice,
    virtual_device: &ash::Device,
    size: vk::DeviceSize,
    usage: vk::BufferUsageFlags,
    properties: vk::MemoryPropertyFlags,
) -> (vk::Buffer, vk::DeviceMemory) {
    let buffer_info = vk::BufferCreateInfo {
        size,
        usage,
        sharing_mode: vk::SharingMode::EXCLUSIVE,
        ..Default::default()
    };
    let buffer = unsafe {
        virtual_device
            .create_buffer(&buffer_info, None)
            .expect("Failed to create buffer")
    };
    let requirements = unsafe { virtual_device.get_buffer_memory_requirements(buffer) };
    let memory_type_index = find_memory_type(instance, physical_device, requirements, properties);
    let memory_allocation = vk::MemoryAllocateInfo {
        allocation_size: requirements.size,
        memory_type_index,
        ..Default::default()
    };
    let buffer_memory = unsafe {
        virtual_device
            .allocate_memory(&memory_allocation, None)
            .expect("Failed to allocate buffer memory")
    };
    unsafe {
        virtual_device
            .bind_buffer_memory(buffer, buffer_memory, 0)
            .expect("Failed to bind vertex buffer memory");
    }
    return (buffer, buffer_memory);
}

pub fn copy_buffer_to_buffer(
    virtual_device: &ash::Device,
    command_pool: vk::CommandPool,
    queue: vk::Queue,
    src_buffer: vk::Buffer,
    dst_buffer: vk::Buffer,
    size: vk::DeviceSize,
) {
    unsafe {
        let commands = begin_single_time_commands(virtual_device, command_pool);
        let copy_region = vk::BufferCopy {
            size,
            ..Default::default()
        };
        virtual_device.cmd_copy_buffer(commands, src_buffer, dst_buffer, &[copy_region]);
        end_single_time_commands(virtual_device, command_pool, queue, commands);
    }
}

pub fn copy_buffer_to_image(
    virtual_device: &ash::Device,
    command_pool: vk::CommandPool,
    queue: vk::Queue,
    buffer: vk::Buffer,
    image: vk::Image,
    width: u32,
    height: u32,
) {
    unsafe {
        let commands = begin_single_time_commands(virtual_device, command_pool);
        let region = vk::BufferImageCopy {
            buffer_offset: 0,
            buffer_row_length: 0,
            buffer_image_height: 0,
            image_subresource: vk::ImageSubresourceLayers {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                mip_level: 0,
                base_array_layer: 0,
                layer_count: 1,
            },
            image_offset: vk::Offset3D { x: 0, y: 0, z: 0 },
            image_extent: vk::Extent3D {
                width,
                height,
                depth: 1,
            },
        };
        virtual_device.cmd_copy_buffer_to_image(
            commands,
            buffer,
            image,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            &[region],
        );
        end_single_time_commands(virtual_device, command_pool, queue, commands);
    }
}
