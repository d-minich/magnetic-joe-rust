use ash::vk;

use std::ffi::CString;

use crate::FilesBasedResourcesProvider as ResourcesProvider;

use super::super::super::shader_module;

use super::push_constants::PushConstants;
use super::vertex::Vertex;

const VERT_SHADER_PATH: &str = "data/shaders/spv/texture/vert.spv";
const FRAG_SHADER_PATH: &str = "data/shaders/spv/texture/frag.spv";

pub fn create_pipeline(
    device: &ash::Device,
    extent: vk::Extent2D,
    render_pass: vk::RenderPass,
    descriptor_set_layout: vk::DescriptorSetLayout,
    resources_provider: &ResourcesProvider,
) -> (vk::PipelineLayout, vk::Pipeline) {
    let vertex_shader_module = shader_module::create_vertex_shader_module(
        device,
        resources_provider.get_reader(VERT_SHADER_PATH),
    );
    let fragment_shader_module = shader_module::create_fragment_shader_module(
        device,
        resources_provider.get_reader(FRAG_SHADER_PATH),
    );
    let shader_start_func = CString::new("main").unwrap();
    let shader_stages = [
        vk::PipelineShaderStageCreateInfo {
            stage: vk::ShaderStageFlags::VERTEX,
            module: vertex_shader_module,
            p_name: shader_start_func.as_ptr(),
            ..Default::default()
        },
        vk::PipelineShaderStageCreateInfo {
            stage: vk::ShaderStageFlags::FRAGMENT,
            module: fragment_shader_module,
            p_name: shader_start_func.as_ptr(),
            ..Default::default()
        },
    ];
    let binding_descriptions = Vertex::get_binding_descriptions();
    let attribute_descriptions = Vertex::get_attribute_descriptions();
    let vertex_input_create_info = vk::PipelineVertexInputStateCreateInfo {
        vertex_binding_description_count: binding_descriptions.len() as u32,
        p_vertex_binding_descriptions: binding_descriptions.as_ptr(),
        vertex_attribute_description_count: attribute_descriptions.len() as u32,
        p_vertex_attribute_descriptions: attribute_descriptions.as_ptr(),
        ..Default::default()
    };
    let input_assembly_create_info = vk::PipelineInputAssemblyStateCreateInfo {
        topology: vk::PrimitiveTopology::TRIANGLE_LIST,
        primitive_restart_enable: vk::FALSE,
        ..Default::default()
    };
    let viewport = vk::Viewport {
        x: 0.,
        y: 0.,
        width: extent.width as f32,
        height: extent.height as f32,
        min_depth: 0.,
        max_depth: 1.,
    };
    let scissor = vk::Rect2D {
        offset: vk::Offset2D { x: 0, y: 0 },
        extent,
    };
    let viewport_state_create_info = vk::PipelineViewportStateCreateInfo {
        viewport_count: 1,
        p_viewports: &viewport,
        scissor_count: 1,
        p_scissors: &scissor,
        ..Default::default()
    };
    let rasterizer_create_info = vk::PipelineRasterizationStateCreateInfo {
        depth_clamp_enable: vk::FALSE,
        rasterizer_discard_enable: vk::FALSE,
        polygon_mode: vk::PolygonMode::FILL,
        line_width: 1.,
        cull_mode: vk::CullModeFlags::BACK,
        front_face: vk::FrontFace::CLOCKWISE,
        depth_bias_enable: vk::FALSE,
        ..Default::default()
    };
    let multisample_create_info = vk::PipelineMultisampleStateCreateInfo {
        rasterization_samples: vk::SampleCountFlags::TYPE_1,
        sample_shading_enable: vk::FALSE,
        ..Default::default()
    };
    let color_blend_attachment = vk::PipelineColorBlendAttachmentState {
        blend_enable: vk::TRUE,
        src_color_blend_factor: vk::BlendFactor::SRC_ALPHA,
        dst_color_blend_factor: vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
        color_blend_op: vk::BlendOp::ADD,
        src_alpha_blend_factor: vk::BlendFactor::ONE,
        dst_alpha_blend_factor: vk::BlendFactor::ZERO,
        alpha_blend_op: vk::BlendOp::ADD,
        color_write_mask: vk::ColorComponentFlags::R
            | vk::ColorComponentFlags::G
            | vk::ColorComponentFlags::B
            | vk::ColorComponentFlags::A,
        ..Default::default()
    };
    let color_blend_create_info = vk::PipelineColorBlendStateCreateInfo {
        logic_op_enable: vk::FALSE,
        logic_op: vk::LogicOp::COPY,
        attachment_count: 1,
        p_attachments: &color_blend_attachment,
        ..Default::default()
    };
    let push_constants = [vk::PushConstantRange {
        stage_flags: vk::ShaderStageFlags::VERTEX,
        offset: 0,
        size: PushConstants::size() as u32,
    }];
    let pipeline_layout_create_info = vk::PipelineLayoutCreateInfo {
        set_layout_count: 1,
        p_set_layouts: &descriptor_set_layout,
        push_constant_range_count: push_constants.len() as u32,
        p_push_constant_ranges: push_constants.as_ptr(),
        ..Default::default()
    };
    let pipeline_layout = unsafe {
        device
            .create_pipeline_layout(&pipeline_layout_create_info, None)
            .expect("Failed to create pipeline layout")
    };
    let pipeline_create_info = vk::GraphicsPipelineCreateInfo {
        stage_count: shader_stages.len() as u32,
        p_stages: shader_stages.as_ptr(),
        p_vertex_input_state: &vertex_input_create_info,
        p_input_assembly_state: &input_assembly_create_info,
        p_viewport_state: &viewport_state_create_info,
        p_rasterization_state: &rasterizer_create_info,
        p_multisample_state: &multisample_create_info,
        p_color_blend_state: &color_blend_create_info,
        layout: pipeline_layout,
        render_pass,
        subpass: 0,
        ..Default::default()
    };
    let pipeline = unsafe {
        device
            .create_graphics_pipelines(vk::PipelineCache::null(), &[pipeline_create_info], None)
            .expect("Failed to create pipeline")[0]
    };
    unsafe { device.destroy_shader_module(fragment_shader_module, None) };
    unsafe { device.destroy_shader_module(vertex_shader_module, None) };
    return (pipeline_layout, pipeline);
}
