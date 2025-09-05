use ash::{self, vk};

pub fn find_memory_type(
    instance: &ash::Instance,
    physical_device: vk::PhysicalDevice,
    requirements: vk::MemoryRequirements,
    properties: vk::MemoryPropertyFlags,
) -> u32 {
    let device_properties =
        unsafe { instance.get_physical_device_memory_properties(physical_device) };
    for (i, memory_type) in device_properties.memory_types.iter().enumerate() {
        if requirements.memory_type_bits & (1 << i) != 0
            && memory_type.property_flags.contains(properties)
        {
            return i as u32;
        }
    }
    panic!("Failed to find suitable memory type");
}
