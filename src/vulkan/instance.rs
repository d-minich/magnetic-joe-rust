use std::ffi::CString;

use ash::extensions::ext;
use ash::vk;

pub fn create_instance(entry: &ash::Entry, extensions: &Vec<String>) -> ash::Instance {
    let app_info = vk::ApplicationInfo {
        api_version: vk::make_api_version(0, 1, 0, 0),
        ..Default::default()
    };

    let mut extensions = extensions.clone();
    extensions.push(String::from("VK_KHR_portability_enumeration"));
    extensions.push(String::from("VK_KHR_get_physical_device_properties2"));
    extensions.push(ext::DebugUtils::name().to_str().unwrap().to_string());

    let layers = vec![String::from("VK_LAYER_KHRONOS_validation")];

    let extensions: Vec<CString> = extensions
        .iter()
        .map(|ext| CString::new(ext.clone()).unwrap())
        .collect();
    let extension_pointers: Vec<*const i8> = extensions.iter().map(|ext| ext.as_ptr()).collect();

    let layers: Vec<CString> = layers
        .iter()
        .map(|ext| CString::new(ext.clone()).unwrap())
        .collect();
    let layers_pointers: Vec<*const i8> = layers.iter().map(|ext| ext.as_ptr()).collect();

    let create_info = vk::InstanceCreateInfo {
        flags: vk::InstanceCreateFlags::ENUMERATE_PORTABILITY_KHR,
        p_application_info: &app_info,
        pp_enabled_layer_names: layers_pointers.as_ptr(),
        enabled_layer_count: layers.len() as u32,
        pp_enabled_extension_names: extension_pointers.as_ptr(),
        enabled_extension_count: extension_pointers.len() as u32,
        ..Default::default()
    };

    let instance = unsafe {
        entry
            .create_instance(&create_info, None)
            .expect("Failed to create Vulkan instance.")
    };

    return instance;
}
