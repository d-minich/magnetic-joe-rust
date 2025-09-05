pub fn pick_physical_device(instance: &ash::Instance) -> ash::vk::PhysicalDevice {
    let devices = unsafe {
        instance
            .enumerate_physical_devices()
            .expect("Failed to enumerate physical devices.")
    };
    for &device in devices.iter() {
        let properties = unsafe { instance.get_physical_device_properties(device) };
        if properties.device_type == ash::vk::PhysicalDeviceType::DISCRETE_GPU {
            return device;
        }
    }
    // If no discrete GPU is found, return the first device
    return devices[0];
}
