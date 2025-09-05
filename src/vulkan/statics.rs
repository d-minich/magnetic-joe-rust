use ash::extensions::ext;
use ash::vk;

use crate::FilesBasedResourcesProvider as ResourcesProvider;

pub struct StaticResources {
    pub instance: ash::Instance,
    pub debug_utils: ext::DebugUtils,
    pub utils_messenger: vk::DebugUtilsMessengerEXT,
    pub physical_device: vk::PhysicalDevice,
    pub virtual_device: ash::Device,
    pub queue: vk::Queue,
    pub surface: vk::SurfaceKHR,
    pub surface_loader: ash::extensions::khr::Surface,
    pub swapchain_extent: vk::Extent2D,
    pub swapchain: vk::SwapchainKHR,
    pub swapchain_loader: ash::extensions::khr::Swapchain,
    pub swapchain_image_views: Vec<vk::ImageView>,
    pub render_pass: vk::RenderPass,
    pub descriptor_pool: vk::DescriptorPool,
    pub texture_descriptor_set_layout: vk::DescriptorSetLayout,
    pub texture_pipeline_layout: vk::PipelineLayout,
    pub texture_pipeline: vk::Pipeline,
    pub color_pipeline_layout: vk::PipelineLayout,
    pub color_pipeline: vk::Pipeline,
    pub line_pipeline_layout: vk::PipelineLayout,
    pub line_pipeline: vk::Pipeline,
    pub text_descriptor_set_layout: vk::DescriptorSetLayout,
    pub text_pipeline_layout: vk::PipelineLayout,
    pub text_pipeline: vk::Pipeline,
    pub swapchain_framebuffers: Vec<vk::Framebuffer>,
    pub command_pool: vk::CommandPool,
    pub command_buffer: vk::CommandBuffer,
    pub image_available: vk::Semaphore,
    pub render_finished: vk::Semaphore,
    pub in_flight: vk::Fence,
}

impl StaticResources {
    pub fn create_static_resources(
        glfw: &glfw::Glfw,
        window: &glfw::Window,
        resources_provider: &ResourcesProvider,
    ) -> Self {
        // Create ash entry
        let entry = unsafe { ash::Entry::load().expect("Failed to load Vulkan library.") };
        // Create Vulkan instance
        let prerequired_extensions = glfw
            .get_required_instance_extensions()
            .expect("Failed to get required instance extensions.");
        let instance = super::create_instance(&entry, &prerequired_extensions);
        // Create debug utils
        let (debug_utils, utils_messenger) = super::create_debug_utils(&entry, &instance);
        // Pick physical device
        let physical_device = super::pick_physical_device(&instance);
        // Get virtual device
        let (virtual_device, queue, family) = super::get_virtual_device(&instance, physical_device);
        // Create surface
        let (surface_loader, surface) = super::create_surface(&entry, &instance, window);
        // Create swapchain
        let (swapchain_loader, swapchain, swapchain_extent, swapchain_format) =
            super::create_swapchain(
                window,
                &instance,
                physical_device,
                &virtual_device,
                surface,
                &surface_loader,
            );
        // Create swapchaing images
        let swapchain_images_views = super::get_swapchain_images_views(
            &swapchain_loader,
            swapchain,
            swapchain_format,
            &virtual_device,
        );
        // Create render pass
        let render_pass = super::create_render_pass(&virtual_device, &swapchain_format);
        // Create swapchain framebuffers
        let swapchain_framebuffers = super::create_swapchain_framebuffers(
            &virtual_device,
            &swapchain_images_views,
            render_pass,
            swapchain_extent,
        );
        // Create descriptor pool
        let descriptor_pool = super::create_descriptor_pool(&virtual_device);
        // Create color pipeline
        let (color_pipeline_layout, color_pipeline) = super::pipelines::color::create_pipeline(
            &virtual_device,
            swapchain_extent,
            render_pass,
            resources_provider,
        );
        // Create line pipeline
        let (line_pipeline_layout, line_pipeline) = super::pipelines::line::create_pipeline(
            &virtual_device,
            swapchain_extent,
            render_pass,
            resources_provider,
        );
        // Create text pipeline
        let text_descriptor_set_layout =
            super::pipelines::text::create_descriptor_set_layout(&virtual_device);
        let (text_pipeline_layout, text_pipeline) = super::pipelines::text::create_pipeline(
            &virtual_device,
            swapchain_extent,
            render_pass,
            text_descriptor_set_layout,
            resources_provider,
        );
        // Create texture pipeline
        let texture_descriptor_set_layout =
            super::pipelines::texture::create_descriptor_set_layout(&virtual_device);
        let (texture_pipeline_layout, texture_pipeline) =
            super::pipelines::texture::create_pipeline(
                &virtual_device,
                swapchain_extent,
                render_pass,
                texture_descriptor_set_layout,
                resources_provider,
            );
        // Create command pool and command buffer
        let command_pool = super::create_command_pool(&virtual_device, family);
        let command_buffer = super::create_command_buffer(&virtual_device, command_pool);
        // Sync objects
        let (image_available, render_finished, in_flight) =
            super::create_sync_objects(&virtual_device);
        // Return all resources
        return Self {
            instance,
            debug_utils,
            utils_messenger,
            physical_device,
            virtual_device,
            queue,
            surface,
            surface_loader,
            swapchain_extent,
            swapchain,
            swapchain_loader,
            swapchain_image_views: swapchain_images_views,
            render_pass,
            descriptor_pool,
            texture_descriptor_set_layout,
            texture_pipeline_layout,
            texture_pipeline,
            color_pipeline_layout,
            color_pipeline,
            line_pipeline_layout,
            line_pipeline,
            text_descriptor_set_layout,
            text_pipeline_layout,
            text_pipeline,
            swapchain_framebuffers,
            command_pool,
            command_buffer,
            image_available,
            render_finished,
            in_flight,
        };
    }

