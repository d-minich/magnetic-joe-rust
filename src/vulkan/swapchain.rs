use ash::vk;

pub fn create_swapchain(
    window: &glfw::Window,
    instance: &ash::Instance,
    physical_device: ash::vk::PhysicalDevice,
    virtual_device: &ash::Device,
    surface: ash::vk::SurfaceKHR,
    surface_loader: &ash::extensions::khr::Surface,
) -> (
    ash::extensions::khr::Swapchain,
    ash::vk::SwapchainKHR,
    vk::Extent2D,
    vk::SurfaceFormatKHR,
) {
    let capabilities = unsafe {
        surface_loader
            .get_physical_device_surface_capabilities(physical_device, surface)
            .unwrap()
    };
    let extent = pick_swapchain_extent(capabilities, window);
    let formats = unsafe {
        surface_loader
            .get_physical_device_surface_formats(physical_device, surface)
            .unwrap()
    };
    let format = pick_surface_format(formats);
    let modes = unsafe {
        surface_loader
            .get_physical_device_surface_present_modes(physical_device, surface)
            .unwrap()
    };
    let mode = pick_surface_mode(modes);
    let create_info = vk::SwapchainCreateInfoKHR {
        surface,
        min_image_count: capabilities.min_image_count,
        image_color_space: format.color_space,
        image_format: format.format,
        image_extent: extent,
        image_array_layers: 1,
        image_usage: vk::ImageUsageFlags::COLOR_ATTACHMENT,
        image_sharing_mode: vk::SharingMode::EXCLUSIVE,
        pre_transform: capabilities.current_transform,
        composite_alpha: vk::CompositeAlphaFlagsKHR::OPAQUE,
        present_mode: mode,
        clipped: vk::TRUE,
        ..Default::default()
    };
    let swapchain_loader = ash::extensions::khr::Swapchain::new(instance, virtual_device);
    let swapchain = unsafe {
        swapchain_loader
            .create_swapchain(&create_info, None)
            .unwrap()
    };
    return (swapchain_loader, swapchain, extent, format);
}

pub fn get_swapchain_images_views(
    swapchain_loader: &ash::extensions::khr::Swapchain,
    swapchain: ash::vk::SwapchainKHR,
    swapchain_format: vk::SurfaceFormatKHR,
    virtual_device: &ash::Device,
) -> Vec<ash::vk::ImageView> {
    let swapchain_images = unsafe { swapchain_loader.get_swapchain_images(swapchain).unwrap() };
    let mut swapchain_image_views = Vec::with_capacity(swapchain_images.len());
    for image in swapchain_images.iter() {
        let image_view = super::create_image_view(image, virtual_device, swapchain_format.format);
        swapchain_image_views.push(image_view);
    }
    return swapchain_image_views;
}

pub fn create_swapchain_framebuffers(
    virtual_device: &ash::Device,
    swapchain_image_views: &Vec<vk::ImageView>,
    render_pass: vk::RenderPass,
    swapchain_extent: vk::Extent2D,
) -> Vec<vk::Framebuffer> {
    let mut framebuffers = Vec::with_capacity(swapchain_image_views.len());
    for image_view in swapchain_image_views.iter() {
        let attachments = [*image_view];
        let framebuffer_create_info = vk::FramebufferCreateInfo {
            render_pass,
            attachment_count: 1,
            p_attachments: attachments.as_ptr(),
            width: swapchain_extent.width,
            height: swapchain_extent.height,
            layers: 1,
            ..Default::default()
        };
        let framebuffer = unsafe {
            virtual_device
                .create_framebuffer(&framebuffer_create_info, None)
                .expect("Failed to create framebuffer")
        };
        framebuffers.push(framebuffer);
    }
    return framebuffers;
}

fn pick_surface_format(formats: Vec<vk::SurfaceFormatKHR>) -> vk::SurfaceFormatKHR {
    for format in formats.iter() {
        if format.format == vk::Format::B8G8R8A8_UINT
            && format.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
        {
            return format.clone();
        }
    }
    return formats[0];
}

fn pick_surface_mode(modes: Vec<vk::PresentModeKHR>) -> vk::PresentModeKHR {
    for mode in modes.iter() {
        if mode == &vk::PresentModeKHR::MAILBOX {
            return mode.clone();
        }
    }
    return vk::PresentModeKHR::FIFO;
}

fn pick_swapchain_extent(
    capabilities: vk::SurfaceCapabilitiesKHR,
    window: &glfw::Window,
) -> vk::Extent2D {
    if capabilities.current_extent.width != u32::MAX {
        return capabilities.current_extent;
    }
    let (width, height) = glfw::Window::get_framebuffer_size(window);
    return vk::Extent2D {
        width: width as u32,
        height: height as u32,
    };
}
