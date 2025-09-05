use ash::vk;
use glm::{vec2, vec3, Mat4, Vec2, Vec3};
use lazy_static::lazy_static;

use crate::geometry::{rect, Rectangle, X, Y};
use crate::vulkan::text_pipeline;
use crate::vulkan::texture_pipeline;
use crate::MtsdfAtlas;
use crate::SpritesAtlas;
use crate::TextLayout;
use crate::Vulkan;

use super::super::entities::{Aura, Joe, Lightning, MenuBack, MenuTitle};
use super::super::{Event, Input};
use super::screen::Screen;

lazy_static! {
    static ref TEXT_COLOR: Vec3 = vec3(1., 1., 1.);
    static ref TEXT_RECT_SIZE: Vec2 = vec2(240., 24.);
    static ref NAVIGATION_TEXT_RECT_SIZE: Vec2 = vec2(200., 14.);
}

const TEXT_OFFSET_TOP: f32 = 132.;
const TEXT_SIZE: f32 = 18.;
const NAVIGATION_TEXT_SIZE: f32 = 10.;

pub struct Options {
    volume: usize,

    background_nvertices: u32,
    background_vertex_buffer: vk::Buffer,
    background_vertex_buffer_memory: vk::DeviceMemory,

    joes_nvertices: u32,
    joes_vertex_buffer: vk::Buffer,
    joes_vertex_buffer_memory: vk::DeviceMemory,

    auras_nvertices: u32,
    auras_vertex_buffer: vk::Buffer,
    auras_vertex_buffer_memory: vk::DeviceMemory,

    lightning_nvertices: u32,
    lightning_vertex_buffer: vk::Buffer,
    lightning_vertex_buffer_memory: vk::DeviceMemory,
    lightning_vertex_buffer_mapped: *mut std::ffi::c_void,

    text_nvertices: u32,
    text_vertex_buffer: vk::Buffer,
    text_vertex_buffer_memory: vk::DeviceMemory,
    text_vertex_buffer_mapped: *mut std::ffi::c_void,
}

impl Options {
    pub fn new(
        volume: usize,
        vulkan: &Vulkan,
        screen: Rectangle,
        mtsdf_atlas: &MtsdfAtlas,
        sprites_atlas: &SpritesAtlas,
    ) -> Self {
        // Static background
        let background_vertices = vec![
            MenuBack::get_vertices(screen, sprites_atlas),
            MenuTitle::get_vertices(screen, sprites_atlas),
        ]
        .concat();
        let (background_vertex_buffer, background_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&background_vertices);

        // Highlight
        let highlight_left_pivot = screen.pos(X::LeftOffset(24.), Y::TopOffset(TEXT_OFFSET_TOP));
        let highlight_right_pivot = screen.pos(X::RightOffset(24.), Y::TopOffset(TEXT_OFFSET_TOP));

        let mut joe_left_vertices = Joe::get_vertices(highlight_left_pivot, sprites_atlas);
        joe_left_vertices.truncate(Joe::get_nvertices());
        let mut joe_right_vertices = Joe::get_vertices(highlight_right_pivot, sprites_atlas);
        joe_right_vertices.truncate(Joe::get_nvertices());
        let joes_vertices = vec![joe_left_vertices, joe_right_vertices].concat();
        let (joes_vertex_buffer, joes_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&joes_vertices);

        let aura_left_vertices = Aura::get_vertices(highlight_left_pivot);
        let aura_right_vertices = Aura::get_vertices(highlight_right_pivot);
        let auras_vertices = vec![aura_left_vertices, aura_right_vertices].concat();
        let (auras_vertex_buffer, auras_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&auras_vertices);

        let lightning_vertices =
            Lightning::get_vertices(highlight_left_pivot, highlight_right_pivot);
        let (
            lightning_vertex_buffer,
            lightning_vertex_buffer_memory,
            lightning_vertex_buffer_mapped,
        ) = vulkan.create_mut_vertex_buffer(&lightning_vertices);

        // Volume
        let text_vertices = Self::get_text_vertices(screen, mtsdf_atlas, volume);
        let (text_vertex_buffer, text_vertex_buffer_memory, text_vertex_buffer_mapped) =
            vulkan.create_mut_vertex_buffer(&text_vertices);
        return Self {
            volume,

            background_nvertices: background_vertices.len() as u32,
            background_vertex_buffer,
            background_vertex_buffer_memory,

            joes_nvertices: joes_vertices.len() as u32,
            joes_vertex_buffer,
            joes_vertex_buffer_memory,

            auras_nvertices: auras_vertices.len() as u32,
            auras_vertex_buffer,
            auras_vertex_buffer_memory,

            lightning_nvertices: lightning_vertices.len() as u32,
            lightning_vertex_buffer,
            lightning_vertex_buffer_memory,
            lightning_vertex_buffer_mapped,

            text_nvertices: text_vertices.len() as u32,
            text_vertex_buffer,
            text_vertex_buffer_memory,
            text_vertex_buffer_mapped,
        };
    }