    pub fn destroy(&self) {
        unsafe {
            self.virtual_device.device_wait_idle().unwrap();
            self.virtual_device
                .destroy_semaphore(self.image_available, None);
            self.virtual_device
                .destroy_semaphore(self.render_finished, None);
            self.virtual_device.destroy_fence(self.in_flight, None);
            self.virtual_device
                .destroy_command_pool(self.command_pool, None);
            for framebuffer in self.swapchain_framebuffers.iter() {
                self.virtual_device.destroy_framebuffer(*framebuffer, None);
            }
            self.virtual_device
                .destroy_descriptor_pool(self.descriptor_pool, None);
            self.virtual_device
                .destroy_descriptor_set_layout(self.texture_descriptor_set_layout, None);
            self.virtual_device
                .destroy_pipeline(self.texture_pipeline, None);
            self.virtual_device
                .destroy_pipeline_layout(self.texture_pipeline_layout, None);
            self.virtual_device
                .destroy_pipeline(self.color_pipeline, None);
            self.virtual_device
                .destroy_pipeline_layout(self.color_pipeline_layout, None);
            self.virtual_device
                .destroy_pipeline(self.line_pipeline, None);
            self.virtual_device
                .destroy_pipeline_layout(self.line_pipeline_layout, None);
            self.virtual_device
                .destroy_descriptor_set_layout(self.text_descriptor_set_layout, None);
            self.virtual_device
                .destroy_pipeline(self.text_pipeline, None);
            self.virtual_device
                .destroy_pipeline_layout(self.text_pipeline_layout, None);
            self.virtual_device
                .destroy_render_pass(self.render_pass, None);
            for image_view in self.swapchain_image_views.iter() {
                self.virtual_device.destroy_image_view(*image_view, None);
            }
            self.swapchain_loader
                .destroy_swapchain(self.swapchain, None);
            self.surface_loader.destroy_surface(self.surface, None);
            self.virtual_device.destroy_device(None);
            self.debug_utils
                .destroy_debug_utils_messenger(self.utils_messenger, None);
            self.instance.destroy_instance(None);
        }
    }
}
