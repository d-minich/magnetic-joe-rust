use ash::vk;

pub fn create_surface(
    entry: &ash::Entry,
    instance: &ash::Instance,
    window: &glfw::Window,
) -> (ash::extensions::khr::Surface, ash::vk::SurfaceKHR) {
    let mut surface: std::mem::MaybeUninit<vk::SurfaceKHR> = std::mem::MaybeUninit::uninit();
    let create_surface_result =
        window.create_window_surface(instance.handle(), std::ptr::null(), surface.as_mut_ptr());
    if create_surface_result != vk::Result::SUCCESS {
        panic!("Failed to create window surface.");
    }
    let surface = unsafe { surface.assume_init() };
    let surface_loader = ash::extensions::khr::Surface::new(&entry, &instance);
    return (surface_loader, surface);
}