    fn get_text_vertices(
        screen: Rectangle,
        mtsdf_atlas: &MtsdfAtlas,
        volume: usize,
    ) -> Vec<text_pipeline::Vertex> {
        let text = format!("Volume: {:>3}", volume);
        return vec![
            TextLayout::get_vertices(
                mtsdf_atlas,
                &text,
                TEXT_SIZE,
                rect(
                    screen.pos(X::Center, Y::TopOffset(TEXT_OFFSET_TOP)),
                    *TEXT_RECT_SIZE,
                ),
            ),
            TextLayout::get_vertices(
                mtsdf_atlas,
                "[ESC] Main Menu",
                NAVIGATION_TEXT_SIZE,
                rect(
                    screen.pos(X::LeftOffset(53.), Y::BottomOffset(5.)),
                    *NAVIGATION_TEXT_RECT_SIZE,
                ),
            ),
        ]
        .concat();
    }
}

impl Screen for Options {
    fn update(&mut self, vulkan: &Vulkan, screen: Rectangle) -> Event {
        let highlight_left_pivot = screen.pos(X::LeftOffset(24.), Y::TopOffset(TEXT_OFFSET_TOP));
        let highlight_right_pivot = screen.pos(X::RightOffset(24.), Y::TopOffset(TEXT_OFFSET_TOP));
        let lightning_vertices =
            Lightning::get_vertices(highlight_left_pivot, highlight_right_pivot);
        vulkan.update_vertex_buffer(self.lightning_vertex_buffer_mapped, &lightning_vertices);
        return Event::NoOp;
    }

    fn process_input(
        &mut self,
        vulkan: &Vulkan,
        screen: Rectangle,
        mtsdf_atlas: &MtsdfAtlas,
        input: Input,
    ) -> Event {
        return match input {
            Input::Up => {
                if self.volume < 100 {
                    self.volume += 20;
                    let vertices = Self::get_text_vertices(screen, mtsdf_atlas, self.volume);
                    self.text_nvertices = vertices.len() as u32;
                    vulkan.update_vertex_buffer(self.text_vertex_buffer_mapped, &vertices);
                };
                Event::VolumeSet(self.volume)
            }
            Input::Down => {
                if self.volume > 0 {
                    self.volume -= 20;
                    let vertices = Self::get_text_vertices(screen, mtsdf_atlas, self.volume);
                    self.text_nvertices = vertices.len() as u32;
                    vulkan.update_vertex_buffer(self.text_vertex_buffer_mapped, &vertices);
                };
                Event::VolumeSet(self.volume)
            }
            Input::Back => Event::ShowMainMenu(super::MenuOption::Options),
            _ => Event::NoOp,
        };
    }

