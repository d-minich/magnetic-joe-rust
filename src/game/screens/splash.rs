use ash::vk;
use glm::Mat4;

use crate::geometry::{rect, Rectangle, X, Y};
use crate::vulkan::texture_pipeline;
use crate::MtsdfAtlas;
use crate::SpritesAtlas;
use crate::Vulkan;

use super::super::{Event, Input};
use super::screen::Screen;

const SPLASH0_SPRITE_NAME: &str = "splash0";
const SPLASH1_SPRITE_NAME: &str = "splash1";
const SPLASH2_SPRITE_NAME: &str = "title";
const SPLASH_SCREENS_COUNT: usize = 3;
const SPLASH_NVERTICES_PER_SPLASH: usize = 6;

pub struct Splash {
    current_tick: usize,
    current_splash_index: usize,

    splash_vertex_buffer: vk::Buffer,
    splash_vertex_buffer_memory: vk::DeviceMemory,
}

impl Splash {
    pub fn new(vulkan: &Vulkan, screen: Rectangle, sprites_atlas: &SpritesAtlas) -> Self {
        // Splash images
        let splash_vertices = vec![
            texture_pipeline::verts(
                rect(screen.pos(X::Center, Y::Middle), screen.size).coords(),
                sprites_atlas
                    .get_sprite(SPLASH0_SPRITE_NAME)
                    .get_tex_coords(),
            ),
            texture_pipeline::verts(
                rect(screen.pos(X::Center, Y::Middle), screen.size).coords(),
                sprites_atlas
                    .get_sprite(SPLASH1_SPRITE_NAME)
                    .get_tex_coords(),
            ),
            texture_pipeline::verts(
                rect(screen.pos(X::Center, Y::Middle), screen.size).coords(),
                sprites_atlas
                    .get_sprite(SPLASH2_SPRITE_NAME)
                    .get_tex_coords(),
            ),
        ]
        .concat();
        let (splash_vertex_buffer, splash_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&splash_vertices);

        return Self {
            current_tick: 0,
            current_splash_index: 0,

            splash_vertex_buffer,
            splash_vertex_buffer_memory,
        };
    }
}

impl Screen for Splash {
    fn update(&mut self, _vulkan: &Vulkan, _screen: Rectangle) -> Event {
        self.current_tick += 1;
        if self.current_tick > (self.current_splash_index + 1) * 20
            && self.current_splash_index < SPLASH_SCREENS_COUNT - 1
        {
            self.current_splash_index += 1;
        }
        if self.current_tick > (SPLASH_SCREENS_COUNT + 2) * 20 {
            return Event::ShowMainMenu(super::MenuOption::StartGame);
        }
        Event::NoOp
    }

    fn process_input(
        &mut self,
        _vulkan: &Vulkan,
        _screen: Rectangle,
        _mtsdf_atlas: &MtsdfAtlas,
        _input: Input,
    ) -> Event {
        if self.current_splash_index >= SPLASH_SCREENS_COUNT - 1 {
            Event::ShowMainMenu(super::MenuOption::StartGame)
        } else {
            Event::NoOp
        }
    }

    fn write_commands(
        &self,
        vulkan: &Vulkan,
        _screen: Rectangle,
        world_to_screen: Mat4,
        sprites_descriptor_set: vk::DescriptorSet,
        _mtsdf_descriptor_set: vk::DescriptorSet,
    ) {
        unsafe {
            // splash image
            vulkan.virtual_device.cmd_bind_pipeline(
                vulkan.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                vulkan.texture_pipeline,
            );
            vulkan.virtual_device.cmd_bind_descriptor_sets(
                vulkan.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                vulkan.texture_pipeline_layout,
                0,
                &[sprites_descriptor_set],
                &[],
            );
            let push_constants = texture_pipeline::pushc(world_to_screen);
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.texture_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                push_constants.as_bytes(),
            );
            vulkan.virtual_device.cmd_bind_vertex_buffers(
                vulkan.command_buffer,
                0,
                &[self.splash_vertex_buffer],
                &[0],
            );
            vulkan.virtual_device.cmd_draw(
                vulkan.command_buffer,
                SPLASH_NVERTICES_PER_SPLASH as u32,
                1,
                (SPLASH_NVERTICES_PER_SPLASH * self.current_splash_index) as u32,
                0,
            );
        }
    }

    fn destroy(&mut self, vulkan: &Vulkan) {
        unsafe {
            vulkan.virtual_device.device_wait_idle().unwrap();
            vulkan
                .virtual_device
                .destroy_buffer(self.splash_vertex_buffer, None);
            vulkan
                .virtual_device
                .free_memory(self.splash_vertex_buffer_memory, None);
        }
    }
}
