use ash::vk;

pub fn get_virtual_device(
    instance: &ash::Instance,
    physical: vk::PhysicalDevice,
) -> (ash::Device, vk::Queue, u32) {
    let families_properties =
        unsafe { instance.get_physical_device_queue_family_properties(physical) };
    let family = families_properties
        .iter()
        .position(|f| {
            f.queue_flags.contains(vk::QueueFlags::GRAPHICS)
                && f.queue_flags.contains(vk::QueueFlags::TRANSFER)
        })
        .unwrap() as u32;
    let queue_create_info = vk::DeviceQueueCreateInfo {
        queue_family_index: family,
        queue_count: 1,
        p_queue_priorities: &1.0,
        ..Default::default()
    };
    let features = vk::PhysicalDeviceFeatures {
        sampler_anisotropy: vk::TRUE,
        ..Default::default()
    };
    let extensions = vec![
        ::std::ffi::CString::new("VK_KHR_portability_subset").unwrap(),
        ::std::ffi::CString::new("VK_KHR_swapchain").unwrap(),
    ];
    let extension_pointers: Vec<*const i8> = extensions.iter().map(|ext| ext.as_ptr()).collect();
    let device_create_info = vk::DeviceCreateInfo {
        queue_create_info_count: 1,
        p_queue_create_infos: &queue_create_info,
        p_enabled_features: &features,
        pp_enabled_extension_names: extension_pointers.as_ptr(),
        enabled_extension_count: extension_pointers.len() as u32,
        ..Default::default()
    };
    let device = unsafe {
        instance
            .create_device(physical, &device_create_info, None)
            .expect("Failed to create device.")
    };
    let queue = unsafe { device.get_device_queue(family, 0) };
    return (device, queue, family);
}