    fn write_commands(
        &self,
        vulkan: &Vulkan,
        _screen: Rectangle,
        world_to_screen: Mat4,
        sprites_descriptor_set: vk::DescriptorSet,
        mtsdf_descriptor_set: vk::DescriptorSet,
    ) {
        unsafe {
            // background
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
            let sprites_push_constants = texture_pipeline::pushc(world_to_screen);
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.texture_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                sprites_push_constants.as_bytes(),
            );
            vulkan.virtual_device.cmd_bind_vertex_buffers(
                vulkan.command_buffer,
                0,
                &[self.background_vertex_buffer],
                &[0],
            );
            vulkan.virtual_device.cmd_draw(
                vulkan.command_buffer,
                self.background_nvertices,
                1,
                0,
                0,
            );
            // highlight
            vulkan.virtual_device.cmd_bind_pipeline(
                vulkan.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                vulkan.line_pipeline,
            );
            vulkan.virtual_device.cmd_bind_vertex_buffers(
                vulkan.command_buffer,
                0,
                &[self.lightning_vertex_buffer],
                &[0],
            );
            vulkan.virtual_device.cmd_draw(
                vulkan.command_buffer,
                self.lightning_nvertices as u32,
                1,
                0,
                0,
            );
            vulkan.virtual_device.cmd_bind_pipeline(
                vulkan.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                vulkan.color_pipeline,
            );
            vulkan.virtual_device.cmd_bind_vertex_buffers(
                vulkan.command_buffer,
                0,
                &[self.auras_vertex_buffer],
                &[0],
            );
            vulkan.virtual_device.cmd_draw(
                vulkan.command_buffer,
                self.auras_nvertices as u32,
                1,
                0,
                0,
            );
            vulkan.virtual_device.cmd_bind_pipeline(
                vulkan.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                vulkan.texture_pipeline,
            );
            vulkan.virtual_device.cmd_bind_pipeline(
                vulkan.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                vulkan.texture_pipeline,
            );
            vulkan.virtual_device.cmd_bind_vertex_buffers(
                vulkan.command_buffer,
                0,
                &[self.joes_vertex_buffer],
                &[0],
            );
            vulkan.virtual_device.cmd_draw(
                vulkan.command_buffer,
                self.joes_nvertices as u32,
                1,
                0,
                0,
            );
            // volume
            vulkan.virtual_device.cmd_bind_pipeline(
                vulkan.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                vulkan.text_pipeline,
            );
            vulkan.virtual_device.cmd_bind_descriptor_sets(
                vulkan.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                vulkan.text_pipeline_layout,
                0,
                &[mtsdf_descriptor_set],
                &[],
            );
            vulkan.virtual_device.cmd_bind_vertex_buffers(
                vulkan.command_buffer,
                0,
                &[self.text_vertex_buffer],
                &[0],
            );
            let text_push_constants = text_pipeline::pushc(world_to_screen, *TEXT_COLOR);
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.text_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                text_push_constants.as_bytes(),
            );
            vulkan
                .virtual_device
                .cmd_draw(vulkan.command_buffer, self.text_nvertices, 1, 0, 0);
        }
    }

    fn destroy(&mut self, vulkan: &Vulkan) {
        unsafe {
            vulkan.virtual_device.device_wait_idle().unwrap();
            vulkan
                .virtual_device
                .destroy_buffer(self.background_vertex_buffer, None);
            vulkan
                .virtual_device
                .free_memory(self.background_vertex_buffer_memory, None);
            vulkan
                .virtual_device
                .destroy_buffer(self.joes_vertex_buffer, None);
            vulkan
                .virtual_device
                .free_memory(self.joes_vertex_buffer_memory, None);
            vulkan
                .virtual_device
                .destroy_buffer(self.auras_vertex_buffer, None);
            vulkan
                .virtual_device
                .free_memory(self.auras_vertex_buffer_memory, None);
            vulkan
                .virtual_device
                .destroy_buffer(self.lightning_vertex_buffer, None);
            vulkan
                .virtual_device
                .unmap_memory(self.lightning_vertex_buffer_memory);
            vulkan
                .virtual_device
                .free_memory(self.lightning_vertex_buffer_memory, None);
            vulkan
                .virtual_device
                .destroy_buffer(self.text_vertex_buffer, None);
            vulkan
                .virtual_device
                .free_memory(self.text_vertex_buffer_memory, None);
        }
    }
}
