use ash::vk;

pub fn create_command_pool(
    virtual_device: &ash::Device,
    queue_family_index: u32,
) -> vk::CommandPool {
    let create_info = vk::CommandPoolCreateInfo {
        queue_family_index,
        flags: vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER,
        ..Default::default()
    };
    let command_pool = unsafe {
        virtual_device
            .create_command_pool(&create_info, None)
            .expect("Failed to create command pool")
    };
    return command_pool;
}

pub fn create_command_buffer(
    virtual_device: &ash::Device,
    command_pool: vk::CommandPool,
) -> vk::CommandBuffer {
    let allocate_info = vk::CommandBufferAllocateInfo {
        command_pool,
        level: vk::CommandBufferLevel::PRIMARY,
        command_buffer_count: 1,
        ..Default::default()
    };
    let command_buffer = unsafe {
        virtual_device
            .allocate_command_buffers(&allocate_info)
            .expect("Failed to allocate command buffer")[0]
    };
    return command_buffer;
}

pub fn begin_single_time_commands(
    virtual_device: &ash::Device,
    command_pool: vk::CommandPool,
) -> vk::CommandBuffer {
    let allc_info = vk::CommandBufferAllocateInfo {
        command_pool: command_pool,
        level: vk::CommandBufferLevel::PRIMARY,
        command_buffer_count: 1,
        ..Default::default()
    };
    let command_buffer = unsafe {
        virtual_device
            .allocate_command_buffers(&allc_info)
            .expect("Failed to allocate command buffer")[0]
    };
    let begin_info = vk::CommandBufferBeginInfo {
        flags: vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT,
        ..Default::default()
    };
    unsafe {
        virtual_device
            .begin_command_buffer(command_buffer, &begin_info)
            .expect("Failed to begin command buffer");
    }
    return command_buffer;
}

pub fn end_single_time_commands(
    virtual_device: &ash::Device,
    command_pool: vk::CommandPool,
    queue: vk::Queue,
    commands: vk::CommandBuffer,
) {
    unsafe {
        virtual_device
            .end_command_buffer(commands)
            .expect("Failed to end command buffer");
        let command_buffers = [commands];
        let submit_info = vk::SubmitInfo {
            command_buffer_count: 1,
            p_command_buffers: command_buffers.as_ptr(),
            ..Default::default()
        };
        virtual_device
            .queue_submit(queue, &[submit_info], vk::Fence::null())
            .expect("Failed to submit queue");
        virtual_device
            .queue_wait_idle(queue)
            .expect("Failed to wait for queue");
        virtual_device.free_command_buffers(command_pool, &command_buffers);
    }
}
