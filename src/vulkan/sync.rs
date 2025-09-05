use ash::vk;

pub fn create_sync_objects(device: &ash::Device) -> (vk::Semaphore, vk::Semaphore, vk::Fence) {
    let semaphore_create_info = vk::SemaphoreCreateInfo {
        ..Default::default()
    };
    let image_available = unsafe {
        device
            .create_semaphore(&semaphore_create_info, None)
            .expect("Failed to create semaphore")
    };
    let render_finished = unsafe {
        device
            .create_semaphore(&semaphore_create_info, None)
            .expect("Failed to create semaphore")
    };
    let fence_create_info = vk::FenceCreateInfo {
        flags: vk::FenceCreateFlags::SIGNALED,
        ..Default::default()
    };
    let in_flight = unsafe {
        device
            .create_fence(&fence_create_info, None)
            .expect("Failed to create fence")
    };
    return (image_available, render_finished, in_flight);
}
