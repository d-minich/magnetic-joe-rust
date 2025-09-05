use ash::extensions::ext;
use ash::vk;
use log::{debug, error, info, warn};

pub fn create_debug_utils(
    entry: &ash::Entry,
    instance: &ash::Instance,
) -> (ext::DebugUtils, vk::DebugUtilsMessengerEXT) {
    let debug_utils = ext::DebugUtils::new(entry, &instance);
    let debug_create_info = vk::DebugUtilsMessengerCreateInfoEXT {
        message_severity: vk::DebugUtilsMessageSeverityFlagsEXT::WARNING
            | vk::DebugUtilsMessageSeverityFlagsEXT::ERROR
            | vk::DebugUtilsMessageSeverityFlagsEXT::INFO
            | vk::DebugUtilsMessageSeverityFlagsEXT::VERBOSE,
        message_type: vk::DebugUtilsMessageTypeFlagsEXT::GENERAL
            | vk::DebugUtilsMessageTypeFlagsEXT::PERFORMANCE
            | vk::DebugUtilsMessageTypeFlagsEXT::VALIDATION,
        pfn_user_callback: Some(vulkan_debug_utils_callback),
        ..Default::default()
    };
    let utils_messenger = unsafe {
        debug_utils
            .create_debug_utils_messenger(&debug_create_info, None)
            .expect("Debug Utils Callback")
    };
    return (debug_utils, utils_messenger);
}

unsafe extern "system" fn vulkan_debug_utils_callback(
    message_severity: vk::DebugUtilsMessageSeverityFlagsEXT,
    message_type: vk::DebugUtilsMessageTypeFlagsEXT,
    p_callback_data: *const vk::DebugUtilsMessengerCallbackDataEXT,
    _p_user_data: *mut std::ffi::c_void,
) -> vk::Bool32 {
    let message = unsafe { std::ffi::CStr::from_ptr((*p_callback_data).p_message) };
    let severity = format!("{:?}", message_severity).to_lowercase();
    let _ = format!("{:?}", message_type).to_lowercase();
    match severity.as_str() {
        "error" => error!("{:?}", message),
        "warning" => warn!("{:?}", message),
        "info" => info!("{:?}", message),
        "verbose" => debug!("{:?}", message),
        _ => panic!("Unknown severity level"),
    }
    vk::FALSE
}
