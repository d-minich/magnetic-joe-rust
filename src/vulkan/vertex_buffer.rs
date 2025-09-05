use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::copy_nonoverlapping;

use ash::vk;

use super::statics::StaticResources;
use super::{copy_buffer_to_buffer, create_buffer};

pub fn create_const_vertex_buffer<V>(
    instance: &ash::Instance,
    physical_device: vk::PhysicalDevice,
    virtual_device: &ash::Device,
    command_pool: vk::CommandPool,
    queue: vk::Queue,
    vertices: &Vec<V>,
) -> (vk::Buffer, vk::DeviceMemory) {
    let size = (size_of::<V>() * vertices.len()) as vk::DeviceSize;
    let (staging_buffer, staging_buffer_memory) = create_buffer(
        instance,
        physical_device,
        virtual_device,
        size,
        vk::BufferUsageFlags::TRANSFER_SRC,
        vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
    );
    unsafe {
        let pointer = virtual_device
            .map_memory(staging_buffer_memory, 0, size, vk::MemoryMapFlags::empty())
            .expect("Failed to map memory");
        copy_nonoverlapping(vertices.as_ptr() as *mut c_void, pointer, size as usize);
        virtual_device.unmap_memory(staging_buffer_memory);
    }
    let (vertex_buffer, vertex_buffer_memory) = create_buffer(
        instance,
        physical_device,
        virtual_device,
        size,
        vk::BufferUsageFlags::VERTEX_BUFFER | vk::BufferUsageFlags::TRANSFER_DST,
        vk::MemoryPropertyFlags::DEVICE_LOCAL,
    );
    copy_buffer_to_buffer(
        virtual_device,
        command_pool,
        queue,
        staging_buffer,
        vertex_buffer,
        size,
    );
    unsafe {
        virtual_device.destroy_buffer(staging_buffer, None);
        virtual_device.free_memory(staging_buffer_memory, None);
    }
    return (vertex_buffer, vertex_buffer_memory);
}

pub fn create_mut_vertex_buffer<V>(
    instance: &ash::Instance,
    physical_device: vk::PhysicalDevice,
    virtual_device: &ash::Device,
    vertices: &Vec<V>,
) -> (vk::Buffer, vk::DeviceMemory, *mut c_void) {
    let size = (size_of::<V>() * vertices.len()) as vk::DeviceSize;
    let (vertex_buffer, vertex_buffer_memory) = create_buffer(
        instance,
        physical_device,
        virtual_device,
        size,
        vk::BufferUsageFlags::VERTEX_BUFFER,
        vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
    );
    let pointer = unsafe {
        virtual_device
            .map_memory(vertex_buffer_memory, 0, size, vk::MemoryMapFlags::empty())
            .expect("Failed to map memory")
    };
    unsafe {
        copy_nonoverlapping(vertices.as_ptr() as *mut c_void, pointer, size as usize);
    }
    return (vertex_buffer, vertex_buffer_memory, pointer);
}

pub fn update_vertex_buffer<V>(vertex_buffer_mapped: *mut c_void, vertices: &Vec<V>) {
    let size = (size_of::<V>() * vertices.len()) as vk::DeviceSize;
    unsafe {
        copy_nonoverlapping(
            vertices.as_ptr() as *mut c_void,
            vertex_buffer_mapped,
            size as usize,
        );
    }
}

// the same methods but providing static parameteres
impl StaticResources {
    pub fn create_const_vertex_buffer<V>(
        &self,
        vertices: &Vec<V>,
    ) -> (vk::Buffer, vk::DeviceMemory) {
        create_const_vertex_buffer(
            &self.instance,
            self.physical_device,
            &self.virtual_device,
            self.command_pool,
            self.queue,
            vertices,
        )
    }

    pub fn create_mut_vertex_buffer<V>(
        &self,
        vertices: &Vec<V>,
    ) -> (vk::Buffer, vk::DeviceMemory, *mut c_void) {
        create_mut_vertex_buffer(
            &self.instance,
            self.physical_device,
            &self.virtual_device,
            vertices,
        )
    }

    pub fn update_vertex_buffer<V>(&self, vertex_buffer_mapped: *mut c_void, vertices: &Vec<V>) {
        update_vertex_buffer(vertex_buffer_mapped, vertices);
    }
}
