use ash::vk;

use std::io::Read;

pub fn create_fragment_shader_module<R: Read>(
    device: &ash::Device,
    mut reader: R,
) -> vk::ShaderModule {
    let mut code = Vec::new();
    reader
        .read_to_end(&mut code)
        .expect("Failed to read fragment shader");
    let shader_module_create_info = vk::ShaderModuleCreateInfo {
        code_size: code.len(),
        p_code: code.as_ptr() as *const u32,
        ..Default::default()
    };
    return unsafe {
        device
            .create_shader_module(&shader_module_create_info, None)
            .expect("Failed to create fragment shader module")
    };
}

pub fn create_vertex_shader_module<R: Read>(
    device: &ash::Device,
    mut reader: R,
) -> vk::ShaderModule {
    let mut code = Vec::new();
    reader
        .read_to_end(&mut code)
        .expect("Failed to read vertex shader");
    let shader_module_create_info = vk::ShaderModuleCreateInfo {
        code_size: code.len(),
        p_code: code.as_ptr() as *const u32,
        ..Default::default()
    };
    return unsafe {
        device
            .create_shader_module(&shader_module_create_info, None)
            .expect("Failed to create vertex module")
    };
}
